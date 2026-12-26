import { beforeAll, describe, expect, it } from 'vitest';
import { clearPacks, fill, placeholders, resolveLanguage, setPack, translate } from './i18n';

// Les packs de langue livrés (dossier `langues/` du dépôt, que le programme sert par `api/langues/<code>/interface`), lus tels quels.
const packFiles = import.meta.glob('../../../langues/*/interface.json', { import: 'default', eager: true }) as Record<string, Record<string, string>>;
const en = Object.entries(packFiles).find(([file]) => file.includes('/en/'))![1];

// Les sources Rust du dépôt (et les données JSON de `crates/*/data`), en un seul texte, pour y chercher les textes envoyés à la page.
const rustFiles = import.meta.glob(['../../../crates/**/*.rs', '../../../crates/**/data/*.json'], { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
// Un texte coupé par `\` en fin de ligne se recolle.
const rustText = Object.values(rustFiles).join('\n').replace(/\\\n\s*/g, '');
const rustSources = (): string => rustText;

beforeAll(() => {
  clearPacks();
  setPack('en', en);
});

// Le texte de tous les fichiers de la page (sauf les tests et les traductions), lu tel quel.
const files = import.meta.glob(['../**/*.svelte', '../**/*.ts', '!../**/*.test.ts'], { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

/** Les textes français passés à `t('…')` dans la page, plus les libellés et descriptions des onglets (`label: '…'`, `description: '…'`, traduits par `t(tab.label)`). */
function usedKeys(): Set<string> {
  const keys = new Set<string>();
  for (const [file, text] of Object.entries(files)) {
    for (const m of text.matchAll(/(?<![\w.$])tx?\(\s*'((?:[^'\\]|\\.)*)'/g)) keys.add(m[1].replace(/\\'/g, "'"));
    if (file.endsWith('/tabs.ts')) for (const m of text.matchAll(/(?:label|description):\s*'((?:[^'\\]|\\.)*)'/g)) keys.add(m[1]);
  }
  return keys;
}

/**
 * Textes du pack anglais que la recherche littérale ne retrouve pas dans le Rust (relevé du 03/12/2026) : les deux premiers sont bien écrits en
 * Rust mais assemblés (`format!("Collé{language} — …")`, `{MAX_NAME}`) ; les six autres sont **à trancher** (probablement orphelins ou assemblés
 * ailleurs). Une traduction orpheline nouvelle, elle, fait échouer le test.
 */
const UNMATCHED = [
  "Collé — micro faible : rapproche-toi ou monte le volume d'entrée",
  'Le nom est trop long (40 caractères au plus).',
  'désinstallation impossible',
  'restauration impossible',
  'Texte refusé',
  'Adresse refusée',
  'la liste des modes masqués du fichier est mal formée',
  "trop d'éléments dans la liste des modes masqués du fichier : 100 au maximum",
];

describe('langue de l’interface', () => {
  it('choisit la langue demandée, sinon celle du système, sinon l’anglais', () => {
    expect(resolveLanguage('fr', ['en-US'])).toBe('fr');
    expect(resolveLanguage('en', ['fr-FR'])).toBe('en');
    expect(resolveLanguage('auto', ['fr-FR', 'en'])).toBe('fr');
    expect(resolveLanguage('auto', ['de-DE', 'en-GB'])).toBe('en');
    expect(resolveLanguage('auto', ['de-DE', 'ja'])).toBe('en');
    expect(resolveLanguage(undefined, [])).toBe('en');
  });

  it('ouvre la langue à tout code qui a un pack : le choix, le système, repli sur l’anglais', () => {
    const available = ['fr', 'en', 'es'];
    expect(resolveLanguage('es', ['en-US'], available)).toBe('es');
    expect(resolveLanguage('auto', ['es-MX', 'en'], available)).toBe('es');
    expect(resolveLanguage('auto', ['de-DE'], available)).toBe('en');
    expect(resolveLanguage('es', ['es-MX'])).toBe('en');
    expect(resolveLanguage('de', ['de-DE'], available)).toBe('en');
  });

  it('retombe sur l’anglais quand une clé manque à la langue, puis sur le français', () => {
    setPack('xx', { 'Historique': 'Historia' });
    expect(translate('Historique', 'xx')).toBe('Historia');
    expect(translate('Dictionnaire', 'xx')).toBe('Dictionary');
    expect(translate('Une phrase pas encore traduite', 'xx')).toBe('Une phrase pas encore traduite');
    expect(translate('{n} mots', 'xx', { n: 2 })).toBe('2 words');
  });

  it('traduit en anglais, laisse le français tel quel et garde le français d’une phrase sans traduction', () => {
    expect(translate('Historique', 'fr')).toBe('Historique');
    expect(translate('Historique', 'en')).toBe('History');
    expect(translate('Une phrase pas encore traduite', 'en')).toBe('Une phrase pas encore traduite');
  });

  it('insère les valeurs entre accolades, dans les deux langues', () => {
    expect(translate('{n} mots', 'fr', { n: 3 })).toBe('3 mots');
    expect(translate('{n} mots', 'en', { n: 3 })).toBe('3 words');
    expect(fill('{a} et {b}', { a: 'x' })).toBe('x et {b}');
    expect(fill('sans valeur')).toBe('sans valeur');
  });

  it('traduit les messages du programme qui contiennent une valeur, d’après leur modèle', () => {
    expect(translate('Aucun son capté — vérifie le micro (Microphone (Conexant ISST Audio))', 'en')).toBe('No sound captured — check the microphone (Microphone (Conexant ISST Audio))');
    expect(translate('Collé en anglais — micro faible : rapproche-toi ou monte le volume d\'entrée', 'en')).toContain('Pasted in English');
    expect(translate('Aucun son capté — vérifie le micro (X)', 'fr')).toBe('Aucun son capté — vérifie le micro (X)');
  });

  it('traduit le retour automatique d’un moteur et les échecs de démarrage (tâche 2 du lot 4)', () => {
    expect(translate('llama.cpp b8123 n\'a pas démarré, retour à b8001', 'en')).toBe('llama.cpp b8123 did not start, back to b8001');
    expect(translate('fichier plus gros qu\'annoncé (plus de 150 Mo) : téléchargement arrêté', 'en')).toBe('file bigger than announced (more than 150 MB): download stopped');
    expect(translate('Whisper s\'est arrêté au démarrage alors que le modèle est lisible : c\'est le moteur qui ne démarre pas', 'en')).toContain('the engine itself does not start');
    expect(translate('llama.cpp n\'a pas pu démarrer (modèle illisible ? voir essai-llama.log)', 'en')).toBe('llama.cpp could not start (unreadable model? see essai-llama.log)');
  });

  // C13 tâche 3 : la raison d'un échec (texte français du moteur) se traduit avec le message qui la porte, en anglais comme en espagnol.
  it('traduit la raison d’un échec dans « traduction impossible » et « Reformulation impossible » (anglais, espagnol, français inchangé)', () => {
    const es = Object.entries(packFiles).find(([file]) => file.includes('/es/'))![1];
    setPack('es', es);
    try {
      const search = (reason: string) => `Recherche non ouverte : traduction impossible — ${reason}`;
      const rewrite = (reason: string) => `Reformulation impossible — ${reason}`;
      expect(translate(search('LM Studio ne répond pas — lance-le sur cet ordinateur'), 'en')).toBe('Search not opened: translation not possible — LM Studio is not answering — start it on this computer');
      expect(translate(search('LM Studio ne répond pas — lance-le sur cet ordinateur'), 'es')).toBe('Búsqueda no abierta: traducción imposible — LM Studio no responde — ejecútalo en este ordenador');
      expect(translate(rewrite('OpenRouter : erreur 500'), 'en')).toBe('Rewrite not possible — OpenRouter: error 500');
      expect(translate(rewrite('OpenRouter : erreur 500'), 'es')).toBe('Reformulación imposible — OpenRouter: error 500');
      expect(translate(rewrite('Clé OpenRouter manquante'), 'es')).toBe('Reformulación imposible — Falta la clave de OpenRouter');
      // Une raison qui porte un jeton de menu : le chemin se construit dans la langue affichée.
      expect(translate(search('Aucun moteur de mise au propre : choisis-en un dans {page:engines}'), 'en')).toContain('No cleanup engine: choose one in Configure');
      // Une raison inconnue reste telle quelle ; le français n'est jamais touché.
      expect(translate(search('raison inconnue'), 'en')).toBe('Search not opened: translation not possible — raison inconnue');
      expect(translate(search('OpenRouter : erreur 500'), 'fr')).toBe(search('OpenRouter : erreur 500'));
      // Le message du moteur absent dit où le choisir, dans chaque langue.
      const missing = 'Recherche non ouverte : traduire demande un moteur de mise au propre, à choisir dans {page:engines}';
      expect(translate(missing, 'en')).toMatch(/^Search not opened: translating needs a cleanup engine, to be chosen in .+/);
      expect(translate(missing, 'es')).toMatch(/^Búsqueda no abierta: traducir requiere un motor de corrección, que se elige en .+/);
      expect(translate(missing, 'en')).not.toContain('{');
    } finally {
      clearPacks();
      setPack('en', en);
    }
  });

  it('garde dans chaque traduction les mêmes valeurs insérées que le texte français', () => {
    for (const [french, english] of Object.entries(en)) {
      expect(english.trim(), french).not.toBe('');
      expect(placeholders(english), french).toEqual(placeholders(french));
    }
  });

  it('tient le pack espagnol à 100 % de l’anglais, avec les mêmes {valeurs} et le tutoiement', () => {
    const es = Object.entries(packFiles).find(([file]) => file.includes('/es/'))![1];
    const missing = Object.keys(en).filter((key) => !(key in es));
    expect(missing, 'textes du pack anglais sans traduction espagnole').toEqual([]);
    for (const [french, spanish] of Object.entries(es)) {
      expect(spanish.trim(), french).not.toBe('');
      expect(placeholders(spanish), french).toEqual(placeholders(french));
    }
    // Les textes propres à l'espagnol (le menu de l'icône, que Rust traduit) existent bien dans le Rust.
    const rust = rustSources();
    const own = Object.keys(es).filter((key) => !(key in en));
    expect(own.filter((key) => !key.split(/\{\w+\}/).filter((p) => p.length > 2).every((p) => rust.includes(p))), 'textes espagnols que le Rust n’utilise pas').toEqual([]);
    expect(Object.entries(es).filter(([, spanish]) => /\b(usted|ustedes)\b/i.test(spanish) && !/trata|trato|de usted/i.test(spanish)).map(([key]) => key.slice(0, 60))).toEqual([]);
  });

  it('traduit tous les textes de la page, sans traduction orpheline', () => {
    const used = usedKeys();
    expect(used.size, 'la lecture des textes de la page ne trouve rien').toBeGreaterThan(30);
    const missing = [...used].filter((k) => !(k in en));
    expect(missing, 'textes de la page sans traduction (à ajouter dans langues/en/interface.json)').toEqual([]);
  });

  it('n’a aucune traduction orpheline : chaque clé est un texte de la page ou un texte écrit en Rust', () => {
    const used = usedKeys();
    const rust = rustSources();
    // Le texte tel qu'on l'écrit entre guillemets en Rust ; les `{valeurs}` et le raccourci de collage (« Ctrl+V » ou « ⌘V », choisi par Rust) coupent la clé en morceaux, cherchés un par un.
    const inRust = (key: string) =>
      key
        // Un jeton de menu (`{page:engines}`) s'écrit `{{page:engines}}` dans un `format!`.
        .split(/\{\w+\}|\{\{?(?:page|carte):[^{}\s]+\}\}?|Ctrl\+V|⌘V/)
        .filter((piece) => piece.length > 2)
        .every((piece) => rust.includes(piece.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n')));
    const orphans = Object.keys(en).filter((key) => !used.has(key) && !inRust(key) && !UNMATCHED.includes(key));
    expect(UNMATCHED.filter((key) => !(key in en)), 'texte de UNMATCHED qui n’est plus dans le pack : le retirer de la liste').toEqual([]);
    expect(orphans, 'traductions que ni la page ni le programme n’utilisent plus').toEqual([]);
  });

  it('écran Dictionnaire : aucune clé (signes dictés et listes comprises) ne retombe sur le français en anglais ni en espagnol', () => {
    const es = Object.entries(packFiles).find(([file]) => file.includes('/es/'))![1];
    const source = Object.entries(files).find(([file]) => file.endsWith('/tabs/Dictionary.svelte'))![1];
    const keys = new Set([...source.matchAll(/(?<![\w.$])tx?\(\s*'((?:[^'\\]|\\.)*)'/g)].map((m) => m[1].replace(/\\'/g, "'")));
    expect(keys.size, 'la lecture de l’écran Dictionnaire ne trouve rien').toBeGreaterThan(40);
    // Les signes communs du pack français et les phrases d'exemple des listes y figurent bien.
    for (const said of ['ouvrez la parenthèse', 'astérisque', 'tiret · puce', 'du lait']) expect(keys.has(said), said).toBe(true);
    // Mots identiques dans les trois langues, voulus (noms de symboles ou de signes).
    const same = new Set(['underscore', 'tilde', 'hashtag', 'esperluette', 'Information', 'Corrections', '{n} correction(s)']);
    for (const [name, pack] of [['en', en], ['es', es]] as const) {
      const fallsBack = [...keys].filter((key) => !(key in pack) || (pack[key] === key && !same.has(key)));
      expect(fallsBack, `clés de l’écran Dictionnaire sans traduction ${name}`).toEqual([]);
    }
  });

  it('ne renvoie jamais à l’ancien onglet « Réglages → Moteurs » (essai Windows C7 : l’onglet s’appelle « Moteurs et modèles »)', () => {
    const old = /Réglages → Moteurs|Settings → Engines|Ajustes → Motores/;
    const packs = Object.values(packFiles).flatMap((pack) => Object.entries(pack).flat());
    expect(packs.filter((text) => old.test(text)).map((text) => text.slice(0, 60))).toEqual([]);
    expect(old.test(rustSources().replace(/\/\/[^\n]*/g, '')), 'un message écrit en Rust nomme encore l’ancien onglet').toBe(false);
  });
});

describe('tutoiement (tâche 9)', () => {
  const vous = /\b(vous|votre|vos|vôtres?)\b/i;
  const clean = (text: string) => text.replace(/rendez-vous/gi, '');

  it('aucun texte français de l’interface ne contient « vous », « votre » ou « vos »', () => {
    const found: string[] = [];
    for (const key of usedKeys()) if (vous.test(clean(key))) found.push(key.slice(0, 80));
    for (const key of Object.keys(en)) if (vous.test(clean(key))) found.push(key.slice(0, 80));
    expect(found).toEqual([]);
  });
});
