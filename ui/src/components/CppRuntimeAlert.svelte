<script lang="ts">
  import { openLink } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { status } from '../lib/status.svelte';

  /** Windows : le composant Visual C++ de Microsoft manque ou est trop ancien, les moteurs planteraient au démarrage. Scriibe dit quoi
   *  installer et ouvre l'adresse de Microsoft dans le navigateur, au clic ; il ne télécharge ni n'installe rien lui-même. */
  let runtime = $derived(status.value?.cpp_runtime);
</script>

{#if runtime?.problem}
  <p class="alert" role="alert">{t(runtime.problem)}</p>
  <p><a href={runtime.url} onclick={(e) => openLink(e, runtime.url)}>{t('Télécharger Visual C++ chez Microsoft (19 Mo, droits d’administrateur demandés)')}</a></p>
{/if}

<style>
  .alert { color: var(--warn); font-weight: 600; }
</style>
