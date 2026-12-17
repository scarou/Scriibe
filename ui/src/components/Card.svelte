<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import type { HelpId } from '../lib/help';
  import { saveFold, savedFold } from '../lib/folds';
  import { t } from '../lib/i18n.svelte';
  import { nav } from '../lib/nav.svelte';
  import type { TabId } from '../lib/tabs';
  import { view } from '../lib/view.svelte';
  import HelpButton from './HelpButton.svelte';

  /**
   * Une carte repliable, comme dans Scribe : le titre est le bouton (chevron vers le bas : dépliée) et, repliée, la carte ne garde que
   * son titre. `id` sert d'ancre (nav.go) et de clé de mémoire du pli ; `intro` est le texte d'explication sous le titre.
   * Le contenu reste dans la page quand la carte est repliée (un brouillon ou un chrono en cours n'est pas perdu).
   *
   * Deux choses viennent de l'affichage (`view.svelte.ts`, registre `menus.json`) : en « Essentiel », une carte avancée n'est pas à l'écran
   * (sauf si elle sert, ou si un lien l'a demandée : elle porte alors le bandeau « Réglage avancé ») ; une carte verrouillée (il manque une
   * étape) garde son titre, dit laquelle et y mène d'un clic, et son contenu n'est pas dans la page.
   */
  let { title, id, help = undefined, intro = undefined, folded: initiallyFolded = false, accent = false, children }: {
    title: string;
    id: string;
    help?: HelpId;
    intro?: string;
    /** Repliée tant que l'utilisateur n'a pas choisi. */
    folded?: boolean;
    /** Carte mise en avant (bordure de la couleur d'accent) : un essai en cours, un formulaire d'édition, l'assistant. */
    accent?: boolean;
    children: Snippet;
  } = $props();

  let folded = $state(untrack(() => savedFold(id) ?? view.fold(id, initiallyFolded)));
  let shown = $derived(view.shown(id));
  let revealedOnly = $derived(view.onlyRevealed(id));
  let lock = $derived(view.lock(id));

  function toggle() {
    folded = !folded;
    saveFold(id, folded);
  }
</script>

{#if shown}
<section class="card fold-card" class:accent {id} data-folded={folded} data-locked={lock ? 'true' : undefined}>
  <div class="head">
    <h2>
      <button class="fold" type="button" aria-expanded={!folded} onclick={toggle} title={folded ? t('Déplier') : t('Replier')}>
        <span class="chevron" class:closed={folded}>⌄</span>{title}
      </button>
    </h2>
    {#if help}<HelpButton section={help} />{/if}
  </div>
  <div class="content" hidden={folded}>
    {#if revealedOnly}
      <p class="advanced-note">{t('Réglage avancé')} · <button class="linkbtn" type="button" onclick={() => void view.set('advanced')}>{t('Tout afficher')}</button></p>
    {/if}
    {#if lock}
      <p class="lock">{t(lock.message)}</p>
      <button type="button" onclick={() => void nav.go(lock.page as TabId, lock.anchor)}>{t(lock.button)}</button>
    {:else}
      {#if intro}<p class="intro">{intro}</p>{/if}
      {@render children()}
    {/if}
  </div>
</section>
{/if}

<style>
  .fold-card { padding: 14px 18px; }
  .accent { border-color: var(--accent); }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  h2 { margin: 0; flex: 1; font-size: 1.05rem; }
  .fold { all: unset; cursor: pointer; display: flex; align-items: center; gap: 8px; font-weight: 700; width: 100%; }
  .fold:focus-visible { outline: 2px solid var(--accent); border-radius: 6px; }
  .chevron { display: inline-block; width: 1em; color: var(--muted); transition: transform .15s; line-height: 1; }
  .chevron.closed { transform: rotate(-90deg); }
  .content { margin-top: 6px; }
  .intro { color: var(--muted); font-size: .88rem; margin: 0 0 8px; }
  .advanced-note { color: var(--muted); font-size: .82rem; margin: 0 0 8px; }
  .lock { color: var(--muted); margin: 0 0 8px; }
  .linkbtn { all: unset; cursor: pointer; color: var(--accent); text-decoration: underline; }
  .linkbtn:focus-visible { outline: 2px solid var(--accent); border-radius: 4px; }
</style>
