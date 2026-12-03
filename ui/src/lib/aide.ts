/**
 * L'Aide en Markdown (`langues/<code>/aide.md`) : un sous-ensemble maison, lu sans bibliothèque et **jamais injecté comme HTML** — le texte devient un arbre
 * de nœuds que la page affiche avec ses propres balises. Tout ce que le sous-ensemble ne connaît pas reste du texte.
 *
 * - `# Titre` puis un paragraphe d'introduction ; une rubrique par `## Titre {#identifiant}` (l'identifiant est celui des boutons « ? » des cartes).
 * - `### Sous-titre`, paragraphes, `- liste`, `1. liste numérotée`, `**gras**`, `*italique*`, `` `code` ``.
 * - `> conseil` ; `#### Question` suivi de sa réponse ; `::: example` (lignes `Libellé :: texte`, puis une note) ; `::: samples` (les noms des trois
 *   états de l'indicateur) ; `::: about` (la rubrique « À propos »).
 * - `[→ libellé](tab:onglet#ancre)` : un bouton qui ouvre cet onglet ; `[→ libellé](action:assistant)` : le bouton de l'assistant. Tout autre lien
 *   (adresse web comprise) n'est qu'un texte : aucun lien ne s'ouvre depuis la page.
 * - Texte propre au système ou aux réglages : `{{if mac}}…{{/if}}` (conditions séparées par des virgules : l'une ou l'autre ; `!` : le contraire) et
 *   `{{variable}}`. Les conditions et variables connues sont celles de `helpContext` (`HelpPage.svelte`).
 */
import { tabs, type TabId } from './tabs';

export type Inline =
  | { t: 'text'; text: string }
  | { t: 'b' | 'i'; c: Inline[] }
  | { t: 'code'; text: string }
  | { t: 'br' }
  | { t: 'go'; label: string; tab: TabId; anchor?: string }
  | { t: 'assistant'; label: string };

export type Block =
  | { t: 'p' | 'h3' | 'tip'; c: Inline[] }
  | { t: 'ul' | 'ol'; items: Inline[][] }
  | { t: 'q'; title: Inline[]; body: Inline[][] }
  | { t: 'example'; lines: { label: string; c: Inline[] }[]; note: Inline[] | null }
  | { t: 'links'; links: Inline[] }
  | { t: 'samples'; names: string[] }
  | { t: 'about' };

export interface HelpSection {
  id: string;
  title: string;
  /** Le texte de la rubrique, après son titre, avant la résolution des conditions. */
  source: string;
}

export interface HelpDoc {
  title: string;
  /** Le texte sous le titre, avant la première rubrique. */
  intro: string;
  sections: HelpSection[];
}

/** Ce que la page sait du système et des réglages : les conditions qui sont vraies et les valeurs des `{{variables}}`. */
export interface HelpContext {
  flags: ReadonlySet<string>;
  values: Readonly<Record<string, string>>;
}

const SECTION = /^##\s+(.*?)\s*\{#([A-Za-z][\w-]*)\}\s*$/;

/** Découpe le fichier en titre, introduction et rubriques. */
export function parseHelp(markdown: string): HelpDoc {
  const doc: HelpDoc = { title: '', intro: '', sections: [] };
  let current: { id: string; title: string; lines: string[] } | null = null;
  const intro: string[] = [];
  const close = () => {
    if (current) doc.sections.push({ id: current.id, title: current.title, source: current.lines.join('\n').trim() });
    current = null;
  };
  for (const line of markdown.replace(/\r\n?/g, '\n').split('\n')) {
    const heading = SECTION.exec(line);
    if (heading) {
      close();
      current = { id: heading[2], title: heading[1], lines: [] };
    } else if (current) current.lines.push(line);
    else if (/^#\s+/.test(line)) doc.title = line.replace(/^#\s+/, '').trim();
    else intro.push(line);
  }
  close();
  doc.intro = intro.join('\n').trim();
  return doc;
}

/** Une condition est vraie si l'un de ses termes l'est ; `!terme` : le terme est faux. */
function holds(condition: string, flags: ReadonlySet<string>): boolean {
  return condition.split(',').some((raw) => {
    const term = raw.trim();
    return term.startsWith('!') ? !flags.has(term.slice(1)) : flags.has(term);
  });
}

const IF = /\{\{if ([^}]*)\}\}((?:(?!\{\{if )[\s\S])*?)\{\{\/if\}\}/;

/** Applique les conditions (les plus intérieures d'abord) puis remplace les variables ; une ligne de liste ou de paragraphe devenue vide disparaît. */
export function resolve(source: string, ctx: HelpContext): string {
  let text = source;
  for (let guard = 0; guard < 1000 && IF.test(text); guard++) {
    text = text.replace(IF, (_all, condition: string, inside: string) => (holds(condition, ctx.flags) ? inside : ''));
  }
  text = text.replace(/\{\{([A-Za-z][\w-]*)\}\}/g, (_all, name: string) => ctx.values[name] ?? '');
  return text
    .split('\n')
    .map((line) => line.replace(/[ \t]+$/, ''))
    .filter((line) => !/^(?:[-*]|\d+\.)\s*$/.test(line))
    .join('\n');
}

const KNOWN_TABS = new Set<string>(tabs.map((t) => t.id));
const LINK = /^\[([^\]]*)\]\(([^)\s]*)\)/;

