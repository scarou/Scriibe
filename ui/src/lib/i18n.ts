/**
 * Langues de l'interface : une langue est le code d'un pack (`fr`, `en`, `es`…, dossier `langues/<code>/` du dépôt). Le français est la source :
 * le texte français sert de clé, une phrase sans traduction reste en français. La traduction d'un pack (`interface.json`) est chargée par la
 * route `api/langues/<code>/interface` (`setPack`) ; une clé absente d'une langue retombe sur l'anglais, puis sur le français.
 */
import { resolveTokens } from './menus';

export type Lang = string;
export type UiLanguage = 'auto' | Lang;
export type Vars = Record<string, string | number>;
/** Un pack de langue tel que le liste le programme. */
export interface LanguageInfo {
  code: string;
  name: string;
  nameFr: string;
}

/** Les packs d'interface chargés, par code de langue (le français n'en a pas : c'est la clé). */
const packs = new Map<string, Record<string, string>>();
let templatesByLang = new Map<string, { pattern: RegExp; names: string[]; translation: string; fixed: number }[]>();

/** Range la traduction d'un pack chargé. */
export function setPack(code: string, entries: Record<string, string>): void {
  packs.set(code, entries);
  templatesByLang = new Map();
}

export function hasPack(code: string): boolean {
  return code === 'fr' || packs.has(code);
}

/** Oublie les packs chargés (pour les tests). */
export function clearPacks(): void {
  packs.clear();
  templatesByLang = new Map();
}

/** La traduction d'un texte dans cette langue, sinon en anglais ; `undefined` si aucune des deux n'a ce texte. */
function lookup(text: string, lang: Lang): string | undefined {
  return packs.get(lang)?.[text] ?? packs.get('en')?.[text];
}

/** La langue réellement utilisée : le choix s'il a un pack (`available` : les codes des packs), ou (en automatique) la première langue du système qui en a un, sinon l'anglais. */
export function resolveLanguage(choice: UiLanguage | undefined, systemLanguages: readonly string[], available: readonly string[] = ['fr', 'en']): Lang {
  if (choice && choice !== 'auto') return available.includes(choice) ? choice : 'en';
  for (const tag of systemLanguages) {
    const base = tag.toLowerCase().split('-')[0];
    if (available.includes(base)) return base;
  }
  return 'en';
}

/** Remplace les `{nom}` d'un texte par les valeurs données (un `{nom}` sans valeur reste tel quel). */
export function fill(text: string, vars?: Vars): string {
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (whole, name: string) => (name in vars ? String(vars[name]) : whole));
}

/** Marque un texte français à traduire plus tard (constante de module, libellé d'une liste) : il reste tel quel, `t(texte)` le traduit à l'affichage. */
export function tx(text: string): string {
  return text;
}

/** Un texte du programme avec ses `{valeurs}` devient un motif qui retrouve les valeurs dans le message reçu. */
function templateOf(key: string): { pattern: RegExp; names: string[] } {
  const names: string[] = [];
  const source = key
    .split(/\{(\w+)\}/)
    .map((part, i) => {
      if (i % 2) {
        names.push(part);
        return '(.+?)';
      }
      return part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    })
    .join('');
  return { pattern: new RegExp('^' + source + '$', 's'), names };
}

/** Un message du programme qui contient une valeur (« Aucun son capté — vérifie le micro (Realtek) ») : traduit d'après son modèle. */
function fromTemplate(text: string, lang: Lang, depth = 0): string | null {
  let templates = templatesByLang.get(lang);
  if (!templates) {
    // Les modèles de la langue d'abord, puis ceux de l'anglais (repli).
    const entries = [...Object.entries(packs.get(lang) ?? {}), ...(lang === 'en' ? [] : Object.entries(packs.get('en') ?? {}))];
    templates = entries
      .filter(([french]) => /\{\w+\}/.test(french))
      .map(([french, translation]) => ({ ...templateOf(french), translation, fixed: french.replace(/\{\w+\}/g, '').length }))
      // Le modèle le plus précis d'abord (« Collé en {language} — micro faible… » avant « Collé en {language} »).
      .sort((x, y) => y.fixed - x.fixed);
    templatesByLang.set(lang, templates);
  }
  for (const { pattern, names, translation } of templates) {
    const found = pattern.exec(text);
    // Les valeurs connues (un nom de langue, un mode, la raison d'un échec…) se traduisent aussi : texte exact, sinon modèle à valeurs
    // (« Unsloth Desktop : erreur 500 »), un seul niveau de profondeur.
    const value = (raw: string) => lookup(raw, lang) ?? (depth < 1 ? fromTemplate(raw, lang, depth + 1) : null) ?? raw;
    if (found) return fill(translation, Object.fromEntries(names.map((name, i) => [name, value(found[i + 1])])));
  }
  return null;
}

export function translate(text: string, lang: Lang, vars?: Vars): string {
  const shown = lang === 'fr' ? fill(text, vars) : fill(lookup(text, lang) ?? fromTemplate(text, lang) ?? text, vars);
  // Les chemins cités (`{page:…}`, `{carte:…}`) se construisent ici, avec les libellés des menus dans la langue affichée.
  return resolveTokens(shown, (french) => (lang === 'fr' ? french : (lookup(french, lang) ?? french)));
}

/** Les mots entre accolades d'un texte, dans l'ordre alphabétique : une traduction doit en avoir les mêmes. */
export function placeholders(text: string): string[] {
  return [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();
}
