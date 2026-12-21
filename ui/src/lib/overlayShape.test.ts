import { describe, expect, it } from 'vitest';
import { windowReduced } from './overlayShape';

describe('windowReduced (M4 : pas de saut de 12 px à l apparition de la capsule)', () => {
  const shape = { width: 260, height: 41 };
  it('la fenêtre normale (440 × 110) n est pas réduite : la marge reste', () => {
    expect(windowReduced({ width: 440, height: 110 }, shape)).toBe(false);
  });
  it('la fenêtre réduite à la capsule l est, à 1 px d arrondi près', () => {
    expect(windowReduced({ width: 260, height: 41 }, shape)).toBe(true);
    expect(windowReduced({ width: 261, height: 42 }, shape)).toBe(true);
  });
  it('une fenêtre encore trop large ou trop haute ne l est pas', () => {
    expect(windowReduced({ width: 440, height: 41 }, shape)).toBe(false);
    expect(windowReduced({ width: 260, height: 110 }, shape)).toBe(false);
  });
  it('sans mesure envoyée, jamais réduite', () => {
    expect(windowReduced({ width: 10, height: 10 }, null)).toBe(false);
  });
});
