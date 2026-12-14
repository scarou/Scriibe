<script lang="ts">
  import Card from '../components/Card.svelte';
  import { confirmBox, notice } from '../lib/dialog.svelte';
  import HelpButton from '../components/HelpButton.svelte';
  import { onMount } from 'svelte';
  import { api, type DownloadProgress, type EngineFound } from '../lib/api';
  import { settings } from '../lib/settings.svelte';
  import EngineVersions from '../components/EngineVersions.svelte';
  import HubSearch from '../components/HubSearch.svelte';
  import InstalledModels from '../components/InstalledModels.svelte';
  import ModelsFolder from '../components/ModelsFolder.svelte';
  import { base, percent } from '../lib/format';
  import { mo } from '../lib/display.svelte';
  import { keyName, t } from '../lib/i18n.svelte';
  import { status } from '../lib/status.svelte';

  interface Item {
    id: string;
    label: string;
    detail: string;
    kind: 'program' | 'whisper' | 'llama';
    progress: { state: 'idle' | 'running' | 'done' | 'failed'; done?: number; total?: number; error?: string };
  }
  interface Resolved {
    ok: boolean;
    error?: string;
    name?: string;
    size?: number;
    url?: string;
    dest?: string;
  }

  let s = $derived(status.value);
  let mac = $derived(status.os === 'macos');
  /** « Hors ligne strict » : les boutons qui vont sur Internet (Hugging Face, GitHub) portent la mention « en ligne » (D3). */
  let strictOffline = $derived(!!settings.value?.strictOffline);
  const online = (label: string) => (strictOffline ? t('{label} (en ligne)', { label }) : label);
  let items = $state<Item[]>([]);
  let chosen = $state<Record<string, DownloadProgress>>({});
  let resolved = $state<Record<string, Resolved>>({});
  let seeing = $state<string | null>(null);

  async function load() {
    const out = await api<{ items: Item[]; chosen: Record<string, DownloadProgress> }>('downloads');
    items = out.items;
    chosen = out.chosen;
  }

  async function see(id: string) {
    seeing = id;
    resolved[id] = await api<Resolved>('downloads/resolve', { id });
    seeing = null;
  }

  /** La question posée avant de télécharger : nom, taille réelle, source et destination. */
  function question(r: Resolved): string {
    return [t('Télécharger {name} ({size})', { name: r.name ?? '', size: mo(r.size ?? 0) }), t('depuis {url}', { url: r.url ?? '' }), t('vers {dest} ?', { dest: r.dest ?? '' })].join('\n');
  }

  async function go(id: string) {
    const r = resolved[id];
    if (!(await confirmBox(question(r), { confirm: t('Télécharger') }))) return;
    const out = await api('downloads/start', { id, confirmed: true });
    if (!out.ok) await notice(out.error);
    delete resolved[id];
    await load();
    await status.refresh();
  }

  /** Un fichier choisi sur Hugging Face : on montre le nom, la taille réelle et la source, puis on demande confirmation. */
  async function downloadChosen(id: string) {
    const r = await api<Resolved>('downloads/resolve', { id });
    if (!r.ok) {
      await notice(r.error ?? t('fichier introuvable'));
      return;
    }
    if (!(await confirmBox(question(r), { confirm: t('Télécharger') }))) return;
    const out = await api('downloads/start', { id, confirmed: true });
    if (!out.ok) await notice(out.error);
    await load();
    await status.refresh();
  }

  onMount(() => {
    void load();
    const timer = setInterval(() => void load(), 1500);
    return () => clearInterval(timer);
  });

  /** Où est le programme, et pour un moteur géré sa version (lot 3 des mises à jour). */
  function engineDetail(e: { binary: string | null; engine?: EngineFound | null }, missing: string): string {
    const found = e.engine;
    if (!found) return e.binary ?? missing;
    if (found.origin === 'managed') {
      const version = found.variant ? `${found.version ?? ''} (${found.variant})` : (found.version ?? '');
      return t('{version}, géré par Scriibe — {path}', { version, path: found.path });
    }
    if (found.origin === 'system') return t('moteur du système, version non suivie par Scriibe — {path}', { path: found.path });
    return t('rangé par Scriibe avant les moteurs gérés, version inconnue — {path}', { path: found.path });
  }

  /** Un moteur géré qui sert, avec une version précédente gardée : le bouton « Revenir à la version précédente » (lot 4). */
  interface Back {
    id: 'whisper' | 'llama';
    label: string;
    now: string;
    before: string;
  }
  const versionOf = (v: string | null | undefined, variant: string | null | undefined) => (variant ? `${v ?? ''} (${variant})` : (v ?? ''));
  let backs = $derived.by((): Back[] => {
    if (!s) return [];
    const out: Back[] = [];
    for (const [id, label, e] of [['whisper', 'whisper.cpp', s.whisper], ['llama', 'llama.cpp', s.llama]] as const) {
      if (e.engine?.origin === 'managed' && e.previous) {
        out.push({ id, label, now: versionOf(e.engine.version, e.engine.variant), before: versionOf(e.previous.version, e.previous.variant) });
      }
    }
    return out;
  });
  let going = $state<string | null>(null);

  /** Retour manuel : la version précédente est essayée avec les modèles configurés ; refusée, rien ne change et la page dit pourquoi. */
  async function goBack(b: Back) {
    if (!(await confirmBox([t('Revenir à {engine} {version} ?', { engine: b.label, version: b.before }), t('Scriibe essaie d’abord cette version avec tes modèles ; si elle ne les lit pas, rien ne change. Le changement joue à la prochaine dictée.')].join('\n'), { confirm: t('Revenir') }))) return;
    going = b.id;
    try {
      const out = await api<{ ok: boolean; error?: string; to?: string }>('engines/back', { id: b.id });
      if (out.ok) await notice(t('{engine} est revenu à la version {version} ; elle sert à la prochaine dictée.', { engine: b.label, version: b.before }));
      else await notice(out.error ? t(out.error) : t('retour impossible'));
    } finally {
      going = null;
      await status.refresh();
    }
  }

  let rows = $derived(
    s
      ? [
          { label: 'whisper-server', ok: !!s.whisper.binary, detail: engineDetail(s.whisper, t('à installer ci-dessous')) },
          { label: t('Modèle Whisper'), ok: s.whisper.models.length > 0, detail: s.whisper.models.map(base).join(', ') || t('à installer ci-dessous') },
          { label: 'llama-server', ok: !!s.llama.binary, detail: engineDetail(s.llama, t('à installer ci-dessous — seulement si la mise au propre est activée')) + (s.llama.vulkan_proposed ? ' — ' + t('carte graphique détectée : « llama-server (carte graphique Vulkan) » ci-dessous peut accélérer la mise au propre') : '') },
          { label: t('Modèle de mise au propre (GGUF)'), ok: s.llama.models.length > 0, detail: s.llama.models.map(base).join(', ') || t('à installer ci-dessous') },
          { label: t('Micro'), ok: s.microphones.length > 0, detail: s.microphones.join(' | ') || t('aucun micro détecté') },
          { label: t('Touche globale'), ok: !s.keys_error, detail: s.keys_error ?? (s.translate_label ? t('{key} ({translate} : traduire)', { key: keyName(s.dictation_label), translate: keyName(s.translate_label) }) : keyName(s.dictation_label)) },
        ]
      : [],
  );
