/** Capsule mesurée par la page (px logiques), telle qu'envoyée à Scriibe. */
export interface Shape {
  width: number;
  height: number;
}

/**
 * La fenêtre de la pastille est-elle réduite à la capsule ? La page ne retire sa marge de 12 px qu'à ce moment : si elle la retirait dès
 * qu'une erreur s'affiche, la capsule sauterait de 12 px pendant les 1 à 3 tours (45 ms) que met Scriibe à réduire la fenêtre.
 * `shape` : la dernière mesure envoyée ; 1 px de tolérance pour l'arrondi de la taille intérieure.
 */
export function windowReduced(inner: { width: number; height: number }, shape: Shape | null): boolean {
  if (!shape) return false;
  return inner.width <= shape.width + 1 && inner.height <= shape.height + 1;
}
