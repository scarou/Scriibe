<script lang="ts">
  import PageHeader from '../components/PageHeader.svelte';
  import { nav } from '../lib/nav.svelte';
  import { settings } from '../lib/settings.svelte';
  import { t } from '../lib/i18n.svelte';
  import { tabDescription } from '../lib/tabs';
  import { view } from '../lib/view.svelte';
  import Install from './Install.svelte';
  import Settings from './Settings.svelte';
</script>

<PageHeader title={t('Moteurs et modèles')}>{t(tabDescription('engines'))}</PageHeader>

<!-- Affichage Essentiel, tant que la configuration de départ n'est pas faite : le chemin du novice passe par l'Accueil, pas par ces cartes. -->
{#if view.essential && settings.value && !settings.value.setupDone}
  <div class="card start-note">{t('La configuration de départ se fait sur l’Accueil.')} <button onclick={() => void nav.go('dashboard')}>{t('Aller à l’Accueil')}</button></div>
{/if}

<h2 class="part-title">{t('Moteurs')}</h2>
<Settings section="engines" />

<h2 class="part-title">{t('Modèles')}</h2>
<Install />

<style>
  .start-note { margin-bottom: 14px; }
</style>
