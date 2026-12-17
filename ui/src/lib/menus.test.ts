import { beforeAll, describe, expect, it } from 'vitest';
import { clearPacks, setPack, translate } from './i18n';
import { cardPath, firstTarget, menus, navTarget, pagePath, resolveTokens, TOKEN } from './menus';
import { helpTab, tabGroups } from './tabs';

// Les textes dont on lit les jetons : la page (sans ses tests), les sources Rust (sans leurs tests), les packs de langue et leur Aide.
const uiFiles = import.meta.glob(['../**/*.svelte', '../**/*.ts', '!../**/*.test.ts'], { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const rustFiles = import.meta.glob(['../../../crates/**/*.rs', '!../../../crates/**/tests/**'], { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const packs = import.meta.glob('../../../langues/*/interface.json', { import: 'default', eager: true }) as Record<string, Record<string, string>>;
const helps = import.meta.glob('../../../langues/*/aide.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

const pack = (code: string): Record<string, string> => Object.entries(packs).find(([file]) => file.includes(`/${code}/`))![1];

/** Les textes à vérifier avec leur provenance : tout le texte des sources, les clés et les traductions des packs, l'Aide. */
function allTexts(): [string, string][] {
  const out: [string, string][] = [];
  // Hors `menus.ts` et `i18n.ts`, qui décrivent la syntaxe des jetons dans leurs commentaires.
  for (const [file, text] of Object.entries(uiFiles)) if (!/\/(menus|i18n)\.ts$/.test(file)) out.push([file, text]);
  // Les sources Rust : sans le registre lui-même, dont les tests écrivent des jetons faux exprès.
  for (const [file, text] of Object.entries(rustFiles)) if (!file.endsWith('/core/src/menus.rs')) out.push([file, text]);
  for (const [file, entries] of Object.entries(packs)) for (const [key, value] of Object.entries(entries)) out.push([file + ' « ' + key + ' »', key + '\n' + value]);
  for (const [file, text] of Object.entries(helps)) out.push([file, text]);
  return out;
}

/** Les `<Card …>` de la page à identifiant et titre écrits en toutes lettres (les autres, dynamiques, ne se citent pas). */
function sourceCards(): { id: string; title: string; file: string }[] {
  const found: { id: string; title: string; file: string }[] = [];
  for (const [file, text] of Object.entries(uiFiles)) {
    for (const m of text.matchAll(/<Card\b[^]*?>(?=\s*\n|\s*<|\s*\{)/g)) {
      const id = /\bid="([^"]+)"/.exec(m[0])?.[1];
      const title = /\btitle=\{t\('((?:[^'\\]|\\.)*)'\)\}/.exec(m[0])?.[1];
      if (id && title) found.push({ id, title: title.replace(/\\'/g, "'"), file });
    }
  }
  return found;
}

/** La page que montre chaque fichier de cartes ; `Settings.svelte` en montre plusieurs, selon sa section (non vérifié). */
const PAGE_OF_FILE: Record<string, string | undefined> = {
  'Dashboard.svelte': 'dashboard', 'Assistant.svelte': 'dashboard', 'History.svelte': 'history', 'Modes.svelte': 'style', 'ModeTrial.svelte': 'style',
  'Dictionary.svelte': 'dictionary', 'Install.svelte': 'engines', 'EngineVersions.svelte': 'engines', 'ModelsFolder.svelte': 'engines',
  'InstalledModels.svelte': 'engines', 'HubSearch.svelte': 'engines', 'Users.svelte': 'profile', 'UserImport.svelte': 'profile',
  'UserExport.svelte': 'profile', 'LanguePacks.svelte': 'appearance', 'System.svelte': 'data', 'BackupTransfer.svelte': 'data', 'Update.svelte': 'data',
  'Bench.svelte': 'measures', 'Journal.svelte': 'measures', 'Measures.svelte': 'measures', 'TimingsCard.svelte': 'measures',
  'TrialBench.svelte': 'measures', 'BenchArchive.svelte': 'measures', 'BenchCompare.svelte': 'measures',
};

beforeAll(() => {
  clearPacks();
  setPack('en', pack('en'));
  setPack('es', pack('es'));
});

describe('registre des menus et des cartes', () => {
  it('suit les groupes et les pages du menu de gauche, dans l’ordre', () => {
    expect(menus.groups).toEqual(tabGroups.map((g) => ({ id: g.id, label: g.label })));
    const expected = [...tabGroups.flatMap((g) => g.tabs.map((x) => ({ id: x.id, label: x.label, group: g.id }))), { id: helpTab.id, label: helpTab.label }];
    // Le classement « avancé » des pages est vérifié par `view.test.ts` : ici seulement les groupes, les identifiants et les libellés.
    expect(menus.pages.map(({ id, label, group }) => (group ? { id, label, group } : { id, label }))).toEqual(expected);
  });

  it('donne à chaque carte un identifiant unique et une page qui existe', () => {
    const ids = menus.cards.map((c) => c.id);
    expect(new Set(ids).size, 'identifiant en double').toBe(ids.length);
    for (const c of menus.cards) expect(menus.pages.some((p) => p.id === c.page), `page de la carte ${c.id}`).toBe(true);
  });

  it('a toutes les cartes de la page, avec leur titre, et rien de plus', () => {
    const inSource = new Map<string, string>();
    for (const c of sourceCards()) {
      // Une carte montrée à deux endroits (selon le système) garde le même titre.
      expect(inSource.get(c.id) ?? c.title, `titre de la carte ${c.id}`).toBe(c.title);
      inSource.set(c.id, c.title);
      const registered = menus.cards.find((r) => r.id === c.id);
      // Les cartes sans titre ou sans identifiant écrits en toutes lettres (essai, export, jours de l'historique…) n'ont pas à y être ; les autres, si.
      expect(registered, `la carte « ${c.title} » (${c.id}, ${c.file}) manque à crates/core/data/menus.json`).toBeDefined();
      expect(registered!.title, `titre de la carte ${c.id}`).toBe(c.title);
      const expectedPage = PAGE_OF_FILE[c.file.split('/').pop()!] ?? (c.file.includes('/commands/') ? 'commands' : undefined);
      if (expectedPage) expect(registered!.page, `page de la carte ${c.id}`).toBe(expectedPage);
    }
    for (const r of menus.cards) expect(inSource.has(r.id), `la carte ${r.id} du registre n'existe plus dans la page`).toBe(true);
  });
});

describe('messages qui citent une page ou une carte', () => {
  it('chaque jeton vise une page ou une carte qui existe', () => {
    const bad: string[] = [];
    for (const [where, text] of allTexts()) {
      for (const m of text.matchAll(TOKEN)) {
        const exists = m[1] === 'page' ? pagePath(m[2]) : cardPath(m[2]);
        if (!exists) bad.push(`${where} : ${m[0]}`);
      }
      // Un jeton mal formé (genre inconnu : `{pagee:…}`) ne se verrait pas autrement.
      for (const m of text.matchAll(/\{(?:page|carte)(?:[^\w.}][^}\n]{0,60})?\}/g)) if (!/^\{(page|carte):[^{}\s]+\}$/.test(m[0])) bad.push(`${where} : ${m[0]} (mal formé)`);
    }
    expect(bad).toEqual([]);
  });

  it('aucun chemin n’est écrit à la main : ni « Groupe → », ni « page/onglet/carte <libellé> »', () => {
    const labels = [...menus.pages.map((p) => p.label), ...menus.cards.map((c) => c.title)].map((l) => l.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    const groups = menus.groups.map((g) => g.label).join('|');
    const byHand = new RegExp(`(?:(?:${groups}) → )|(?:\\b(?:onglet|page|carte)s? (?:« ?)?(?:${labels.join('|')})(?![\\p{L}]))`, 'u');
    const bad: string[] = [];
    for (const [where, text] of allTexts()) {
      // L'Aide a ses propres liens vers les pages (`[→ libellé](tab:…)`, vérifiés par `aide.test.ts`) : hors de ce test.
      if (where.endsWith('aide.md')) continue;
      for (const line of text.split('\n')) {
        // Les commentaires du code ne sont pas des messages.
        if (/^\s*(\/\*|\*|\/\/|<!--)/.test(line)) continue;
        // Les noms des deux cartes d'une page (poignée qui règle leur largeur) : des titres, pas des chemins ; ils doivent exister
        // (le nom court « Corrections » vaut pour « Corrections « entendu → écrit » »).
        const pair = /Largeur des cartes « (.+?) » et « (.+?) »/.exec(line);
        if (pair) {
          for (const title of [pair[1], pair[2]]) if (!menus.cards.some((c) => c.title.startsWith(title))) bad.push(`${where} : carte « ${title} » inconnue`);
          continue;
        }
        if (byHand.test(line)) bad.push(`${where} : ${line.trim().slice(0, 120)}`);
      }
    }
    expect(bad).toEqual([]);
  });

  it('une traduction garde les jetons de la phrase française', () => {
    const tokensOf = (s: string): string[] => [...s.matchAll(TOKEN)].map((m) => m[0]).sort();
    for (const code of ['en', 'es']) {
      for (const [key, value] of Object.entries(pack(code))) expect(tokensOf(value), `${code} : ${key}`).toEqual(tokensOf(key));
    }
  });

  it('construit le chemin avec les libellés de la langue affichée', () => {
    const text = 'installe-le dans {page:engines} ou {carte:install-versions-des-moteurs}';
    expect(translate(text, 'fr')).toBe('installe-le dans Configurer → Moteurs et modèles ou Configurer → Moteurs et modèles → Versions des moteurs');
    expect(resolveTokens('{page:help}')).toBe('Aide');
    expect(translate('{page:engines}', 'en')).toBe(`${pack('en')['Configurer']} → ${pack('en')['Moteurs et modèles']}`);
    expect(translate('{carte:sauvegarde}', 'es')).toBe(
      ['Configurer', 'Données et système', 'Sauvegarder et transférer'].map((l) => pack('es')[l]).join(' → '),
    );
    // Un jeton qui ne vise rien reste tel quel (le test des sources l'interdit).
    expect(translate('{carte:nulle-part}', 'fr')).toBe('{carte:nulle-part}');
  });

  it('traduit un message du programme qui porte un jeton, puis construit son chemin', () => {
    expect(translate('Moteur de transcription non installé → {page:engines}', 'en')).toBe(
      `Transcription engine not installed → ${pack('en')['Configurer']} → ${pack('en')['Moteurs et modèles']}`,
    );
  });

  // C1, tâche 2 : un clic sur la pastille d'un message qui cite une carte ouvre cette carte.
  it('trouve la page ou la carte qu’un message cite, et où l’ouvrir', () => {
    expect(firstTarget('Réglage : {carte:commandes-reformulation}')).toEqual({ kind: 'carte', id: 'commandes-reformulation' });
    expect(firstTarget('Va dans {page:style} puis {carte:sauvegarde}')).toEqual({ kind: 'page', id: 'style' });
    expect(firstTarget('Rien entendu')).toBeNull();
    expect(firstTarget('{carte:nulle-part}')).toBeNull();
    expect(firstTarget('{carte:nulle-part} puis {page:engines}')).toEqual({ kind: 'page', id: 'engines' });
    expect(navTarget('carte', 'commandes-reformulation')).toEqual({ tab: 'commands', anchor: 'commandes-reformulation' });
    expect(navTarget('page', 'engines')).toEqual({ tab: 'engines' });
    expect(navTarget('carte', 'nulle-part')).toBeNull();
    expect(navTarget('page', 'nulle-part')).toBeNull();
    expect(navTarget('script', 'commands')).toBeNull();
  });

  it('chaque carte du registre s’ouvre sur sa page, à son identifiant', () => {
    for (const c of menus.cards) expect(navTarget('carte', c.id), c.id).toEqual({ tab: c.page, anchor: c.id });
  });
});
