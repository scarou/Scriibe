import { describe, expect, it } from 'vitest';
import { heardKey, MAX_TOTAL_WORDS, MAX_WORD, parseWordList, saveError, storedDictionary, withCorrection } from './dictionary';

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
