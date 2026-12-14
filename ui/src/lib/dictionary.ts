/** La clé qui dit que deux « entendu » sont le même : sans tenir compte des majuscules, des espaces multiples ni de l'apostrophe
 *  droite ou courbe. Même règle que `heard_key` (`crates/core/src/dictionary.rs`), qui dédoublonne à l'enregistrement. */
export function heardKey(heard: string): string {
  return heard.split(/\s+/).filter(Boolean).join(' ').replace(/\u2019/g, "'").toLowerCase();
}

/** Ce que répond `api/dictionary` à un enregistrement : le dictionnaire enregistré, ou `{ok: false, error}` quand le serveur refuse. */
export type SaveResult = { words: string[]; corrections: { heard: string; written: string }[]; conflicts?: Conflict[] } | { ok: false; error?: string };

/** Le dictionnaire enregistré, ou `null` si le serveur a refusé (la réponse d'erreur n'est pas un dictionnaire : la poser dans la page
 *  la casserait). */
export function storedDictionary(out: SaveResult): { words: string[]; corrections: { heard: string; written: string }[]; conflicts?: Conflict[] } | null {
  return 'words' in out && Array.isArray(out.words) && Array.isArray(out.corrections) ? out : null;
}

/** Le message d'un enregistrement refusé. */
export function saveError(out: SaveResult): string | undefined {
  return 'error' in out ? out.error : undefined;
}

/** Ajoute une correction ; si cet « entendu » existe déjà, sa valeur « écrit » est remplacée (à la même place) au lieu d'ajouter
 *  une seconde ligne qui ne servirait jamais. */
export function withCorrection<T extends { heard: string; written: string }>(list: T[], added: T): T[] {
  const key = heardKey(added.heard);
  const at = list.findIndex((c) => heardKey(c.heard) === key);
  return at >= 0 ? list.map((c, i) => (i === at ? added : c)) : [...list, added];
}

/** La même clé que `word_key` (`crates/core/src/dictionary.rs`) : espaces multiples et majuscules ignorés. Deux mots de même clé ne sont qu'un. */
export function wordKey(word: string): string {
  return word.split(/\s+/).filter(Boolean).join(' ').toLowerCase();
}

/** Limites d'un mot du dictionnaire (mêmes valeurs que `import_dictionary.rs` : les mots vont dans le prompt du modèle à chaque dictée). */
export const MAX_WORD = 100;
export const MAX_TOTAL_WORDS = 1000;

/** Ce que donne une liste collée : les mots à ajouter, et ce qui a été laissé de côté (jamais d'erreur : la personne voit le compte). */
export type WordListResult = { added: string[]; duplicates: number; tooLong: number; overLimit: number };

/** Lit une liste de noms ou de termes collée d'un coup. Séparateurs : une ligne par mot, ou des points-virgules ; une liste sur une seule
 *  ligne peut aussi être séparée par des virgules (« Dupont, Martin, Durand »), mais dès qu'il y a plusieurs lignes ou un point-virgule les
 *  virgules restent dans le mot (« Paris, Texas »). Les puces et numéros de tête (« - », « • », « 1. »…) sont retirés. Les doublons
 *  (entre eux ou avec `existing`, majuscules et espaces ignorés) sont ignorés, le premier est gardé. */
export function parseWordList(text: string, existing: string[]): WordListResult {
  const multi = /[\n\r;]/.test(text);
  const pieces = text.split(multi ? /[\n\r;\t]+/ : /[,\t]+/);
  const seen = new Set(existing.map(wordKey));
  const out: WordListResult = { added: [], duplicates: 0, tooLong: 0, overLimit: 0 };
  for (const piece of pieces) {
    const word = piece
      .replace(/^\s*(?:[-–—•*·▪●◦]|\d{1,3}[.)])\s+/, '')
      .split(/\s+/)
      .filter(Boolean)
      .join(' ');
    // Une « liste » sans lettre ni chiffre (une virgule ou un tiret perdus) n'est pas un mot.
    if (!word || !/[\p{L}\p{N}]/u.test(word)) continue;
    if ([...word].length > MAX_WORD) out.tooLong++;
    else if (seen.has(wordKey(word))) out.duplicates++;
    else if (existing.length + out.added.length >= MAX_TOTAL_WORDS) out.overLimit++;
    else {
      seen.add(wordKey(word));
      out.added.push(word);
    }
  }
  return out;
}

/** Une entrée qui contredit un comportement programmé (`dictionary::conflicts`, `crates/core/src/dictionary.rs`) : le signal est calculé par le
 *  serveur à partir des règles de la dictée, la page ne fait que l'afficher. Il ne modifie jamais l'entrée. */
export interface Conflict {
  index: number;
  kind: 'yields' | 'context' | 'duplicate';
  subject: string;
  example: [string, string] | null;
}

type Translate = (text: string, vars?: Record<string, string | number>) => string;

/** Un avertissement (⚠) ou une simple information (ⓘ, le doublon : l'entrée est sautée, rien n'est perdu). */
export function conflictSeverity(c: Conflict): 'warning' | 'info' {
  return c.kind === 'duplicate' ? 'info' : 'warning';
}

/** Les signaux de l'entrée `index`, dans l'ordre reçu. */
export function conflictsOf(conflicts: Conflict[], index: number): Conflict[] {
  return conflicts.filter((c) => c.index === index);
}

/** La phrase d'explication d'un signal ; l'exemple entre parenthèses est omis quand le serveur n'en a pas de sûr. */
export function conflictText(c: Conflict, t: Translate): string {
  if (c.kind === 'duplicate') return t('Scriibe le fait déjà, avec ses précautions : cette entrée n’est pas appliquée.');
  const [before, after] = c.example ?? ['', ''];
  if (c.kind === 'yields') {
    return c.example
      ? t('Contient « {sign} », un signe dicté que Scriibe connaît : tant que cette entrée existe, Scriibe n’applique plus ce signe ni ses précautions (« {before} » peut devenir « {after} »).', { sign: c.subject, before, after })
      : t('Contient « {sign} », un signe dicté que Scriibe connaît : tant que cette entrée existe, Scriibe n’applique plus ce signe ni ses précautions.', { sign: c.subject });
  }
  return c.example
    ? t('« {word} » est aussi un mot courant ; Scriibe ne le lit comme puce qu’en début de ligne. Cette entrée le remplace partout (« {before} » → « {after} »).', { word: c.subject, before, after })
    : t('« {word} » est aussi un mot courant ; Scriibe ne le lit comme puce qu’en début de ligne. Cette entrée le remplace partout.', { word: c.subject });
}

/** La synthèse en tête de la liste : seuls les avertissements comptent (une entrée sautée ne contredit rien) ; vide s'il n'y en a pas. */
export function conflictSummary(conflicts: Conflict[], t: Translate): string {
  const n = new Set(conflicts.filter((c) => conflictSeverity(c) === 'warning').map((c) => c.index)).size;
  if (n === 0) return '';
  return n === 1 ? t('Une entrée contredit une règle de Scriibe.') : t('{n} entrées contredisent une règle de Scriibe.', { n });
}
