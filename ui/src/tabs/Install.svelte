<script lang="ts">
  import { nav } from '../lib/nav.svelte';
  import Card from '../components/Card.svelte';
  import CppRuntimeAlert from '../components/CppRuntimeAlert.svelte';
  import { confirmBox, notice } from '../lib/dialog.svelte';
  import HelpButton from '../components/HelpButton.svelte';
  import { onMount } from 'svelte';
  import { api, type DownloadProgress, type EngineFound } from '../lib/api';
  import { settings } from '../lib/settings.svelte';
  import { view } from '../lib/view.svelte';
  import EngineVersions from '../components/EngineVersions.svelte';
  import HubSearch from '../components/HubSearch.svelte';
  import InstalledModels from '../components/InstalledModels.svelte';
  import ModelsFolder from '../components/ModelsFolder.svelte';
  import { base, percent } from '../lib/format';
  import { mo } from '../lib/display.svelte';
  import { keyName, t } from '../lib/i18n.svelte';
  import { status } from '../lib/status.svelte';
  import { cardLine, mayGoOnline } from '../lib/offline';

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
  /** « Hors ligne strict » : aucun téléchargement (modèles, programmes), même sur clic (C2, R2) ; les boutons sont grisés et une phrase sous
   *  les cartes dit quoi décocher. Le Rust refuse aussi : cette page n'envoie alors aucune requête. */
  let strictOffline = $derived(!mayGoOnline(!!settings.value?.strictOffline));  let items = $state<Item[]>([]);
  let chosen = $state<Record<string, DownloadProgress>>({});
  let resolved = $state<Record<string, Resolved>>({});
  let seeing = $state<string | null>(null);

  async function load() {
    const out = await api<{ items: Item[]; chosen: Record<string, DownloadProgress> }>('downloads');
    items = out.items;
    chosen = out.chosen;
  }

  async function see(id: string) {
    if (strictOffline) return;
    seeing = id;
    resolved[id] = await api<Resolved>('downloads/resolve', { id });
    seeing = null;
  }

  /** La question posée avant de télécharger : nom, taille réelle, source et destination. */
  function question(r: Resolved): string {
    return [t('Télécharger {name} ({size})', { name: r.name ?? '', size: mo(r.size ?? 0) }), t('depuis {url}', { url: r.url ?? '' }), t('vers {dest} ?', { dest: r.dest ?? '' })].join('\n');
  }

  async function go(id: string) {
    if (strictOffline) return;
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
    if (strictOffline) return;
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

  /** Les moteurs en service refusés au lancement : « Réinstaller » est ici, visible aussi en Essentiel. */
  interface Refused {
    damaged: { label: string; version: string }[];
    running: boolean;
    error: string | null;
    offline: boolean;
  }
  let refused = $state<Refused | null>(null);

  async function loadRefused() {
    refused = await api<Refused>('engines/damaged');
  }

  async function reinstall() {
    const out = await api('engines/reinstall', {});
    if (!out.ok) await notice(t(out.error));
    await loadRefused();
  }

  onMount(() => {
    void load();
    void loadRefused();
    const timer = setInterval(() => {
      void load();
      // Les sommes ne sont relues qu'à la fin d'une réparation.
      if (refused?.running) void loadRefused().then(() => status.refresh());
    }, 1500);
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

  /** « et N autres » : les modèles installés en plus de celui qui sert (la liste entière est dans « Modèles installés »). */
  function andOthers(n: number): string {
    return n === 0 ? '' : n === 1 ? t('et 1 autre (voir « Modèles installés »)') : t('et {n} autres (voir « Modèles installés »)', { n });
  }

  /** La ligne « Mise au propre » : le moteur en service et son modèle ; seul llama.cpp a un fichier (taille, « et N autres »). */
  function cleanupRow(): { ok: boolean; detail: string; more?: string } {
    const card = s?.cleanup_card;
    if (!card) return { ok: true, detail: '' };
    if (card.id === 'none') return { ok: true, detail: t('aucune (texte collé tel quel)') };
    if (card.id === 'llamaCpp') {
      const line = cardLine(card.model, card.others, card.size);
      if (!line.name) return { ok: false, detail: t('llama.cpp · aucun modèle choisi — à installer ci-dessous') };
      return { ok: true, detail: t('llama.cpp · {model} ({size})', { model: line.name, size: mo(line.size ?? 0) }), more: andOthers(line.others) };
    }
    const engine = card.id === 'openRouter' ? t('OpenRouter (en ligne)') : card.engine;
    const model = card.model || (card.id === 'unsloth' ? t('le modèle chargé dans Unsloth Desktop') : t('modèle à choisir dans les Réglages'));
    return { ok: true, detail: `${engine} · ${model}` };
  }

  let rows = $derived(
    s
      ? [
          { label: 'whisper-server', ok: !!s.whisper.binary, detail: engineDetail(s.whisper, t('à installer ci-dessous')) },
          { label: t('Modèle Whisper'), ok: s.whisper.models.length > 0, detail: s.whisper.models.length ? base(s.whisper.current ?? s.whisper.models[0]) : t('à installer ci-dessous'), more: andOthers(s.whisper.others ?? 0) },
          { label: 'llama-server', ok: !!s.llama.binary || (!!s.cleanup_card && s.cleanup_card.id !== 'llamaCpp'), detail: s.cleanup_card && s.cleanup_card.id !== 'llamaCpp' && !s.llama.binary ? t('non utilisé (moteur : {engine})', { engine: s.cleanup_card.engine }) : engineDetail(s.llama, t('à installer ci-dessous — seulement si la mise au propre est activée')) + (s.llama.vulkan_proposed ? ' — ' + t('carte graphique détectée : « llama-server (carte graphique Vulkan) » ci-dessous peut accélérer la mise au propre') : '') },
          { label: t('Mise au propre'), ...cleanupRow() },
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
        <tr><td class={r.ok ? 'ok' : 'bad'}>{r.ok ? '✔' : '✘'}</td><td>{r.label}</td><td class="muted">{r.detail}{#if r.more} — <button class="linkbtn" onclick={() => nav.go('engines', 'modeles-installes')}>{r.more}</button>{/if}</td></tr>
      {/each}
    </tbody>
  </table>
  <CppRuntimeAlert />
  {#if refused?.running}
    <p class="muted">{t('Réinstallation du moteur en cours…')}</p>
  {:else if refused?.damaged.length}
    {#each refused.damaged as d (d.label)}
      <p class="bad">{t('{engine} {version} a été modifié depuis son installation : Scriibe ne le lance pas.', { engine: d.label, version: d.version })}</p>
    {/each}
    {#if refused.offline}
      <p class="muted">{t('Hors ligne strict : décoche-le pour réinstaller.')}</p>
    {:else}
      <p><button onclick={() => void reinstall()}>{t('Réinstaller')}</button></p>
    {/if}
  {/if}
  {#if refused?.error}<p class="bad">{t('Réinstallation du moteur impossible — {e}', { e: t(refused.error) })}</p>{/if}
  {#each s?.engine_notices ?? [] as notice (notice)}<p class="bad">{t(notice)}</p>{/each}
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
      <button class="primary" onclick={() => go(it.id)} disabled={strictOffline}>{t('Télécharger ({size})', { size: mo(r.size ?? 0) })}</button>
    {:else}
      <button onclick={() => see(it.id)} disabled={seeing === it.id || strictOffline}>{seeing === it.id ? t('Recherche…') : t('Voir la taille et la source')}</button>
      {#if r && !r.ok}<div class="bad">{r.error}</div>{/if}
      {#if p.state === 'failed'}<div class="bad">{t('Échec : {error}', { error: p.error ?? '' })}</div>{/if}
    {/if}
  </div>
{/snippet}

{#snippet strictNote()}
  {#if strictOffline}<p class="warn">{t('Hors ligne strict : télécharger un modèle va sur Internet (Hugging Face). Décoche « Hors ligne strict » ({page:engines}) le temps de l\'installer, puis recoche-la.')}</p>{/if}
{/snippet}

{#snippet systemEngines()}
  <!-- Affichage Essentiel : la case « moteurs du système » n'est là que si elle est cochée (elle sert alors). -->
  {#if settings.value && (!view.essential || settings.value.useSystemEngines)}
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
    {#if !view.essential}
    <div class="item"><b>{t('Ou avec Homebrew')}</b> <span class="muted">{t('Un programme de Homebrew ne passe avant ceux de Scriibe que si tu coches « Utiliser d’abord les moteurs du système » ci-dessous.')}</span><pre>brew install whisper-cpp
brew install llama.cpp</pre></div>
    {/if}
    <p class="muted">{t('La carte graphique du Mac (Metal) est utilisée automatiquement par llama.cpp.')}</p>
    {@render strictNote()}
    {@render systemEngines()}
  </Card>
{:else}
  <Card help="engines" id="install-les-programmes" title={t('Les programmes')} intro={t('Rien n’est téléchargé sans ton accord : « Voir » affiche le nom, la taille réelle et la source, puis il faut confirmer.')}>
    {#each items.filter((i) => i.kind === 'program') as it (it.id)}{@render offer(it)}{/each}
    {@render strictNote()}
    {@render systemEngines()}
  </Card>
{/if}

<ModelsFolder />

<InstalledModels />

<Card help="engines" id="install-modeles-recommandes" title={t('Modèles recommandés')} intro={t('Des modèles essayés avec Scriibe, pour démarrer sans chercher. Un modèle déjà dans LM Studio n’a pas besoin d’être retéléchargé : choisis son dossier dans {carte:install-dossier-des-modeles}. D’autres modèles se trouvent dans la carte suivante.')}>
  {#each items.filter((i) => i.kind !== 'program') as it (it.id)}{@render offer(it)}{/each}
  {@render strictNote()}
</Card>

<HubSearch {chosen} download={downloadChosen} />

<style>
  .linkbtn { all: unset; cursor: pointer; color: var(--accent); text-decoration: underline; }
  .linkbtn:focus-visible { outline: 2px solid var(--accent); border-radius: 4px; }
  .item { margin: 12px 0; }
</style>
