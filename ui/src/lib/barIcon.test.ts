import { describe, expect, it } from 'vitest';
import { modeBesideIconLabel } from './barIcon';

describe('case « mode à côté de l’icône »', () => {
  it('nomme la barre du système : des menus sous Mac, du haut sous Linux', () => {
    expect(modeBesideIconLabel('macos')).toBe('Écrire le mode actif à côté de l’icône de la barre des menus');
    expect(modeBesideIconLabel('linux')).toBe('Écrire le mode actif à côté de l’icône de la barre du haut');
  });

  it('est absente sous Windows', () => {
    expect(modeBesideIconLabel('windows')).toBeNull();
  });
});
