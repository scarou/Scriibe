import { afterEach, describe, expect, it } from 'vitest';
import { activeGroupId, isMenuFolded, menuFoldKey, menuFoldsOf, savedMenuFold, toggleMenuGroup } from './menuFolds';
import { tabGroups } from './tabs';
import { cleanUiState, UiStateCache } from './uiState';

const groups = [
  { id: 'a', tabs: [{ id: 'x' }, { id: 'y' }] },
  { id: 'b', tabs: [{ id: 'z' }] },
];

describe('groupes repliables du menu', () => {
  it('replier puis rouvrir un groupe', () => {
    const closed = toggleMenuGroup({}, 'b', 'x');
    expect(closed).toEqual({ 'menu-b': true });
    expect(isMenuFolded(closed, 'b', 'x')).toBe(true);
    const reopened = toggleMenuGroup(closed, 'b', 'x');
    expect(reopened).toEqual({ 'menu-b': false });
    expect(isMenuFolded(reopened, 'b', 'x')).toBe(false);
  });

  it('ne touche pas aux autres clés (cartes repliées) ni à l’objet reçu', () => {
    const before = { 'modes-mes-modes': true };
    const after = toggleMenuGroup(before, 'a', null);
    expect(after).toEqual({ 'modes-mes-modes': true, 'menu-a': true });
    expect(before).toEqual({ 'modes-mes-modes': true });
  });

  it('le groupe de la page affichée n’est jamais caché, même retenu replié, et ne se replie pas au clic', () => {
    const folds = { 'menu-a': true };
    expect(isMenuFolded(folds, 'a', activeGroupId(groups, 'y'))).toBe(false);
    expect(isMenuFolded(folds, 'a', activeGroupId(groups, 'z'))).toBe(true);
    expect(toggleMenuGroup({}, 'a', 'a')).toEqual({});
    // L'état retenu est gardé : le groupe se replie dès que l’on change de page.
    expect(savedMenuFold(folds, 'a')).toBe(true);
  });

  it('l’Aide est hors groupe : aucun groupe actif, tous peuvent se replier', () => {
    expect(activeGroupId(groups, 'help')).toBeNull();
    expect(isMenuFolded({ 'menu-a': true, 'menu-b': true }, 'a', null)).toBe(true);
  });

  it('chaque page du menu appartient à un groupe actif, avec des identifiants de groupe distincts', () => {
    expect(new Set(tabGroups.map((g) => g.id)).size).toBe(tabGroups.length);
    for (const g of tabGroups) for (const tab of g.tabs) expect(activeGroupId(tabGroups, tab.id)).toBe(g.id);
  });

  it('une clé héritée de l’objet n’est pas un état retenu', () => {
    expect(savedMenuFold({}, 'constructor')).toBe(false);
    expect(menuFoldKey('x')).toBe('menu-x');
  });

  it('menuFoldsOf ne garde que les groupes du menu', () => {
    expect(menuFoldsOf({ 'menu-a': true, 'menu-zz': true, carte: true }, groups)).toEqual({ 'menu-a': true });
  });

  describe('état relu au lancement suivant', () => {
    afterEach(() => undefined);

    it('ce qui est envoyé est relu tel quel par le cache d’états', async () => {
      const sent: unknown[] = [];
      const first = new UiStateCache(async (_p, body) => (sent.push(body), {}));
      first.save({ folds: { [menuFoldKey('b')]: true } });
      expect(first.state.folds).toEqual({ 'menu-b': true });
      const second = new UiStateCache(async () => ({ folds: { 'menu-b': true, 'menu-a': false } }));
      await second.load();
      expect(isMenuFolded(second.state.folds, 'b', null)).toBe(true);
      expect(isMenuFolded(second.state.folds, 'a', null)).toBe(false);
      expect(cleanUiState({ folds: { 'menu-b': 'oui' } }).folds).toEqual({});
    });
  });
});
