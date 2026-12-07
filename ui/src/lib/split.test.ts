import { describe, expect, it } from 'vitest';
import { clampSplit, GRIP, MIN_CARD, savedSplit, shareAt, splitLayout, SPLIT_MAX, SPLIT_MIN } from './split';
import { UiStateCache } from './uiState';

/** Largeur de la paire pour une fenêtre large de `win` px : menu latéral (210) et marges de la page (2 × 20), moins une barre de
 * défilement de Windows (17) si `scrollbar`. Au-dessous de 640 px le menu passe en haut : hors du champ de ces tests. */
const pairWidth = (win: number, scrollbar: boolean) => win - 210 - 40 - (scrollbar ? 17 : 0);

/** Largeurs des deux cartes (px) d'après `grid-template-columns` (`minmax(0, Afr) 14px minmax(0, Bfr)`). */
function widths(width: number, columns: string): number[] {
  const fr = [...columns.matchAll(/minmax\(0, (\d+)fr\)/g)].map((m) => Number(m[1]));
  const total = fr.reduce((a, b) => a + b, 0);
  const room = fr.length === 2 ? width - GRIP : width;
  return fr.map((f) => (room * f) / total);
}

describe('largeur des cartes côte à côte', () => {
  it('aucune carte ne déborde ni ne descend sous sa largeur minimale, de 800 à 1 920 px, quelle que soit la part retenue', () => {
    for (let win = 800; win <= 1920; win++) {
      for (const scrollbar of [false, true]) {
        const width = pairWidth(win, scrollbar);
        for (const share of [SPLIT_MIN, 35, 50, 58, 64, SPLIT_MAX]) {
          const l = splitLayout(width, share);
          const cards = widths(width, l.columns);
          const used = cards.reduce((a, b) => a + b, 0) + (l.stacked ? 0 : GRIP);
          expect(used, `fenêtre ${win}, part ${share}`).toBeLessThanOrEqual(width + 0.001);
          for (const c of cards) expect(c, `fenêtre ${win}, part ${share}`).toBeGreaterThanOrEqual(MIN_CARD - 0.001);
          expect(cards.length).toBe(l.stacked ? 1 : 2);
        }
      }
    }
  });

  it('côte à côte dès que deux cartes tiennent, l’une sous l’autre sinon (fenêtre de 800 px : l’une sous l’autre)', () => {
    expect(splitLayout(pairWidth(800, false), 50).stacked).toBe(true);
    expect(splitLayout(2 * MIN_CARD + GRIP - 1, 50).stacked).toBe(true);
    expect(splitLayout(2 * MIN_CARD + GRIP, 50).stacked).toBe(false);
    expect(splitLayout(pairWidth(1100, true), 50).stacked).toBe(false);
    expect(splitLayout(pairWidth(1920, false), 50).stacked).toBe(false);
  });

  it('la part suit la fenêtre : la même part donne la même proportion quand elle tient, ramenée sinon', () => {
    expect(splitLayout(1214, 64)).toEqual({ stacked: false, columns: 'minmax(0, 768fr) 14px minmax(0, 432fr)', share: 64 });
    expect(splitLayout(1614, 64).share).toBe(64);
    // Fenêtre étroite : 80 % laisserait moins de 280 px à la seconde carte.
    const narrow = splitLayout(700, 80);
    expect(narrow.share).toBe(Math.round(((700 - GRIP - MIN_CARD) / (700 - GRIP)) * 100));
    expect(widths(700, narrow.columns)[1]).toBeCloseTo(MIN_CARD, 6);
  });

  it('largeur encore inconnue : côte à côte, à la part demandée', () => {
    expect(splitLayout(0, 58)).toEqual({ stacked: false, columns: 'minmax(0, 58fr) 14px minmax(0, 42fr)', share: 58 });
  });

  it('borne la part et refuse une part retenue inutilisable', () => {
    expect([clampSplit(5), clampSplit(41.6), clampSplit(99)]).toEqual([SPLIT_MIN, 42, SPLIT_MAX]);
    expect([savedSplit(undefined), savedSplit(19), savedSplit(81), savedSplit(NaN), savedSplit(64)]).toEqual([null, null, null, null, 64]);
  });

  it('la poignée sous le pointeur donne la part, bornée', () => {
    // Paire de 1 014 px à partir de x = 260 : place de 1 000 px, milieu de la poignée sous le pointeur.
    expect(shareAt(260 + 400 + GRIP / 2, 260, 1014)).toBe(40);
    expect(shareAt(260, 260, 1014)).toBe(SPLIT_MIN);
    expect(shareAt(5000, 260, 1014)).toBe(SPLIT_MAX);
    expect(shareAt(100, 0, 0)).toBe(50);
  });

  it('la largeur choisie est retrouvée après un redémarrage (fichier d’états de Scriibe)', async () => {
    let kept: Record<string, unknown> = {};
    const server = async (_path: string, body?: unknown) => {
      if (body) kept = { ...kept, ...(body as object) };
      return kept;
    };
    const first = new UiStateCache(server);
    await first.load();
    first.save({ dashboardSplit: 64 }, 300);
    first.save({ dictionarySplit: 35 });
    first.flush();
    await new Promise((r) => setTimeout(r, 0));
    // Nouveau lancement : nouvelle page, nouvelle mémoire ; l'état vient du programme.
    const second = new UiStateCache(server);
    await second.load();
    expect([savedSplit(second.state.dashboardSplit), savedSplit(second.state.dictionarySplit)]).toEqual([64, 35]);
  });
});
