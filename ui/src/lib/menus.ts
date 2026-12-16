import registry from '../../../crates/core/data/menus.json';

/**
 * Le chemin qu'un message cite (« Configurer → Moteurs et modèles → Versions des moteurs »), construit à partir des vrais libellés des menus.
 * Un message ne l'écrit jamais à la main : il porte un jeton, `{page:engines}` ou `{carte:install-versions-des-moteurs}`, que `translate`
 * (`i18n.ts`) remplace. Le registre est `crates/core/data/menus.json`, lu aussi par le programme (`crates/core/src/menus.rs`) ; le test
 * `menus.test.ts` le tient d'accord avec les menus (`tabs.ts`) et les cartes de la page, et refuse tout jeton qui ne vise rien.
 */
export interface MenuRegistry {
  groups: { id: string; label: string }[];
  pages: { id: string; label: string; group?: string }[];
  cards: { id: string; title: string; page: string }[];
}

export const menus: MenuRegistry = registry;

export const SEPARATOR = ' → ';

/** Les jetons d'un texte : `{page:identifiant}` et `{carte:identifiant}`. */
export const TOKEN = /\{(page|carte):([^{}\s]+)\}/g;

/** Le chemin d'une page (groupe puis libellé), `null` si elle n'existe pas. `label` traduit un libellé français (l'identité en français). */
export function pagePath(id: string, label: (french: string) => string = (s) => s, reg: MenuRegistry = menus): string | null {
  const page = reg.pages.find((p) => p.id === id);
  if (!page) return null;
  const group = page.group ? reg.groups.find((g) => g.id === page.group) : undefined;
  return group ? label(group.label) + SEPARATOR + label(page.label) : label(page.label);
}

/** Le chemin d'une carte (celui de sa page, puis son titre), `null` si elle n'existe pas. */
export function cardPath(id: string, label: (french: string) => string = (s) => s, reg: MenuRegistry = menus): string | null {
  const card = reg.cards.find((c) => c.id === id);
  const page = card ? pagePath(card.page, label, reg) : null;
  return card && page ? page + SEPARATOR + label(card.title) : null;
}

/** Le texte dont chaque jeton est remplacé par son chemin ; un jeton qui ne vise rien reste tel quel. */
export function resolveTokens(text: string, label: (french: string) => string = (s) => s, reg: MenuRegistry = menus): string {
  if (!text.includes('{page:') && !text.includes('{carte:')) return text;
  return text.replace(TOKEN, (whole, kind: string, id: string) => (kind === 'page' ? pagePath(id, label, reg) : cardPath(id, label, reg)) ?? whole);
}
