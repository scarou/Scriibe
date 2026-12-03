/**
 * Groupes repliables du menu de gauche. Fonctions pures : l'état est le dictionnaire `folds` de `uiState` (clé `menu-<groupe>`, `true` replié),
 * le même fichier `ui-state.json` que les cartes repliées : rien de nouveau côté programme. Le groupe de la page affichée reste
 * toujours visible, replié ou non (l'état retenu n'est pas touché : le groupe se replie dès qu'on change de page).
 */

export interface MenuGroup {
  id: string;
  tabs: readonly { id: string }[];
}

export type MenuFolds = Readonly<Record<string, boolean>>;

export const menuFoldKey = (groupId: string): string => `menu-${groupId}`;

/** Le groupe qui contient la page affichée ; `null` pour l'Aide, hors groupe. */
export function activeGroupId(groups: readonly MenuGroup[], tab: string): string | null {
  return groups.find((g) => g.tabs.some((x) => x.id === tab))?.id ?? null;
}

/** Replié selon l'état retenu (sans tenir compte de la page affichée). */
export function savedMenuFold(folds: MenuFolds, groupId: string): boolean {
  const key = menuFoldKey(groupId);
  // `hasOwn` : une clé héritée de l'objet ne doit rien rendre.
  return Object.hasOwn(folds, key) && folds[key] === true;
}

/** Replié à l'écran : retenu replié, sauf si c'est le groupe de la page affichée. */
export function isMenuFolded(folds: MenuFolds, groupId: string, activeId: string | null): boolean {
  return groupId !== activeId && savedMenuFold(folds, groupId);
}

/** Le nouvel état retenu après un clic sur le titre d'un groupe : plie s'il est ouvert, rouvre s'il est replié.
 * Le groupe de la page affichée ne se replie pas (rien ne change). */
export function toggleMenuGroup(folds: MenuFolds, groupId: string, activeId: string | null): Record<string, boolean> {
  const next = { ...folds };
  if (groupId === activeId) return next;
  next[menuFoldKey(groupId)] = !savedMenuFold(folds, groupId);
  return next;
}

/** Ne garde de `folds` (qui porte aussi les cartes) que ce qui concerne le menu. */
export function menuFoldsOf(folds: MenuFolds, groups: readonly MenuGroup[]): Record<string, boolean> {
  const out: Record<string, boolean> = {};
  for (const g of groups) if (Object.hasOwn(folds, menuFoldKey(g.id))) out[menuFoldKey(g.id)] = folds[menuFoldKey(g.id)];
  return out;
}
