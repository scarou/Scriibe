import { describe, expect, it } from 'vitest';
import { helpSections } from './help';
import { parseBlocks, parseHelp, parseInline, plain, resolve, type Block, type HelpContext, type HelpDoc } from './aide';
import { tabs } from './tabs';

// Les Aides livrées (dossier `langues/` du dépôt, servies par `api/langues/<code>/aide`), lues telles quelles.
const raw = import.meta.glob('../../../langues/*/aide.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const packs: Record<string, string> = Object.fromEntries(Object.entries(raw).map(([file, text]) => [file.split('/').at(-2)!, text]));
const docs: Record<string, HelpDoc> = Object.fromEntries(Object.entries(packs).map(([code, text]) => [code, parseHelp(text)]));

const SYSTEMS = ['mac', 'linux', 'windows'] as const;
const ctx = (flags: string[], values: Record<string, string> = {}): HelpContext => ({ flags: new Set(flags), values });
/** Tous les conditions et variables que `HelpPage.svelte` sait fournir. */
const FLAGS = new Set(['mac', 'linux', 'windows', 'translate', 'command', 'keys', 'settings', 'whisper', 'deepgram', 'cleanup-none', 'cleanup-local', 'cleanup-online', 'all-local', 'gnome']);
const VALUES = new Set(['dictate', 'translate', 'command', 'keys', 'language', 'typingWPM']);

/** Les blocs de chaque rubrique d'une Aide, pour un système donné (réglages tous connus, traduction réglée). */
function blocksFor(code: string, system: string): Record<string, Block[]> {
  const context = ctx([system, 'translate', 'command', 'keys', 'settings', 'whisper', 'cleanup-local', 'all-local'], {
    dictate: 'Ctrl droit', translate: 'Maj', command: 'Alt gauche', keys: 'Ctrl, Alt', language: 'anglais', typingWPM: '40',
  });
  return Object.fromEntries(docs[code].sections.map((s) => [s.id, parseBlocks(resolve(s.source, context))]));
}

const inlineCount = (nodes: ReturnType<typeof parseInline>, type: string): number =>
  nodes.reduce((n, x) => n + (x.t === type ? 1 : 0) + (x.t === 'b' || x.t === 'i' ? inlineCount(x.c, type) : 0), 0);

/** La forme d'une Aide : rubriques et nombre de chaque sorte de bloc (le texte, lui, change d'une langue à l'autre). */
function shape(code: string, system: string) {
  const all = Object.entries(blocksFor(code, system));
  const count = (type: Block['t']) => all.map(([id, blocks]) => `${id}:${blocks.filter((b) => b.t === type).length}`);
  const links = all.map(([id, blocks]) => {
    const found: string[] = [];
    for (const b of blocks) {
      const nodes = b.t === 'links' ? b.links : [];
      for (const n of nodes) if (n.t === 'go') found.push(`${n.tab}#${n.anchor ?? ''}`);
      else if (n.t === 'assistant') found.push('assistant');
    }
    return `${id}:${found.join(',')}`;
  });
  return {
    sections: docs[code].sections.map((s) => s.id),
    h3: count('h3'), p: count('p'), ul: count('ul'), ol: count('ol'), tip: count('tip'), q: count('q'), example: count('example'),
    samples: count('samples'), about: count('about'), links,
    items: all.map(([id, blocks]) => `${id}:${blocks.flatMap((b) => (b.t === 'ul' || b.t === 'ol' ? [b.items.length] : [])).join('+')}`),
    code: all.map(([id, blocks]) => `${id}:${inlineCount(blocks.flatMap((b) => (b.t === 'p' ? b.c : [])), 'code')}`),
  };
}

describe('Aide en Markdown : lecture', () => {
  it('découpe le titre, l’introduction et les rubriques (identifiant entre accolades)', () => {
    const doc = parseHelp('# Aide\n\nIntro **ici**.\n\n## Premiers pas {#start}\n\nTexte.\n\n## Dicter {#dictate}\n\nAutre.\n');
    expect(doc.title).toBe('Aide');
    expect(doc.intro).toBe('Intro **ici**.');
    expect(doc.sections.map((s) => [s.id, s.title, s.source])).toEqual([['start', 'Premiers pas', 'Texte.'], ['dictate', 'Dicter', 'Autre.']]);
  });

  it('lit gras, italique, code et boutons vers un onglet ; tout autre lien n’est que du texte', () => {
    const nodes = parseInline('**gras** et *italique* et `code` [→ Moteurs](tab:engines#moteurs) [→ web](https://exemple.org) [→ inconnu](tab:nulle-part)');
    expect(nodes.map((n) => n.t)).toEqual(['b', 'text', 'i', 'text', 'code', 'text', 'go', 'text']);
    expect(nodes.find((n) => n.t === 'go')).toEqual({ t: 'go', label: 'Moteurs', tab: 'engines', anchor: 'moteurs' });
    expect(plain(nodes)).toContain('[→ web](https://exemple.org)');
    expect(plain(nodes)).toContain('[→ inconnu](tab:nulle-part)');
  });

  it('n’injecte jamais de HTML : une balise du fichier reste du texte', () => {
    const nodes = parseInline('<script>alert(1)</script> <img src=x onerror=alert(1)> **<b>gras</b>**');
    expect(nodes.every((n) => n.t === 'text' || n.t === 'b')).toBe(true);
    expect(plain(nodes)).toBe('<script>alert(1)</script> <img src=x onerror=alert(1)> <b>gras</b>');
  });

  it('range les blocs : sous-titre, listes, conseil, question et sa réponse, exemple, boutons, rubriques spéciales', () => {
    const blocks = parseBlocks(
      ['### Titre', '', 'Un paragraphe', 'sur deux lignes.', '', '- un', '- deux', '', '1. a', '2. b', '', '> Un conseil.', '', '#### Pourquoi ?', '', 'Parce que.', '',
        '::: example', 'Tu dis :: *« a »*', 'Scriibe colle :: **B\\nC**', 'Une note.', ':::', '', '[→ A](tab:dictate#dictee) [→ B](action:assistant)', '', '::: samples', 'Un', 'Deux', 'Trois', ':::', '', '::: about', ':::'].join('\n'),
    );
    expect(blocks.map((b) => b.t)).toEqual(['h3', 'p', 'ul', 'ol', 'tip', 'q', 'example', 'links', 'samples', 'about']);
    expect((blocks[1] as { c: unknown[] }).c).toEqual([{ t: 'text', text: 'Un paragraphe sur deux lignes.' }]);
    expect((blocks[2] as { items: unknown[] }).items).toHaveLength(2);
    const q = blocks[5] as Extract<Block, { t: 'q' }>;
    expect([plain(q.title), q.body.map(plain)]).toEqual(['Pourquoi ?', ['Parce que.']]);
    const example = blocks[6] as Extract<Block, { t: 'example' }>;
    expect(example.lines.map((l) => l.label)).toEqual(['Tu dis', 'Scriibe colle']);
    expect(example.lines[1].c).toEqual([{ t: 'b', c: [{ t: 'text', text: 'B' }, { t: 'br' }, { t: 'text', text: 'C' }] }]);
    expect(plain(example.note!)).toBe('Une note.');
    expect((blocks[7] as Extract<Block, { t: 'links' }>).links.map((l) => l.t)).toEqual(['go', 'assistant']);
    expect((blocks[8] as Extract<Block, { t: 'samples' }>).names).toEqual(['Un', 'Deux', 'Trois']);
  });

  it('applique les conditions (une liste de termes : l’un ou l’autre ; « ! » : le contraire) puis les variables ; une ligne vidée disparaît', () => {
    const text = '- {{if mac}}A{{/if}}{{if linux,windows}}B{{/if}}\n- {{if linux}}seulement Linux{{/if}}\nTouche {{dictate}}{{if !translate}} sans traduction{{/if}}.';
    expect(resolve(text, ctx(['mac'], { dictate: 'Option' }))).toBe('- A\nTouche Option sans traduction.');
    expect(resolve(text, ctx(['linux', 'translate'], { dictate: 'Ctrl' }))).toBe('- B\n- seulement Linux\nTouche Ctrl.');
    expect(resolve('{{if settings}}x {{if whisper}}w{{/if}}{{if deepgram}}d{{/if}}{{/if}}', ctx(['settings', 'deepgram']))).toBe('x d');
    expect(resolve('{{inconnue}}.', ctx([]))).toBe('.');
  });
});

describe('Aide en Markdown : les Aides livrées', () => {
  const codes = Object.keys(docs);

  it('le français et l’anglais sont livrés', () => {
    expect(codes).toEqual(expect.arrayContaining(['fr', 'en']));
  });

  it('chaque Aide a les treize rubriques, dans l’ordre du menu, avec leur identifiant (celui des boutons « ? » des cartes)', () => {
    for (const code of codes) {
      expect(docs[code].sections.map((s) => s.id), code).toEqual(helpSections.map((s) => s.id));
      expect(docs[code].title, code).not.toBe('');
      expect(docs[code].intro, code).not.toBe('');
      expect(new Set(docs[code].sections.map((s) => s.title)).size, code).toBe(13);
    }
  });

  it('les titres de l’Aide française sont ceux de help.ts', () => {
    expect(docs.fr.sections.map((s) => s.title)).toEqual(helpSections.map((s) => s.title));
  });

  it('l’Aide d’une autre langue a la structure de l’Aide française, sur chaque système', () => {
    for (const system of SYSTEMS) {
      const french = shape('fr', system);
      for (const code of codes.filter((c) => c !== 'fr')) expect(shape(code, system), `${code} (${system})`).toEqual(french);
    }
  });

  it('chaque rubrique a du texte, sur chaque système', () => {
    for (const code of codes) for (const system of SYSTEMS) {
      for (const [id, blocks] of Object.entries(blocksFor(code, system))) {
        if (id !== 'about') expect(blocks.length, `${code}/${id} (${system})`).toBeGreaterThan(0);
      }
    }
  });

  it('n’emploie que des conditions et variables connues de la page, et les ferme toutes', () => {
    for (const [code, text] of Object.entries(packs)) {
      const opened = [...text.matchAll(/\{\{if ([^}]*)\}\}/g)];
      expect(opened.length, code).toBe((text.match(/\{\{\/if\}\}/g) ?? []).length);
      for (const m of opened) for (const term of m[1].split(',')) expect(FLAGS.has(term.trim().replace(/^!/, '')), `${code} : condition « ${term} »`).toBe(true);
      for (const m of text.matchAll(/\{\{([A-Za-z][\w-]*)\}\}/g)) expect(VALUES.has(m[1]), `${code} : variable « ${m[1]} »`).toBe(true);
      expect(resolve(text, ctx([...FLAGS])), code).not.toMatch(/\{\{|\}\}/);
    }
  });

  it('chaque bouton mène à un onglet qui existe', () => {
    const known = new Set<string>(tabs.map((t) => t.id));
    for (const [code, text] of Object.entries(packs)) {
      for (const m of text.matchAll(/\]\(tab:([a-z]+)(?:#[^)]*)?\)/g)) expect(known.has(m[1]), `${code} : onglet « ${m[1]} »`).toBe(true);
      for (const m of text.matchAll(/\]\(action:([a-z]+)\)/g)) expect(m[1], code).toBe('assistant');
      // Seuls les boutons sont des liens : aucune adresse web dans l'Aide.
      expect(text, code).not.toMatch(/\]\((?!tab:|action:)/);
    }
  });

  it('chaque exemple a une ligne « dit » et une ligne « collé », chaque rubrique d’indicateur ses trois états', () => {
    for (const code of codes) for (const blocks of Object.values(blocksFor(code, 'linux'))) for (const b of blocks) {
      if (b.t === 'example') expect(b.lines, code).toHaveLength(2);
      if (b.t === 'samples') expect(b.names, code).toHaveLength(3);
    }
  });

  it('la phrase « jamais écrasé » (boîte de fichier absente sous Linux) reste dans la condition Linux', () => {
    for (const [code, text] of Object.entries(packs)) {
      const found = [...text.matchAll(/never overwritten|jamais écrasé|nunca se sobrescribe/g)];
      expect(found.length, code).toBeGreaterThan(0);
      for (const m of found) {
        const before = text.slice(0, m.index);
        const open = before.lastIndexOf('{{if ');
        expect(open, code).toBeGreaterThan(before.lastIndexOf('{{/if}}'));
        expect(before.slice(open, before.indexOf('}}', open)), code).toContain('linux');
      }
    }
  });

  it('la phrase de traduction retombe proprement quand la touche de traduction est vide', () => {
    for (const code of codes) {
      const sec = docs[code].sections.find((s) => s.id === 'dictate')!;
      const withKey = resolve(sec.source, ctx(['linux', 'translate'], { translate: 'KEY', language: 'LANG', dictate: 'D' }));
      const without = resolve(sec.source, ctx(['linux'], { language: 'LANG', dictate: 'D' }));
      expect(withKey, code).toContain('KEY');
      expect(without, code).not.toContain('KEY');
      expect(without, code).not.toMatch(/\{\{|\}\}|\s{3,}/);
    }
  });

  it('sous GNOME (Wayland), l’Aide renvoie aux raccourcis réglés dans GNOME et ne nomme aucune touche à tenir ; hors GNOME, rien ne change', () => {
    const values = { dictate: 'Ctrl + ←', translate: 'Ctrl + →', command: 'Ctrl + ↓', keys: 'KEYLIST', language: 'LANG', typingWPM: '40' };
    const flags = ['translate', 'command', 'keys', 'settings'];
    for (const code of codes) {
      const all = (system: string[]) => docs[code].sections.map((s) => resolve(s.source, ctx([...system, ...flags], values))).join('\n');
      const gnome = all(['linux', 'gnome']);
      const plainLinux = all(['linux']);
      expect(gnome, code).toMatch(/GNOME \(Wayland\)/);
      expect(gnome, code).toContain('Ctrl + →');
      // Les touches par défaut et la liste de « Changer… » n'existent pas sous GNOME.
      expect(gnome, code).not.toContain('KEYLIST');
      expect(gnome, code).not.toMatch(/Ctrl gauche \+ F9|left Ctrl \+ F9|Ctrl izquierdo \+ F9|Ctrl droit|right Ctrl|Ctrl derecho/);
      expect(gnome, code).not.toMatch(/Hands-free”|«\s?Mains libres\s?»|«Manos libres»/);
      // Hors GNOME (X11, Windows, Mac) : les touches et la liste, pas de phrase propre à GNOME Wayland.
      expect(plainLinux, code).toContain('KEYLIST');
      expect(plainLinux, code).toMatch(/Ctrl gauche \+ F9|left Ctrl \+ F9|Ctrl izquierdo \+ F9/);
      expect(plainLinux, code).not.toMatch(/GNOME \(Wayland\)|GNOME Wayland/);
      for (const system of ['mac', 'windows']) expect(all([system]), code).not.toMatch(/GNOME \(Wayland\)|GNOME Wayland/);
    }
  });

  it('la recherche traduite dit où partent les mots, la langue de Wikipédia, la pastille « A→ » et l’absence de moteur (C13, tâche 6)', () => {
    const wanted: Record<string, RegExp[]> = {
      fr: [/envoyés au moteur de mise au propre que tu as choisi, même s’il est en ligne/, /Wikipédia s’ouvre dans la langue de la traduction \(anglais ou espagnol ; anglais aussi pour l’allemand, l’italien et le portugais\)/, /la pastille garde « A→ »/, /Sans moteur de mise au propre, .* rien ne s’ouvre/],
      en: [/sent to the cleanup engine you chose, even if it is online/, /Wikipedia opens in the translation language \(English or Spanish; English also for German, Italian and Portuguese\)/, /the indicator keeps “A→”/, /With no cleanup engine, .* nothing opens/],
      es: [/Se envían al motor de limpieza que has elegido, aunque sea en línea/, /Wikipedia se abre en el idioma de la traducción \(inglés o español; inglés también para alemán, italiano y portugués\)/, /el indicador mantiene «A→»/, /Sin motor de limpieza, .* no se abre nada/],
    };
    for (const code of codes) {
      const text = blocksFor(code, 'mac').commands.map((b) => (b.t === 'p' || b.t === 'ul' ? JSON.stringify(b) : '')).join('\n');
      for (const re of wanted[code] ?? []) expect(text, `${code} ${re}`).toMatch(re);
    }
  });

  it('l’Aide française est au tutoiement', () => {
    const vous = /\b(vous|votre|vos|vôtres?)\b/i;
    const lines = packs.fr.split('\n').filter((l) => vous.test(l.replace(/rendez-vous/gi, '')));
    expect(lines.map((l) => l.trim().slice(0, 80))).toEqual([]);
  });

  it('l’Aide espagnole, si elle existe, est au tutoiement', () => {
    if (!packs.es) return;
    // « su/sus » sont aussi la troisième personne (« su diccionario », en parlant de l’utilisateur) : seuls « usted(es) » trahissent le vouvoiement.
    const usted = /\b(usted|ustedes)\b/i;
    expect(packs.es.split('\n').filter((l) => usted.test(l)).map((l) => l.trim().slice(0, 80))).toEqual([]);
  });
});
