import { describe, expect, it } from 'vitest';
import { isSelfTitled, stripTitle } from './failureText';

// Les packs livrés, lus tels quels : le titre et le message traduits viennent des mêmes fichiers que ceux de la page.
const packFiles = import.meta.glob('../../../langues/*/interface.json', { import: 'default', eager: true }) as Record<string, Record<string, string>>;
const pack = (code: string): Record<string, string> => Object.entries(packFiles).find(([file]) => file.includes(`/${code}/`))![1];
const tr = (code: string) => (text: string): string => (code === 'fr' ? text : (pack(code)[text] ?? text));

const NOT_DONE = ['autorisation Accessibilité manquante', 'le presse-papiers contient autre chose que du texte', 'sélection illisible'];
const FULL = (why: string) => `Commande non faite : ${why} — phrase collée comme du texte`;

describe('M7 : le titre dit quoi, le détail dit pourquoi', () => {
  it('« Commande inconnue » et « Commande non reconnue » sont des titres complets, affichés seuls', () => {
    expect(isSelfTitled('Commande inconnue')).toBe(true);
    expect(isSelfTitled('Commande non reconnue')).toBe(true);
    expect(isSelfTitled(FULL('sélection illisible'))).toBe(false);
    expect(isSelfTitled('Commande trop longue')).toBe(false);
  });

  for (const code of ['fr', 'en', 'es']) {
    it(`${code} : le détail d'une commande non faite ne répète plus le titre`, () => {
      const t = tr(code);
      const headline = t('Commande non faite');
      for (const why of NOT_DONE) {
        const full = t(FULL(why));
        expect(full.startsWith(headline), `${code} : le message traduit commence par le titre`).toBe(true);
        const detail = stripTitle(full, headline);
        expect(detail.toLowerCase()).not.toContain(headline.toLowerCase());
        expect(detail).not.toMatch(/^[\s:]/);
        expect(detail.length).toBeGreaterThan(10);
        expect(full.endsWith(detail), 'le détail est la fin du message').toBe(true);
      }
    });

    it(`${code} : les deux titres complets existent dans le pack`, () => {
      const t = tr(code);
      expect(t('Commande inconnue')).not.toBe('');
      expect(t('Commande non reconnue')).not.toBe('');
      if (code !== 'fr') expect(t('Commande inconnue')).not.toBe('Commande inconnue');
    });
  }

  it('un détail qui ne commence pas par le titre, ou qui est le titre, reste correct', () => {
    expect(stripTitle('Reformulation impossible', 'Commande non faite')).toBe('Reformulation impossible');
    expect(stripTitle('Commande non faite', 'Commande non faite')).toBe('');
    expect(stripTitle('Commande non faite autrement', 'Commande non faite')).toBe('Commande non faite autrement');
    expect(stripTitle('texte', '')).toBe('texte');
  });
});
