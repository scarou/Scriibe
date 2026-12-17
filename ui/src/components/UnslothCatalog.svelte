<script lang="ts">
  /** Catalogue Unsloth (C2, tâche 3) : les modèles proposés par Scriibe ; le choix fait télécharger puis charger le modèle par Unsloth Desktop. */
  import { onDestroy, onMount } from 'svelte';
  import { api } from '../lib/api';
  import { confirmBox } from '../lib/dialog.svelte';
  import { taille } from '../lib/display.svelte';
  import { t } from '../lib/i18n.svelte';
  import { mayGoOnline } from '../lib/offline';
  import { percent } from '../lib/format';
  import { loadLabel, type LoadView } from '../lib/unslothCatalog';
  import { settings } from '../lib/settings.svelte';

  interface Model {
    id: string;
    name: string;
    file: string;
    bytes: number;
    memoryGb: number;
    hint: string;
    cached: boolean | null;
    loaded: boolean;
  }
  interface Props {
    /** Appelé quand un chargement se termine : la ligne d'état d'Unsloth se relit. */
    changed?: () => void;
  }
  let { changed }: Props = $props();

  let view = $state<{ open: boolean; loaded: string | null; message: string; models: Model[] } | null>(null);
  let run = $state<LoadView>({ state: 'idle' });
  let error = $state('');
  let strictOffline = $derived(!mayGoOnline(!!settings.value?.strictOffline));
  let timer: ReturnType<typeof setInterval> | undefined;

  async function loadList() {
    view = await api('unsloth/models');
  }

  async function poll() {
    const was = run.state;
    run = await api<LoadView>('unsloth/progress');
    if (was === 'running' && run.state !== 'running') {
      await loadList();
      changed?.();
    }
  }

  onMount(() => {
    void loadList();
    void poll();
    timer = setInterval(() => void poll(), 1000);
  });
  onDestroy(() => clearInterval(timer));

  async function choose(m: Model) {
    error = '';
    if (view?.loaded && !m.loaded) {
      const ok = await confirmBox(t('Unsloth Desktop va décharger {loaded} pour charger {name}. Continuer ?', { loaded: view.loaded, name: m.name }), { confirm: t('Continuer') });
      if (!ok) return;
    }
    const out = await api<{ ok: boolean; error?: string }>('unsloth/load', { id: m.id, confirmed: true });
    if (!out.ok) error = out.error ?? '';
    await poll();
  }

  async function acknowledge() {
    await api('unsloth/ack', {});
    await poll();
  }

  const running = $derived(run.state === 'running');
  const canAsk = $derived(!!view?.open && !strictOffline && !running);
  function actionLabel(m: Model): string {
    return m.cached === true ? t('Charger') : m.cached === false ? t('Télécharger et charger') : t('Charger (télécharge si besoin)');
  }
</script>

<div class="catalog">
  <b>{t('Modèles proposés pour Scriibe')}</b>
  <p class="muted">{t('Unsloth Desktop télécharge le modèle depuis Hugging Face (dépôt unsloth) et le charge ; tu peux aussi charger un autre modèle dans Unsloth Desktop.')}</p>
  {#if strictOffline}<p class="muted">{t('Hors ligne strict : Unsloth Desktop peut aller chercher le modèle sur Internet. Charge-le dans Unsloth Desktop, ou décoche « Hors ligne strict » ({page:engines}) le temps de l\'installer.')}</p>{/if}
  {#if view && !view.open}<p class="warn">{view.message.includes('fermé') || !view.message ? t('Unsloth Desktop est fermé : ouvre-le, puis recommence.') : t(view.message)}</p>{/if}
  {#each view?.models ?? [] as m (m.id)}
    <div class="row line">
      <div>
        <b>{m.name}</b> <span class="muted">— {taille(m.bytes)} · {t('mémoire utilisée ≈ {n} Go', { n: m.memoryGb })}</span>
        {#if m.hint}<div class="muted">{t(m.hint)}</div>{/if}
      </div>
      {#if m.loaded}
        <span class="ok">{t('✔ chargé')}</span>
      {:else if run.state === 'running' && run.id === m.id}
        <div class="progress">
          {#if run.phase === 'downloading' && run.total > 0}
            <div class="bar"><div style="width: {percent(run.done, run.total)}%"></div></div>
          {/if}
          <span class="muted">{loadLabel(run, taille, t)}</span>
        </div>
      {:else}
        <button onclick={() => choose(m)} disabled={!canAsk}>{actionLabel(m)}</button>
      {/if}
    </div>
  {/each}
  {#if run.state === 'running'}
    {@const big = view?.models.find((x) => x.id === (run.state === 'running' ? run.id : ''))}
    {#if run.phase !== 'loading'}<p class="warn">{t('Le téléchargement peut durer plusieurs minutes{size}, selon ta connexion : laisse Unsloth Desktop ouvert et l’ordinateur allumé jusqu’à la fin.', { size: big && big.cached === false ? ' (' + taille(big.bytes) + ')' : '' })}</p>{/if}
    <p class="muted">{t('Pour annuler, utilise Unsloth Desktop.')}</p>
  {/if}
  {#if run.state === 'done'}<p class="ok">{t('✔ {name} est chargé dans Unsloth Desktop.', { name: run.name })} <button onclick={acknowledge}>{t('OK')}</button></p>{/if}
  {#if run.state === 'failed'}<p class="bad">{t(run.error)} <button onclick={acknowledge}>{t('OK')}</button></p>{/if}
  {#if error}<p class="bad">{t(error)}</p>{/if}
</div>

<style>
  .catalog { margin: 12px 0; }
  .line { justify-content: space-between; align-items: center; margin: 8px 0; }
  .progress { min-width: 14em; }
</style>