</script>

<Card id="install-etat-de-linstallation" title={t('État de l’installation')} help="engines">
  <table>
    <tbody>
      {#each rows as r (r.label)}
        <tr><td class={r.ok ? 'ok' : 'bad'}>{r.ok ? '✔' : '✘'}</td><td>{r.label}</td><td class="muted">{r.detail}</td></tr>
      {/each}
    </tbody>
  </table>
  {#each s?.engine_notices ?? [] as notice (notice)}<p class="bad">{t(notice)}</p>{/each}
  {#each backs as b (b.id)}
    <div class="item">
      <b>{b.label}</b>
      <span class="muted">{t('{version} est en service ; la version précédente {previous} est gardée.', { version: b.now, previous: b.before })}</span>
      <div>
        <button onclick={() => goBack(b)} disabled={going !== null} title={t('Essaie d’abord la version précédente avec tes modèles ; si elle ne passe pas l’essai, rien ne change.')}>
          {going === b.id ? t('Essai en cours…') : t('Revenir à la version précédente ({version})', { version: b.before })}
        </button>
      </div>
    </div>
  {/each}
</Card>

<EngineVersions />

{#snippet offer(it: Item)}
  {@const p = it.progress}
  {@const r = resolved[it.id]}
  <div class="item">
    <b>{t(it.label)}</b>
    <div class="muted">{t(it.detail)}</div>
    {#if p.state === 'running'}
      <div class="bar"><div style="width: {percent(p.done ?? 0, p.total ?? 0)}%"></div></div>
      <span class="muted">{mo(p.done ?? 0)} / {mo(p.total ?? 0)} ({percent(p.done ?? 0, p.total ?? 0)} %)</span>
    {:else if p.state === 'done'}
      <span class="ok">{t('✔ installé')}</span>
    {:else if r?.ok}
      <div class="muted">{r.name} — <b>{mo(r.size ?? 0)}</b><br />{t('Source : {url}', { url: r.url ?? '' })}<br />{t('Destination : {dest}', { dest: r.dest ?? '' })}</div>
      <button class="primary" onclick={() => go(it.id)}>{online(t('Télécharger ({size})', { size: mo(r.size ?? 0) }))}</button>
    {:else}
      <button onclick={() => see(it.id)} disabled={seeing === it.id}>{seeing === it.id ? t('Recherche…') : online(t('Voir la taille et la source'))}</button>
      {#if r && !r.ok}<div class="bad">{r.error}</div>{/if}
      {#if p.state === 'failed'}<div class="bad">{t('Échec : {error}', { error: p.error ?? '' })}</div>{/if}
    {/if}
  </div>
{/snippet}

{#snippet systemEngines()}
  {#if settings.value}
    <div class="item">
      <label><input type="checkbox" checked={settings.value.useSystemEngines} onchange={(e) => settings.change({ useSystemEngines: e.currentTarget.checked })} />
        {t('Utiliser d’abord les moteurs du système (réglage avancé)')}</label>
      <div class="muted">{t('Pour qui installe ou compile whisper.cpp et llama.cpp lui-même (Homebrew, /usr/bin, PATH) : ils passent alors avant les moteurs gérés et vérifiés par Scriibe. Pris en compte au prochain lancement de Scriibe.')}</div>
    </div>
  {/if}
{/snippet}

{#if mac}
  <Card help="engines" id="install-les-programmes" title={t('Les programmes')} intro={t('Sur Mac, ces deux programmes sont ceux de Scriibe, vérifiés par la signature de l’auteur ; la mise à jour de Scriibe les renouvelle. Rien n’est téléchargé sans ton accord : « Voir » affiche le nom, la taille réelle et la source, puis il faut confirmer.')}>
    {#each items.filter((i) => i.kind === 'program') as it (it.id)}{@render offer(it)}{/each}
    <div class="item"><b>{t('Ou avec Homebrew')}</b> <span class="muted">{t('Un programme de Homebrew ne passe avant ceux de Scriibe que si tu coches « Utiliser d’abord les moteurs du système » ci-dessous.')}</span><pre>brew install whisper-cpp
brew install llama.cpp</pre></div>
    <p class="muted">{t('La carte graphique du Mac (Metal) est utilisée automatiquement par llama.cpp.')}</p>
    {@render systemEngines()}
  </Card>
{:else}
  <Card help="engines" id="install-les-programmes" title={t('Les programmes')} intro={t('Rien n’est téléchargé sans ton accord : « Voir » affiche le nom, la taille réelle et la source, puis il faut confirmer.')}>
    {#each items.filter((i) => i.kind === 'program') as it (it.id)}{@render offer(it)}{/each}
    {@render systemEngines()}
  </Card>
{/if}

<ModelsFolder />

<InstalledModels />

<Card help="engines" id="install-modeles-recommandes" title={t('Modèles recommandés')} intro={t('Des modèles essayés avec Scriibe, pour démarrer sans chercher. Un modèle déjà dans LM Studio n’a pas besoin d’être retéléchargé : choisis son dossier dans « Dossier des modèles ». D’autres modèles se trouvent dans la carte suivante.')}>
  {#each items.filter((i) => i.kind !== 'program') as it (it.id)}{@render offer(it)}{/each}
</Card>

<HubSearch {chosen} download={downloadChosen} />

<style>
  .item { margin: 12px 0; }
</style>
