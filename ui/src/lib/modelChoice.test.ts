import { describe, expect, it } from 'vitest';
import { fitOf, groupChoices, selectable, type LlamaChoice } from './modelChoice';

const c = (path: string, fit: LlamaChoice['fit'], size = 1): LlamaChoice => ({ path, size, fit, own: false });

describe('sélecteur du modèle GGUF', () => {
  const list = [
    c('/m/latouchecarre-gemma-4-E4B.gguf', 'tried'),
    c('/lms/Qwen3.5-4B-Q4_K_M.gguf', 'fits'),
    c('/lms/gemma-4-12B-it-Q4_0.gguf', 'too-big', 6_900_000_000),
    c('/lms/big-00001-of-00003.gguf', 'split'),
    c('/lms/nuage.gguf', 'not-downloaded'),
  ];

  it('range les essayés, puis les adaptés, puis les non adaptés', () => {
    const g = groupChoices(list, '');
    expect(g.tried.map((x) => x.path)).toEqual(['/m/latouchecarre-gemma-4-E4B.gguf']);
    expect(g.fits.map((x) => x.path)).toEqual(['/lms/Qwen3.5-4B-Q4_K_M.gguf']);
    expect(g.others.map((x) => x.fit)).toEqual(['too-big', 'split', 'not-downloaded']);
    expect(g.outside).toBeNull();
  });

  it('montre un modèle choisi hors liste sans l’effacer', () => {
    expect(groupChoices(list, '/disque/absent.gguf').outside).toBe('/disque/absent.gguf');
    expect(groupChoices(list, '/lms/nuage.gguf').outside).toBeNull();
  });

  it('un trop gros se choisit avec avertissement, un modèle en morceaux ou dans le nuage non', () => {
    expect(selectable('too-big')).toBe(true);
    expect(selectable('split')).toBe(false);
    expect(selectable('not-downloaded')).toBe(false);
    expect(fitOf(list, '/lms/gemma-4-12B-it-Q4_0.gguf')).toBe('too-big');
    expect(fitOf(list, '/ailleurs.gguf')).toBeNull();
  });
});
