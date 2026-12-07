<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { shareAt, splitLayout, SPLIT_MAX, SPLIT_MIN, SPLIT_STEP } from '../lib/split';

  /**
   * Poignée verticale entre deux cartes côte à côte (colonne du milieu de la grille, voir `lib/split.ts`) : glisser, ou flèches
   * gauche et droite, règle la part de la première carte ; double-clic, Début ou Échap rendent la largeur d'origine (`null`).
   * La part envoyée est celle qui s'affiche vraiment (plancher de largeur des cartes compris).
   */
  let { share, label, onchange }: { share: number; label: string; onchange: (share: number | null) => void } = $props();

  let dragging = false;

  function shown(wanted: number, pair: HTMLElement | null): number {
    return pair ? splitLayout(pair.getBoundingClientRect().width, wanted).share : wanted;
  }
  function move(e: PointerEvent) {
    if (!dragging) return;
    const pair = (e.currentTarget as HTMLElement).parentElement;
    if (!pair) return;
    const box = pair.getBoundingClientRect();
    onchange(shown(shareAt(e.clientX, box.left, box.width), pair));
  }
  function start(e: PointerEvent) {
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function key(e: KeyboardEvent) {
    const pair = (e.currentTarget as HTMLElement).parentElement;
    if (e.key === 'ArrowLeft') onchange(shown(share - SPLIT_STEP, pair));
    else if (e.key === 'ArrowRight') onchange(shown(share + SPLIT_STEP, pair));
    else if (e.key === 'Home' || e.key === 'Escape') onchange(null);
    else return;
    e.preventDefault();
  }
</script>

<div
  class="split-grip"
  role="slider"
  aria-orientation="horizontal"
  aria-valuemin={SPLIT_MIN}
  aria-valuemax={SPLIT_MAX}
  aria-valuenow={share}
  aria-valuetext={t('{n} % de la largeur pour la première carte', { n: share })}
  aria-label={label}
  title={t('Glisser pour régler la largeur des deux cartes ; double-clic pour revenir à la largeur d’origine')}
  tabindex="0"
  onpointerdown={start}
  onpointermove={move}
  onpointerup={() => (dragging = false)}
  onpointercancel={() => (dragging = false)}
  ondblclick={() => onchange(null)}
  onkeydown={key}
><span></span></div>

<style>
  .split-grip { display: flex; justify-content: center; align-items: center; align-self: stretch; min-height: 40px; margin-bottom: 14px; cursor: col-resize; touch-action: none; border-radius: 6px; }
  .split-grip span { width: 5px; height: 56px; border-radius: 3px; background: var(--line); }
  .split-grip:hover span, .split-grip:focus-visible span { background: var(--accent); }
  .split-grip:focus-visible { outline: 2px solid var(--accent); }
</style>
