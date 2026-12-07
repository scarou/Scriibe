/**
 * Deux cartes côte à côte dont on règle la largeur par une poignée verticale placée entre elles (Tableau de bord : « Mots dictés par
 * jour » et « Où je dicte » ; Dictionnaire : « Mots à écrire exactement » et « Corrections »). La largeur choisie est une **part** de la
 * place disponible (en %), pas une largeur en pixels : elle suit la fenêtre quand on l'agrandit ou la rétrécit. Elle est retenue
 * d'un lancement à l'autre dans le fichier d'états de Scriibe (`uiState`, entrées `dashboardSplit` et `dictionarySplit`).
 *
 * Aucune carte ne descend sous `MIN_CARD` : si la place manque pour deux cartes de cette largeur, elles passent l'une sous l'autre ;
 * sinon la part retenue est ramenée, pour l'affichage seulement, de quoi laisser `MIN_CARD` à chacune.
 */

/** Bornes de la part de la première carte (%), les mêmes que celles du programme (`crates/platform/src/ui_state.rs`, `SPLIT`). */
export const SPLIT_MIN = 20;
export const SPLIT_MAX = 80;
/** Largeur de la colonne de la poignée (px) : elle sert aussi d'espace entre les deux cartes. */
export const GRIP = 14;
/** Largeur en dessous de laquelle une carte ne descend pas (px) : un champ de saisie (220 px) et ses marges y tiennent. */
export const MIN_CARD = 280;
/** Pas d'une flèche du clavier sur la poignée (%). */
export const SPLIT_STEP = 2;

export interface SplitLayout {
  /** Les deux cartes l'une sous l'autre (place insuffisante), sans poignée. */
  stacked: boolean;
  /** `grid-template-columns` de la paire (carte, poignée, carte ; une seule colonne quand elles sont l'une sous l'autre). */
  columns: string;
  /** Part réellement affichée de la première carte (%), après le plancher `MIN_CARD`. */
  share: number;
}

/** Part ramenée entre les bornes, en entier. */
export function clampSplit(n: number): number {
  return Math.min(SPLIT_MAX, Math.max(SPLIT_MIN, Math.round(n)));
}

/** La part retenue si elle est utilisable, sinon `null` (largeur d'origine). */
export function savedSplit(n: number | undefined): number | null {
  return n !== undefined && Number.isFinite(n) && n >= SPLIT_MIN && n <= SPLIT_MAX ? Math.round(n) : null;
}

/** Disposition d'une paire large de `width` px dont la première carte prend `share` % de la place. Largeur encore inconnue (0, avant
 * la première mesure) : côte à côte, à la part demandée. */
export function splitLayout(width: number, share: number): SplitLayout {
  const wanted = clampSplit(share);
  if (!(width > 0)) return { stacked: false, columns: `minmax(0, ${wanted}fr) ${GRIP}px minmax(0, ${100 - wanted}fr)`, share: wanted };
  if (width < 2 * MIN_CARD + GRIP) return { stacked: true, columns: 'minmax(0, 1fr)', share: wanted };
  const room = width - GRIP;
  const first = Math.min(room - MIN_CARD, Math.max(MIN_CARD, Math.round((room * wanted) / 100)));
  return { stacked: false, columns: `minmax(0, ${first}fr) ${GRIP}px minmax(0, ${room - first}fr)`, share: Math.round((first / room) * 100) };
}

/** La part qui place le milieu de la poignée sous le pointeur (`x`), dans une paire qui commence à `left` et large de `width` px. */
export function shareAt(x: number, left: number, width: number): number {
  const room = width - GRIP;
  if (!(room > 0)) return 50;
  return clampSplit(((x - left - GRIP / 2) / room) * 100);
}
