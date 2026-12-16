import { describe, expect, it } from 'vitest';
import { loadLabel } from './unslothCatalog';

const t = (text: string, vars: Record<string, string | number> = {}) => text.replace(/\{(\w+)\}/g, (_, k) => String(vars[k] ?? ''));
const size = (bytes: number) => `${(bytes / 1e9).toFixed(1)} Go`;
const running = (phase: 'downloading' | 'loading' | 'unknown', done = 0, total = 0) =>
  ({ state: 'running', id: 'qwen3.5-2b', name: 'Qwen3.5 2B', phase, done, total }) as const;

describe('catalogue Unsloth : l’avancement affiché', () => {
  it('téléchargement avec taille connue : octets faits, attendus et pourcentage', () => {
    expect(loadLabel(running('downloading', 1_200_000_000, 4_200_000_000), size, t)).toBe('Téléchargement : 1.2 Go sur 4.2 Go (28 %)');
  });

  it('téléchargement sans taille lisible, chargement, forme inconnue : jamais une erreur', () => {
    expect(loadLabel(running('downloading', 5, 0), size, t)).toBe('Téléchargement…');
    expect(loadLabel(running('loading'), size, t)).toBe('Chargement…');
    expect(loadLabel(running('unknown'), size, t)).toBe('en cours…');
  });

  it('le pourcentage ne dépasse jamais 100', () => {
    expect(loadLabel(running('downloading', 9, 4), size, t)).toContain('(100 %)');
  });
});
