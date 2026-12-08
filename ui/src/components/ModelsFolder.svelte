<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type ModelsState } from '../lib/api';
  import { notice } from '../lib/dialog.svelte';
  import { t } from '../lib/i18n.svelte';
  import { MAC_DENIED, summarize } from '../lib/modelsFolder';
  import { settings } from '../lib/settings.svelte';
  import { status } from '../lib/status.svelte';
  import Card from './Card.svelte';

  /**
   * Le dossier des modèles (chantier du dossier des modèles, tâche 4) : le dossier de Scriibe, où vont les téléchargements, et un dossier
   * choisi en plus (LM Studio, un magasin de modèles), lu sur place. Le chemin est le réglage `extraModelsFolder` (propre à l'ordinateur,
   * gardé après un redémarrage) ; « Aucun » le vide. Scriibe n'écrit jamais dans le dossier choisi.
   */
  let view = $state<ModelsState | null>(null);
  let lmStudio = $state<string | null>(null);
  let busy = $state(false);

  let chosen = $derived(settings.value?.extraModelsFolder.trim() ?? '');
  let summary = $derived(view ? summarize(view.extra) : null);
  let mac = $derived(status.os === 'macos');

  async function load() {
    view = await api<ModelsState>('models');
  }

  async function use(path: string) {
    busy = true;
    try {
      if (await settings.change({ extraModelsFolder: path })) await load();
    } finally {
      busy = false;
    }
  }

  async function choose() {
    busy = true;
    let out: { ok: boolean; path?: string | null; error?: string };
    try {
      out = await api('pick-folder', {});
    } finally {
      busy = false;
    }
    if (!out.ok) await notice(out.error ? t(out.error) : t('réglage refusé'));
    else if (out.path) await use(out.path);
  }

  onMount(() => {
    void load();
    void api<{ path: string | null }>('models/lm-studio').then((out) => (lmStudio = out.path));
    const timer = setInterval(() => void load(), 5000);
    return () => clearInterval(timer);
  });
</script>

<Card help="engines" id="install-dossier-des-modeles" title={t('Dossier des modèles')} intro={t('Scriibe range ses modèles dans son propre dossier. Tu peux lui en indiquer un autre en plus, celui de LM Studio par exemple : ses modèles sont lus sur place, sans copie, et Scriibe n’y modifie, n’y déplace ni n’y supprime jamais rien.')}>
  <table>
    <tbody>
      <tr><td>{t('Dossier de Scriibe')}</td><td class="muted">{view?.folder ?? ''} — {t('les téléchargements vont ici')}</td></tr>
      <tr><td>{t('Dossier choisi')}</td><td class={chosen ? '' : 'muted'}>{chosen || t('aucun')}</td></tr>
    </tbody>
  </table>
  {#if summary && chosen}
    <p class={summary.problem ? 'bad' : 'muted'}>{t(summary.message, { count: summary.count, adapted: summary.adapted })}</p>
    {#if view?.extra.status === 'denied' && mac}<p class="muted">{t(MAC_DENIED)}</p>{/if}
    {#if summary.ignored > 0}<p class="muted">{t('Fichiers d’autres formats ignorés (MLX, ONNX…) : {count}.', { count: summary.ignored })}</p>{/if}
  {/if}
  <div class="row">
    <button onclick={choose} disabled={busy}>{t('Choisir un dossier…')}</button>
    {#if lmStudio}
      <button onclick={() => use(lmStudio ?? '')} disabled={busy || chosen === lmStudio} title={lmStudio}>{t('Dossier de LM Studio')}</button>
    {/if}
    <button onclick={() => use('')} disabled={busy || !chosen}>{t('Aucun (dossier de Scriibe seul)')}</button>
  </div>
  {#if !lmStudio}<p class="muted">{t('LM Studio n’a pas été trouvé sur cet ordinateur : « Choisir un dossier… » accepte tout dossier de modèles.')}</p>{/if}
  <p class="muted">{t('Le choix est gardé après un redémarrage. Les modèles trouvés apparaissent dans « Modèles installés » et dans le choix du modèle (Moteurs).')}</p>
</Card>

<style>
  .row { display: flex; flex-wrap: wrap; gap: 8px; margin: 8px 0; }
</style>
