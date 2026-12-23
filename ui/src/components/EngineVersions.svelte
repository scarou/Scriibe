<script lang="ts">
  import { onMount } from 'svelte';
  import Card from './Card.svelte';
  import { confirmBox, notice } from '../lib/dialog.svelte';
  import { api, openLink, type DownloadProgress } from '../lib/api';
  import { fmt, mo, when } from '../lib/display.svelte';
  import { t } from '../lib/i18n.svelte';
  import { percent } from '../lib/format';
  import { settings } from '../lib/settings.svelte';
  import { status } from '../lib/status.svelte';
  import {
    canReturnToDefault, engineBusyMessage, installId, marks, percentOf, progressOf, releaseLine, rowActions, rowShown, seconds, stateLabel, uninstallMessage, uninstallState,
    type Seen, type VersionRow,
  } from '../lib/engineVersions';

  type EngineId = 'whisper' | 'llama';
  const ENGINES: { id: EngineId; label: string }[] = [{ id: 'whisper', label: 'whisper.cpp' }, { id: 'llama', label: 'llama.cpp' }];

  interface Resolved { ok: boolean; error?: string; name?: string; size?: number; url?: string; dest?: string }
  interface Side { millis: number; speed: number | null; text: string; error: string | null; accepted?: boolean; right?: number | null; memory?: number | null }
  interface Diff { text: string; changed: boolean }
  interface Row { sample?: string; expected?: string | null; a: Side; b: Side; identical: boolean; diff: { a: Diff[]; b: Diff[] } | null }
  interface Summary { done: number; median_millis: number | null; median_speed: number | null }
  interface Result {
    ok: boolean; error?: string; engine: EngineId; a: { version: string; label: string }; b: { version: string; label: string };
    partial: boolean; silence_only?: boolean; rows: Row[];
    summary: { a: Summary; b: Summary; identical: number; of: number; accepted_a?: number; accepted_b?: number; right_a?: number | null; right_b?: number | null };
  }
  interface TestState {
    running: { id: EngineId; version: string; step: string } | null;
    results: Partial<Record<EngineId, Result>>;
    phrases: string[];
    recorded: boolean[];
  }
  interface Report { llama: Seen; whisper: Seen; unsloth: Seen }

  let rows = $state<Record<EngineId, VersionRow[]>>({ whisper: [], llama: [] });
  let progress = $state<Record<string, DownloadProgress>>({});
  let test = $state<TestState | null>(null);
  /** La version dont le panneau « Tester » est ouvert. */
  let testing = $state<{ id: EngineId; version: string; label: string } | null>(null);
  let recording = $state<number | null>(null);
  let recordingSeconds = $state(0);
  let busy = $state<string | null>(null);
  let watched = $state<{ ok: boolean; error?: string; strict?: boolean; report?: Report } | null>(null);
  let watching = $state(false);

  let strictOffline = $derived(!!settings.value?.strictOffline);
  let shown = $derived(ENGINES.filter((e) => rows[e.id].length > 0 && (e.id === 'whisper' ? status.value?.whisper : status.value?.llama)?.engine?.origin === 'managed'));

  async function load() {
    for (const e of ENGINES) rows[e.id] = await api<VersionRow[]>('engines/versions', { id: e.id });
    const out = await api<{ versions?: Record<string, DownloadProgress> }>('downloads');
    progress = out.versions ?? {};
    test = await api<TestState>('engines/test/state', {});
  }

  onMount(() => {
    void load();
    const timer = setInterval(() => void load(), 1500);
    return () => clearInterval(timer);
  });

  const question = (r: Resolved) =>
    [t('Télécharger {name} ({size})', { name: r.name ?? '', size: mo(r.size ?? 0) }), t('depuis {url}', { url: r.url ?? '' }), t('vers {dest} ?', { dest: r.dest ?? '' })].join('\n');

  /** Installer ou mettre en service : nom, taille réelle et source d'abord (comme « Voir la taille et la source »), puis confirmation. */
  async function fetchVersion(id: string, confirm: string, extra?: string, onDisk?: string) {
    busy = id;
    try {
      if (onDisk) {
        // Version déjà sur cet ordinateur : rien à télécharger, donc pas de carte de téléchargement (essai réel du 15/12).
        if (!(await confirmBox([t('{version} est déjà sur cet ordinateur : rien à télécharger.', { version: onDisk }), extra].filter(Boolean).join('\n'), { confirm }))) return;
      } else {
        const r = await api<Resolved>('downloads/resolve', { id });
        if (!r.ok) return void (await notice(r.error ? t(r.error) : t('fichier introuvable')));
        if (!(await confirmBox([question(r), extra].filter(Boolean).join('\n'), { confirm }))) return;
      }
      const out = await api('downloads/start', { id, confirmed: true });
      if (!out.ok) await notice(t(out.error));
    } finally {
      busy = null;
      await load();
      await status.refresh();
    }
  }

  const tryFirst = () => [t('Scriibe essaie d’abord cette version avec tes modèles ; si elle ne les lit pas, rien ne change. Le changement joue à la prochaine dictée.'), engineBusyMessage('trial', t)].join(' ');
  const install = (row: VersionRow) => fetchVersion(installId(row, true), t('Installer'));
  const putInService = (row: VersionRow) => fetchVersion(installId(row, false), t('Mettre en service'), tryFirst(), row.label);
  const reinstall = (row: VersionRow) => fetchVersion(installId(row, false), t('Réinstaller'));
  /** Le retour de la carte : un seul bouton. La version précédente gardée d'abord (essai avec tes modèles, rien à télécharger) ; sinon la version par défaut. */
  let going = $state<string | null>(null);
  function previousOf(id: EngineId): { version: string; label: string } | null {
    const e = id === 'whisper' ? status.value?.whisper : status.value?.llama;
    if (e?.engine?.origin !== 'managed' || !e.previous) return null;
    const version = e.previous.version ?? '';
    return { version, label: rows[id].find((r) => r.version === version)?.label ?? version };
  }
  async function goBack(id: EngineId, label: string, before: string) {
    if (!(await confirmBox([t('Revenir à {engine} {version} ?', { engine: label, version: before }), tryFirst()].join('\n'), { confirm: t('Revenir') }))) return;
    going = id;
    try {
      const out = await api<{ ok: boolean; error?: string; to?: string }>('engines/back', { id });
      if (out.ok) await notice(t('{engine} est revenu à la version {version} ; elle sert à la prochaine dictée.', { engine: label, version: before }));
      else await notice(out.error ? t(out.error) : t('retour impossible'));
    } finally {
      going = null;
      await status.refresh();
      await load();
    }
  }
  /** « Désinstaller » : le serveur dit d'abord ce qu'il supprimerait (ou pourquoi il refuse), puis confirmation, puis suppression définitive. */
  async function uninstall(id: EngineId, engineLabel: string, row: VersionRow) {
    busy = row.version;
    try {
      const preview = await api<{ ok: boolean; error?: string; size?: number; previous?: boolean }>('engines/uninstall', { id, version: row.version });
      if (!preview.ok) return void (await notice(t(preview.error ?? 'désinstallation impossible')));
      if (!(await confirmBox(uninstallMessage(engineLabel, row.label, mo(preview.size ?? 0), !!preview.previous, t), { confirm: t('Désinstaller'), danger: true }))) return;
      const out = await api<{ ok: boolean; error?: string; leftover?: boolean }>('engines/uninstall', { id, version: row.version, confirmed: true });
      if (!out.ok) await notice(t(out.error ?? 'désinstallation impossible'));
      else if (out.leftover) await notice(t('{version} est désinstallée ; des fichiers tenus ouverts seront retirés au prochain nettoyage.', { version: row.label }));
    } finally {
      busy = null;
      await status.refresh();
      await load();
    }
  }
  const backToDefault = (id: EngineId) => {
    const def = rows[id].find((r) => r.default && r.program);
    // `programme@version` (et non le programme seul) : l'avancement et l'échec s'affichent alors sur la ligne de cette version.
    if (def?.program) {
      const onDisk = def.state === 'previous' || def.state === 'installed' ? def.label : undefined;
      void fetchVersion(installId(def, false), t('Revenir à la version par défaut'), tryFirst(), onDisk);
    }
  };

  function openTest(id: EngineId, row: VersionRow) {
    testing = { id, version: row.version, label: row.label };
  }

  async function startRecording(index: number) {
    const out = await api<{ ok: boolean; error?: string }>('engines/test/record/start', {});
    if (!out.ok) return void (await notice(t(out.error ?? 'micro indisponible')));
    recording = index;
    recordingSeconds = 0;
    const began = Date.now();
    const timer = setInterval(() => {
      recordingSeconds = Math.floor((Date.now() - began) / 1000);
      // 15 s au plus par phrase : la page arrête la prise d'elle-même.
      if (recording !== index) clearInterval(timer);
      else if (recordingSeconds >= 15) void stopRecording();
    }, 250);
  }

  async function stopRecording() {
    const index = recording;
    if (index === null) return;
    recording = null;
    const out = await api<{ ok: boolean; error?: string }>('engines/test/record/stop', { index });
    if (!out.ok) await notice(t(out.error ?? 'micro indisponible'));
    await load();
  }

  async function run() {
    if (!testing) return;
    const out = await api<{ ok: boolean; error?: string }>('engines/test/start', { id: testing.id, version: testing.version });
    if (!out.ok) await notice(t(out.error ?? 'test impossible'));
    await load();
  }

  async function clearTakes() {
    await api('engines/test/clear', {});
    await load();
  }

  /** « Installer » une nouveauté : le serveur la note, puis le chemin habituel (source et taille montrées, confirmation). */
  async function installUpstream(kind: 'llama' | 'whisper' | 'unsloth') {
    const out = await api<{ ok: boolean; error?: string; engine?: EngineId; version?: string }>('engines/upstream', { kind });
    if (!out.ok || !out.engine) return void (await notice(t(out.error ?? 'fichier introuvable')));
    await load();
    const row = rows[out.engine].find((r) => r.version === out.version);
    if (!row?.program) return;
    if (row.state !== 'to-download') return void (await notice(t('{version} est déjà sur cet ordinateur : rien à télécharger.', { version: row.label })));
    await fetchVersion(installId(row, true), t('Installer'), t('Cette version n’est pas vérifiée par Scriibe : seule la somme publiée par GitHub est contrôlée. Elle s’installe à côté, sans remplacer celle en service.'));
  }

  async function watch(refresh: boolean) {
    watching = true;
    try {
      watched = await api('engines/watch', { refresh });
    } finally {
      watching = false;
    }
  }

  const result = (id: EngineId) => test?.results?.[id];
  const speed = (v: number | null | undefined) => (v === null || v === undefined ? '—' : fmt(Math.round(v * 10) / 10));
