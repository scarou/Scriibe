import { describe, expect, it } from 'vitest';
import { conflictSeverity, conflictsOf, conflictSummary, conflictText, heardKey, MAX_TOTAL_WORDS, MAX_WORD, parseWordList, saveError, storedDictionary, withCorrection, type Conflict } from './dictionary';
import { fill } from './i18n';

describe('signal de conflit (tâche 5)', () => {
  const t = (text: string, vars?: Record<string, string | number>) => fill(text, vars);
  const yields: Conflict = { index: 1, kind: 'yields', subject: 'slash', example: ['un slash', 'un /'] };
  const context: Conflict = { index: 2, kind: 'context', subject: 'tiré', example: ["J'ai tiré", "J'ai tiret"] };
  const duplicate: Conflict = { index: 3, kind: 'duplicate', subject: '', example: null };

  it('dit les trois sortes dans les mots fixés par la note, l’exemple généré', () => {
    expect(conflictText(yields, t)).toBe('Contient « slash », un signe dicté que Scriibe connaît : tant que cette entrée existe, Scriibe n’applique plus ce signe ni ses précautions (« un slash » peut devenir « un / »).');
    expect(conflictText(context, t)).toBe("« tiré » est aussi un mot courant ; Scriibe ne le lit comme puce qu’en début de ligne. Cette entrée le remplace partout (« J'ai tiré » → « J'ai tiret »).");
    expect(conflictText(duplicate, t)).toBe('Scriibe le fait déjà, avec ses précautions : cette entrée n’est pas appliquée.');
  });

  it('omet l’exemple quand il n’y en a pas de sûr', () => {
    expect(conflictText({ ...context, example: null }, t)).not.toContain('(');
    expect(conflictText({ ...yields, example: null }, t)).not.toContain('peut devenir');
  });

  it('classe le doublon en information et les deux autres en avertissement', () => {
    expect([yields, context, duplicate].map(conflictSeverity)).toEqual(['warning', 'warning', 'info']);
  });

  it('la synthèse ne compte que les avertissements, une fois par entrée', () => {
    expect(conflictSummary([yields, context, duplicate], t)).toBe('2 entrées contredisent une règle de Scriibe.');
    expect(conflictSummary([yields, { ...yields, subject: 'autre' }], t)).toBe('Une entrée contredit une règle de Scriibe.');
    expect(conflictSummary([duplicate], t)).toBe('');
    expect(conflictSummary([], t)).toBe('');
  });

  it('retrouve les signaux d’une entrée', () => {
    expect(conflictsOf([yields, context, duplicate], 2)).toEqual([context]);
    expect(conflictsOf([yields], 0)).toEqual([]);
  });
});

describe('heardKey', () => {
  it('ignore la casse, les espaces multiples et la forme de l’apostrophe', () => {
    expect(heardKey('  Cloud   CODE ')).toBe('cloud code');
    expect(heardKey('l’avion')).toBe(heardKey("L'avion"));
  });
});

describe('withCorrection', () => {
  const list = [
    { heard: 'cloud code', written: 'Claude Code' },
    { heard: 'cri be', written: 'Scriibe' },
  ];

  it('ajoute une correction nouvelle à la fin', () => {
    expect(withCorrection(list, { heard: 'tauri', written: 'Tauri' })).toHaveLength(3);
  });

  it('remplace la valeur d’un « entendu » déjà présent, à la même place, au lieu de doubler la ligne', () => {
    const out = withCorrection(list, { heard: 'Cloud  Code', written: 'Claude code' });
    expect(out).toHaveLength(2);
    expect(out[0]).toEqual({ heard: 'Cloud  Code', written: 'Claude code' });
    expect(out[1]).toBe(list[1]);
  });
});

describe('réponse à un enregistrement', () => {
  it('rend le dictionnaire quand le serveur l’a enregistré', () => {
    const ok = { words: ['Scriibe'], corrections: [{ heard: 'cri be', written: 'Scriibe' }] };
    expect(storedDictionary(ok)).toBe(ok);
    expect(saveError(ok)).toBeUndefined();
  });

  it('ne prend pas une réponse d’erreur pour un dictionnaire (elle casserait la page)', () => {
    const refused = { ok: false as const, error: 'Le fichier dictionary.json est illisible' };
    expect(storedDictionary(refused)).toBeNull();
    expect(saveError(refused)).toBe('Le fichier dictionary.json est illisible');
    expect(storedDictionary({ ok: false })).toBeNull();
  });
});

describe('parseWordList', () => {
  it('lit une ligne par mot et ignore les doublons (avec le dictionnaire et entre eux), casse et espaces ignorés', () => {
    const out = parseWordList('Guennec\n  claude   code \nCLAUDE CODE\nTauri\nguennec', ['Claude Code']);
    expect(out.added).toEqual(['Guennec', 'Tauri']);
    expect(out.duplicates).toBe(3);
  });

  it('retire les puces et les numéros de tête, saute les lignes vides', () => {
    const out = parseWordList('- Dupont\n• Martin\n\n1. Durand\n2) Petit\n* Roux', []);
    expect(out.added).toEqual(['Dupont', 'Martin', 'Durand', 'Petit', 'Roux']);
  });

  it('coupe une liste sur une seule ligne aux virgules, mais garde les virgules dès qu’il y a plusieurs lignes ou un point-virgule', () => {
    expect(parseWordList('Dupont, Martin,Durand', []).added).toEqual(['Dupont', 'Martin', 'Durand']);
    expect(parseWordList('Paris, Texas\nLyon', []).added).toEqual(['Paris, Texas', 'Lyon']);
    expect(parseWordList('Paris, Texas; Lyon', []).added).toEqual(['Paris, Texas', 'Lyon']);
  });

  it('écarte les expressions trop longues et compte ce qui dépasse la limite du dictionnaire', () => {
    const long = 'a'.repeat(MAX_WORD + 1);
    const out = parseWordList(`${long}\nok\n${'b'.repeat(MAX_WORD)}`, []);
    expect(out.tooLong).toBe(1);
    expect(out.added).toHaveLength(2);
    const full = Array.from({ length: MAX_TOTAL_WORDS - 1 }, (_, i) => `mot ${i}`);
    const over = parseWordList('un\ndeux\ntrois', full);
    expect(over.added).toEqual(['un']);
    expect(over.overLimit).toBe(2);
  });

  it('ne garde rien d’un texte vide', () => {
    expect(parseWordList('  \n ; , ', [])).toEqual({ added: [], duplicates: 0, tooLong: 0, overLimit: 0 });
  });
});
