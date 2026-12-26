import { describe, expect, it } from 'vitest';
import { joinKeys } from './i18n.svelte';
import { exportWhere } from './exportwhere';
import { liveHint } from './livehint';

describe('textes selon le système (chantier 2, tâche 2)', () => {
  it('joinKeys saute les libellés vides : pas de « + » en trop sous GNOME sans raccourci de traduction', () => {
    expect(joinKeys('Ctrl + ←', 'Alt')).toBe('Ctrl + ← + Alt');
    expect(joinKeys('Ctrl + ←', '')).toBe('Ctrl + ←');
    expect(joinKeys('Ctrl + ←', undefined)).toBe('Ctrl + ←');
  });

  it('la carte d’export ne parle que du système en cours : la boîte partout, et sous Linux le repli (Documents) si le bureau n’en offre pas', () => {
    expect(exportWhere('linux')).toMatch(/^Une boîte te demande où l’enregistrer ; si ton bureau n’en offre pas/);
    expect(exportWhere('linux')).toMatch(/Documents/);
    for (const os of ['macos', 'windows']) {
      expect(exportWhere(os)).toBe('Une boîte te demande où l’enregistrer.');
      expect(exportWhere(os)).not.toMatch(/Documents/);
    }
  });

  it('la consigne de l’essai en direct nomme le raccourci de GNOME sous GNOME, et la touche tenue ailleurs', () => {
    expect(liveHint('un éditeur', 'Ctrl + ←', 'Ctrl + →', true)).toBe('Ouvre un éditeur, tiens le raccourci de GNOME Ctrl + ←, parle, relâche. Pour traduire, tiens Ctrl + → à la place.');
    expect(liveHint('un éditeur', 'Ctrl + ←', '', true)).toBe('Ouvre un éditeur, tiens le raccourci de GNOME Ctrl + ←, parle, relâche.');
    expect(liveHint('un éditeur', 'Ctrl droit', 'Maj', false)).toBe('Ouvre un éditeur, maintiens Ctrl droit, parle, relâche. Maj en plus : traduction. Toute autre touche pendant l’appui : annulation.');
    expect(liveHint('un éditeur', 'Ctrl droit', '', false)).not.toMatch(/GNOME/);
  });
});