</script>

{#snippet words(list: Diff[], side: 'old' | 'new')}
  {#each list as w, i (i)}<span class:gone={w.changed && side === 'old'} class:added={w.changed && side === 'new'}>{w.text}</span>{' '}{/each}
{/snippet}

{#snippet sideText(s: Side, list: Diff[] | null, which: 'old' | 'new')}
  {#if s.error}<span class="bad">{t('échec : {error}', { error: t(s.error) })}</span>
  {:else if list}{@render words(list, which)}
  {:else}{s.text || '…'}{/if}
{/snippet}

{#snippet resultTable(id: EngineId, r: Result)}
  <div class="result">
    <div><b>{r.a.label}</b> ({t('en service')}) → <b>{r.b.label}</b> ({t('testée')})</div>
    {#if r.silence_only}<div class="muted">{t('Aucune phrase lue : le test vérifie seulement que la version démarre et répond (une seconde de silence).')}</div>{/if}
    {#if r.partial}<div class="warn">{t('Résultat partiel : une dictée a commencé ou une phrase a manqué, le test s’est arrêté.')}</div>{/if}
    <table>
      <thead><tr><th></th><th>{t('En service')}</th><th>{t('Testée')}</th></tr></thead>
      <tbody>
        {#each r.rows as row, i (i)}
          <tr>
            <td class="muted phrase">{row.sample ?? row.expected ?? t('silence')}</td>
            <td>
              {@render sideText(row.a, row.diff?.a ?? null, 'old')}
              <div class="muted">{seconds(row.a.millis, fmt)}{#if row.a.speed} · {speed(row.a.speed)} {t('jetons/s')}{/if}{#if row.a.right !== undefined && row.a.right !== null} · {t('mots justes : {share}', { share: percentOf(row.a.right) })}{/if}{#if id === 'llama' && row.a.accepted === false} · <span class="bad">{t('écartée par le garde-fou')}</span>{/if}</div>
            </td>
            <td>
              {@render sideText(row.b, row.diff?.b ?? null, 'new')}
              <div class="muted">{seconds(row.b.millis, fmt)}{#if row.b.speed} · {speed(row.b.speed)} {t('jetons/s')}{/if}{#if row.b.right !== undefined && row.b.right !== null} · {t('mots justes : {share}', { share: percentOf(row.b.right) })}{/if}{#if id === 'llama' && row.b.accepted === false} · <span class="bad">{t('écartée par le garde-fou')}</span>{/if} · {row.identical ? t('texte identique') : t('texte différent')}</div>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p>{t('Résumé sur {total} phrases. Chaque ligne se lit « version en service → version testée ».', { total: r.summary.of })}</p>
    <ul>
      <li>{t('Durée médiane par phrase : {a} → {b}', { a: seconds(r.summary.a.median_millis, fmt), b: seconds(r.summary.b.median_millis, fmt) })}</li>
      {#if id === 'llama'}
        <li>{t('Vitesse médiane de génération : {a} → {b} jetons/s', { a: speed(r.summary.a.median_speed), b: speed(r.summary.b.median_speed) })}</li>
        <li>{t('Garde-fous de Scriibe (sorties jugées utilisables) : {a} → {b} sur {total}', { a: r.summary.accepted_a ?? 0, b: r.summary.accepted_b ?? 0, total: r.summary.of })}</li>
      {:else if !r.silence_only}
        <li>{t('Mots justes : {a} → {b}', { a: percentOf(r.summary.right_a), b: percentOf(r.summary.right_b) })}</li>
      {/if}
      {#if r.rows[0]?.a.memory && r.rows[0]?.b.memory}
        <li>{t('Mémoire occupée par le moteur, modèle chargé (environ) : {a} → {b}', { a: mo(r.rows[0].a.memory), b: mo(r.rows[0].b.memory) })}</li>
      {/if}
      <li>{t('Textes identiques (les deux versions écrivent la même chose) : {n} sur {total}', { n: r.summary.identical, total: r.summary.of })}</li>
    </ul>
    <p class="muted">{t('Pas de verdict : c’est à toi de juger. Le résultat reste en mémoire jusqu’à la fermeture de Scriibe.')}</p>
  </div>
{/snippet}

{#snippet testPanel(panel: { id: EngineId; version: string; label: string })}
  {@const running = test?.running}
  {@const done = result(panel.id)}
  <div class="item panel">
    <b>{t('Tester {version} contre la version en service', { version: panel.label })}</b>
    {#if panel.id === 'llama'}
      <p class="muted">{t('Les phrases types de l’essai des modes (mode Simple, langue de dictée en cours) passent avec tes réglages par la version en service, puis par celle-ci. Rien n’est changé.')}</p>
    {:else}
      <p class="muted">{t('Lis les trois phrases au micro : l’enregistrement reste en mémoire, n’est jamais écrit ni envoyé, et disparaît avec le résultat. Sans enregistrement, le test vérifie seulement que la version démarre et répond.')}</p>
      {#each test?.phrases ?? [] as phrase, i (i)}
        <div class="take">
          <span>{phrase}</span>
          {#if recording === i}
            <button onclick={stopRecording}>{t('Arrêter')} ({recordingSeconds} s)</button>
          {:else}
            <button onclick={() => startRecording(i)} disabled={recording !== null || !!running}>{test?.recorded[i] ? t('Refaire') : t('Enregistrer ma voix')}</button>
            {#if test?.recorded[i]}<span class="ok">{t('prise gardée')}</span>{/if}
          {/if}
        </div>
      {/each}
    {/if}
    <p class="warn" data-testid="test-warning">{engineBusyMessage('test', t)}</p>
    <div class="actions">
      <button class="primary" onclick={run} disabled={!!running || recording !== null}>{running ? (running.step === 'a' ? t('Test en cours : la version en service…') : t('Test en cours : la version testée…')) : t('Lancer le test')}</button>
      {#if panel.id === 'whisper'}<button onclick={clearTakes} disabled={!!running}>{t('Effacer les prises')}</button>{/if}
      <button onclick={() => (testing = null)} disabled={!!running}>{t('Fermer')}</button>
    </div>
    {#if done && !running}
      {#if done.ok}{@render resultTable(panel.id, done)}{:else}<div class="bad">{t(done.error ?? 'test impossible')}</div>{/if}
    {/if}
  </div>
{/snippet}

{#snippet watchLine(kind: 'llama' | 'whisper' | 'unsloth', label: string, seen: Seen | undefined, stable: boolean)}
  <tr>
    <td>{label}</td>
    <td>{#if stable}{releaseLine('stable', seen, when, t)}{:else}—{/if}</td>
    <td>{releaseLine('latest', seen, when, t)}</td>
    <td>
      {#if seen?.installable && shown.some((e) => e.id === (kind === 'whisper' ? 'whisper' : 'llama'))}
        <button onclick={() => installUpstream(kind)} disabled={busy !== null || strictOffline}>{t('Installer {version}', { version: seen.installable.tag })}</button>
      {:else if seen}
        <span class="muted">{t('pas de fichier pour cet ordinateur')}</span>
      {/if}
      {#if seen?.latest?.url}{@const link = seen.latest.url}<a href={link} onclick={(e) => openLink(e, link)}>{t('Voir sur GitHub')}</a>{/if}
    </td>
  </tr>
{/snippet}

{#if shown.length > 0}
  <Card help="engines" id="install-versions-des-moteurs" title={t('Versions des moteurs')} intro={t('Les versions que cette version de Scriibe a essayées. Une version s’installe à côté de celle en service, jamais par-dessus : tu peux la tester, la mettre en service, et revenir en arrière.')}>
    {#each shown as e (e.id)}
      <div class="item">
        <b>{e.label}</b>
        <table>
          <thead><tr><th>{t('Version')}</th><th>{t('Repères')}</th><th>{t('État')}</th><th></th></tr></thead>
          <tbody>
            {#each rows[e.id].filter((r) => rowShown(progress, r)) as row (row.version)}
              {@const actions = rowActions(row)}
              {@const p = progressOf(progress, row)}
              <tr>
                <td>{row.label}</td>
                <td class="muted">{marks(row, t).join(' · ')}</td>
                <td class={row.state === 'in-service' ? 'ok' : row.state === 'damaged' ? 'bad' : ''}>{stateLabel(row, t)}</td>
                <td><div class="buttons">
                  {#if p?.state === 'running'}
                    <span class="muted">{mo(p.done ?? 0)} / {mo(p.total ?? 0)} ({percent(p.done ?? 0, p.total ?? 0)} %)</span>
                  {:else}
                    {#if actions.install}<button onclick={() => install(row)} disabled={busy !== null || strictOffline}>{t('Installer')}</button>{/if}
                    {#if actions.reinstall}<button onclick={() => reinstall(row)} disabled={busy !== null || strictOffline}>{t('Réinstaller')}</button>{/if}
                    {#if actions.test}<button onclick={() => openTest(e.id, row)}>{t('Tester')}</button>{/if}
                    {#if actions.putInService}<button onclick={() => putInService(row)} disabled={busy !== null}>{t('Mettre en service')}</button>{/if}
                    {#if uninstallState(row) === 'allowed'}<button onclick={() => uninstall(e.id, e.label, row)} disabled={busy !== null || going !== null}>{t('Désinstaller')}</button>{/if}
                    {#if uninstallState(row) === 'set-aside'}
                      <button disabled title={t('Mise de côté par la mise à jour de Scriibe : gardée pour son « Revenir ».')}>{t('Désinstaller')}</button>
                      <span class="muted">{t('Mise de côté par la mise à jour de Scriibe : gardée pour son « Revenir ».')}</span>
                    {/if}
                    {#if p?.state === 'failed' && row.state !== 'in-service'}<div class="bad">{t('Échec : {error}', { error: p.error ?? '' })}</div>{/if}
                  {/if}
                </div></td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if strictOffline}<p class="warn">{t('Hors ligne strict : installer ou réinstaller une version va sur Internet ; décoche l’option pour le faire.')}</p>{/if}
        {#if previousOf(e.id)}
          {@const before = previousOf(e.id)!}
          <p class="muted">{t('La version précédente {previous} est gardée.', { previous: before.label })}</p>
          <button onclick={() => goBack(e.id, e.label, before.label)} disabled={going !== null || busy !== null} title={t('Essaie d’abord la version précédente avec tes modèles ; si elle ne passe pas l’essai, rien ne change.')}>
            {going === e.id ? t('Essai en cours…') : t('Revenir à la version précédente ({version})', { version: before.label })}
          </button>
        {:else if canReturnToDefault(rows[e.id])}
          <button onclick={() => backToDefault(e.id)} disabled={busy !== null}>{t('Revenir à la version par défaut')}</button>
        {/if}
        {#if testing?.id === e.id}{@render testPanel(testing)}{/if}
      </div>
    {/each}

    <div class="item">
      <b>{t('Nouvelles versions chez les auteurs')}</b>
      <p class="muted">{t('La recherche ne télécharge rien. « Installer » prend la version chez son auteur, sans attendre une version de Scriibe : elle n’est pas vérifiée par Scriibe, à toi de la tester avant de la mettre en service.')}</p>
      <div class="actions">
        <button onclick={() => watch(false)} disabled={watching || strictOffline}>{strictOffline ? t('Désactivé en hors ligne strict') : watching ? t('Recherche…') : t('Chercher les nouvelles versions (en ligne : interroge GitHub)')}</button>
        {#if watched?.ok}<button onclick={() => watch(true)} disabled={watching || strictOffline}>{t('Actualiser')}</button>{/if}
      </div>
      {#if watched && !watched.ok}<div class="bad">{t(watched.error ?? 'test impossible')}</div>{/if}
      {#if watched?.ok && watched.report}
        <table>
          <thead><tr><th></th><th>{t('Dernière stable')}</th><th>{t('Dernière build')}</th><th></th></tr></thead>
          <tbody>
            {@render watchLine('llama', 'llama.cpp', watched.report.llama, true)}
            {@render watchLine('whisper', 'whisper.cpp', watched.report.whisper, true)}
            {@render watchLine('unsloth', t('llama.cpp d’Unsloth'), watched.report.unsloth, false)}
          </tbody>
        </table>
      {/if}
    </div>
  </Card>
{/if}

<style>
  .item { margin: 12px 0; }
  .buttons { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
  .actions { display: flex; gap: 8px; flex-wrap: wrap; margin: 8px 0; }
  .panel { border: 1px solid var(--line); border-radius: 8px; padding: 10px 12px; }
  .take { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin: 6px 0; }
  .phrase { max-width: 14em; }
  .gone { background: color-mix(in srgb, var(--bad) 22%, transparent); text-decoration: line-through; border-radius: 3px; }
  .added { background: color-mix(in srgb, var(--ok) 22%, transparent); border-radius: 3px; }
  td, th { vertical-align: top; text-align: left; }
</style>