/** Un lien du texte : un bouton vers un onglet ou vers l'assistant ; sinon `null` (le texte reste du texte). */
function parseLink(label: string, target: string): Inline | null {
  const text = label.replace(/^→\s*/, '');
  if (target === 'action:assistant') return { t: 'assistant', label: text };
  const m = /^tab:([a-z]+)(?:#([A-Za-z0-9_-]+))?$/.exec(target);
  if (m && KNOWN_TABS.has(m[1])) return { t: 'go', label: text, tab: m[1] as TabId, anchor: m[2] };
  return null;
}

/** Le texte en nœuds : `**gras**`, `*italique*`, `` `code` ``, liens vers un onglet ; `\n` (dans un exemple) : un retour à la ligne. */
export function parseInline(text: string, lineBreaks = false): Inline[] {
  const out: Inline[] = [];
  let plain = '';
  const flush = () => {
    if (plain) out.push({ t: 'text', text: plain });
    plain = '';
  };
  let i = 0;
  while (i < text.length) {
    const rest = text.slice(i);
    if (rest.startsWith('**')) {
      const end = text.indexOf('**', i + 2);
      if (end > i + 2) {
        flush();
        out.push({ t: 'b', c: parseInline(text.slice(i + 2, end), lineBreaks) });
        i = end + 2;
        continue;
      }
    } else if (rest[0] === '*') {
      const end = text.indexOf('*', i + 1);
      if (end > i + 1) {
        flush();
        out.push({ t: 'i', c: parseInline(text.slice(i + 1, end), lineBreaks) });
        i = end + 1;
        continue;
      }
    } else if (rest[0] === '`') {
      const end = text.indexOf('`', i + 1);
      if (end > i + 1) {
        flush();
        out.push({ t: 'code', text: text.slice(i + 1, end) });
        i = end + 1;
        continue;
      }
    } else if (rest[0] === '[') {
      const m = LINK.exec(rest);
      const link = m ? parseLink(m[1], m[2]) : null;
      if (m && link) {
        flush();
        out.push(link);
        i += m[0].length;
        continue;
      }
    } else if (lineBreaks && rest.startsWith('\\n')) {
      flush();
      out.push({ t: 'br' });
      i += 2;
      continue;
    }
    plain += text[i++];
  }
  flush();
  return out;
}

const isLinksLine = (line: string) => /^(?:\[[^\]]*\]\((?:tab|action):[^)\s]*\)\s*)+$/.test(line);

/** Le texte d'une rubrique (conditions déjà résolues) en blocs. */
export function parseBlocks(text: string): Block[] {
  const lines = text.split('\n');
  const blocks: Block[] = [];
  let i = 0;
  const special = (line: string) => /^(#{3,4}\s|[-]\s|\d+\.\s|>\s?|:::)/.test(line);
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) {
      i++;
      continue;
    }
    let m: RegExpExecArray | null;
    if ((m = /^###\s+(.*)$/.exec(line))) {
      blocks.push({ t: 'h3', c: parseInline(m[1]) });
      i++;
    } else if ((m = /^####\s+(.*)$/.exec(line))) {
      const body: Inline[][] = [];
      i++;
      for (;;) {
        while (i < lines.length && !lines[i].trim()) i++;
        if (i >= lines.length || special(lines[i]) || isLinksLine(lines[i])) break;
        body.push(parseInline(lines[i]));
        i++;
      }
      blocks.push({ t: 'q', title: parseInline(m[1]), body });
    } else if (/^[-]\s/.test(line) || /^\d+\.\s/.test(line)) {
      const ordered = /^\d+\.\s/.test(line);
      const marker = ordered ? /^\d+\.\s+/ : /^-\s+/;
      const items: Inline[][] = [];
      while (i < lines.length && marker.test(lines[i])) items.push(parseInline(lines[i++].replace(marker, '')));
      blocks.push({ t: ordered ? 'ol' : 'ul', items });
    } else if (/^>\s?/.test(line)) {
      const parts: string[] = [];
      while (i < lines.length && /^>\s?/.test(lines[i])) parts.push(lines[i++].replace(/^>\s?/, ''));
      blocks.push({ t: 'tip', c: parseInline(parts.join(' ')) });
    } else if ((m = /^:::\s*([a-z]+)\s*$/.exec(line))) {
      const inner: string[] = [];
      i++;
      while (i < lines.length && lines[i].trim() !== ':::') inner.push(lines[i++]);
      i++;
      const kind = m[1];
      const rows = inner.map((l) => l.trim()).filter(Boolean);
      if (kind === 'example') {
        const shown = rows.filter((r) => r.includes(' :: '));
        const note = rows.filter((r) => !r.includes(' :: ')).join(' ');
        blocks.push({
          t: 'example',
          lines: shown.map((r) => {
            const at = r.indexOf(' :: ');
            return { label: r.slice(0, at), c: parseInline(r.slice(at + 4), true) };
          }),
          note: note ? parseInline(note) : null,
        });
      } else if (kind === 'samples') blocks.push({ t: 'samples', names: rows });
      else if (kind === 'about') blocks.push({ t: 'about' });
      // une directive inconnue est ignorée
    } else if (isLinksLine(line.trim())) {
      const links: Inline[] = [];
      for (const part of line.trim().matchAll(/\[[^\]]*\]\([^)\s]*\)/g)) links.push(...parseInline(part[0]));
      blocks.push({ t: 'links', links });
      i++;
    } else {
      const parts: string[] = [];
      while (i < lines.length && lines[i].trim() && !special(lines[i]) && !isLinksLine(lines[i].trim())) parts.push(lines[i++].trim());
      blocks.push({ t: 'p', c: parseInline(parts.join(' ')) });
    }
  }
  return blocks;
}

/** Le texte des nœuds, sans mise en forme (pour les tests et les titres). */
export function plain(nodes: Inline[]): string {
  return nodes
    .map((n) => (n.t === 'text' || n.t === 'code' ? n.text : n.t === 'b' || n.t === 'i' ? plain(n.c) : n.t === 'br' ? ' ' : n.t === 'go' || n.t === 'assistant' ? n.label : ''))
    .join('');
}
