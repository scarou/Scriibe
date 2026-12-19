import { describe, expect, it } from 'vitest';
import { menus, navTarget } from './menus';
import { settings } from './settings.svelte';
import { tabGroups } from './tabs';
import { view } from './view.svelte';
import {
  advancedEngineShown, cardInUse, cardOnlyRevealed, cardShown, defaultFold, isAdvancedCard, isAdvancedPage, LOCKABLE, lockFor, NO_USE,
  revealKey, type InUse, type LockFacts,
} from './view';

const none = new Set<string>();
const advancedCards = menus.cards.filter((c) => isAdvancedCard(c.id));

describe('classement des pages et des cartes (P1)', () => {
  it('chaque page et chaque carte est classée, une carte ouverte depuis une autre suit la sienne', () => {
    for (const p of menus.pages) expect(typeof p.advanced, `page ${p.id}`).toBe('boolean');
    for (const c of menus.cards) {
      if (c.parent) {
        const origin = menus.cards.find((o) => o.id === c.parent);
        expect(origin, `carte d'origine de ${c.id}`).toBeDefined();
        expect(origin!.parent, `${c.id} : un seul niveau`).toBeUndefined();
        expect(c.advanced, `${c.id} suit sa carte d'origine`).toBeUndefined();
      } else expect(typeof c.advanced, `carte ${c.id}`).toBe('boolean');
    }
  });

  it('classe comme le cadrage : Mesures et essais, les moteurs avancés, les modes et commandes personnels', () => {
    expect(menus.pages.filter((p) => p.advanced).map((p) => p.id)).toEqual(['measures']);
    for (const id of ['install-versions-des-moteurs', 'install-dossier-des-modeles', 'ajout-hugging-face', 'modes-mes-modes', 'commandes-sites', 'commandes-extraits',
      'commandes-applications', 'commandes-perso', 'commandes-reformulation', 'dictionary-export-import', 'dictionary-tableur', 'utilisateurs', 'logo-anime',
      'packs-langues', 'reglages-emplacements']) expect(isAdvancedCard(id), id).toBe(true);
    for (const id of ['moteurs', 'install-etat-de-linstallation', 'install-les-programmes', 'install-modeles-recommandes', 'modeles-installes', 'dictee',
      'dictionary-mots-a-ecrire-exactement', 'commandes-integrees', 'profil-personne', 'cles', 'theme', 'langue', 'indicateur', 'affichage', 'sauvegarde',
      'update-version', 'desinstaller']) expect(isAdvancedCard(id), id).toBe(false);
    expect(isAdvancedCard('dictionary-import')).toBe(true);
    expect(isAdvancedCard('mode-import')).toBe(true);
    expect(isAdvancedPage('measures')).toBe(true);
    expect(isAdvancedPage('engines')).toBe(false);
  });

  it('la page « Mesures et essais » est la seule du groupe « Avancé » du menu, et la page Aide n’est jamais masquée', () => {
    expect(tabGroups.find((g) => g.id === 'avance')!.tabs.map((t) => t.id)).toEqual(['measures']);
    expect(isAdvancedPage('help')).toBe(false);
  });
});

describe('Essentiel masque, Avancé montre tout, un lien révèle (P1, P3)', () => {
  it('en Avancé, toutes les cartes sont à l’écran (l’interface de la 0.29)', () => {
    for (const c of menus.cards) expect(cardShown(c.id, 'advanced', none, NO_USE), c.id).toBe(true);
  });

  it('en Essentiel, les cartes avancées sont masquées et les autres affichées', () => {
    for (const c of menus.cards) expect(cardShown(c.id, 'essential', none, NO_USE), c.id).toBe(!isAdvancedCard(c.id));
  });

  it('un lien (nav.go) vers une carte avancée l’affiche, avec le bandeau « Réglage avancé »', () => {
    for (const c of advancedCards) {
      const revealed = new Set([revealKey(c.id)]);
      expect(cardShown(c.id, 'essential', revealed, NO_USE), c.id).toBe(true);
      expect(cardOnlyRevealed(c.id, 'essential', revealed, NO_USE), c.id).toBe(true);
    }
  });

  it('une carte d’export ou d’import suit sa carte d’origine', () => {
    expect(revealKey('dictionary-import')).toBe('dictionary-export-import');
    expect(cardShown('dictionary-export', 'essential', none, NO_USE)).toBe(false);
    expect(cardShown('dictionary-export', 'essential', new Set(['dictionary-export-import']), NO_USE)).toBe(true);
    expect(cardShown('utilisateur-import', 'essential', new Set(['utilisateurs']), NO_USE)).toBe(true);
  });

  it('nav.go vers chaque carte du registre : en Essentiel, la carte est affichée (aucune carte injoignable)', () => {
    settings.value = { interfaceView: 'essential' } as never;
    for (const c of menus.cards) {
      view.revealed.clear();
      view.revealedPages.clear();
      const target = navTarget('carte', c.id)!;
      view.reveal(target.tab, target.anchor);
      expect(view.shown(c.id), c.id).toBe(true);
      // Une carte d'une page avancée demande aussi la page.
      expect(view.pageShown(c.page), `page de ${c.id}`).toBe(true);
    }
    view.revealed.clear();
    view.revealedPages.clear();
    expect(view.pageShown('measures')).toBe(false);
    view.reveal('measures');
    expect(view.pageShown('measures')).toBe(true);
    settings.value = null;
  });

  it('le bouton « Revenir à l’essentiel » : la bascule se lit dans le réglage, sans clé c’est Avancé', () => {
    settings.value = { interfaceView: 'essential' } as never;
    expect(view.mode).toBe('essential');
    settings.value = {} as never;
    expect(view.mode).toBe('advanced');
    settings.value = null;
    expect(view.mode).toBe('advanced');
  });
});

describe('ce qui sert reste affiché en Essentiel (P4)', () => {
  const cases: [string, Partial<InUse>][] = [
    ['modes-mes-modes', { customModes: 1 }],
    ['commandes-sites', { webSearches: 1 }],
    ['commandes-extraits', { snippets: 2 }],
    ['commandes-applications', { voiceApps: 1 }],
    ['commandes-perso', { customCommands: 3 }],
    ['commandes-reformulation', { rewriteConsent: true }],
    ['utilisateurs', { users: 2 }],
    ['install-dossier-des-modeles', { extraModelsFolder: '/Users/x/.lmstudio/models' }],
    ['reglages-emplacements', { extraModelsFolder: '/Users/x/modeles' }],
  ];
  for (const [id, use] of cases) {
    it(`${id} reste affichée quand elle sert`, () => {
      expect(cardShown(id, 'essential', none, NO_USE)).toBe(false);
      const used = { ...NO_USE, ...use };
      expect(cardInUse(id, used)).toBe(true);
      expect(cardShown(id, 'essential', none, used)).toBe(true);
      expect(cardOnlyRevealed(id, 'essential', none, used)).toBe(false);
    });
  }

  it('un seul utilisateur, un dossier vide : la carte reste masquée', () => {
    expect(cardInUse('utilisateurs', { ...NO_USE, users: 1 })).toBe(false);
    expect(cardInUse('install-dossier-des-modeles', { ...NO_USE, extraModelsFolder: '  ' })).toBe(false);
  });

  it('un moteur avancé en service garde sa liste ; sans lui, elle est masquée en Essentiel', () => {
    expect(advancedEngineShown('advanced', 'llamaCpp')).toBe(true);
    expect(advancedEngineShown('essential', 'llamaCpp')).toBe(false);
    for (const engine of ['lmStudio', 'unsloth', 'ollama']) expect(advancedEngineShown('essential', engine), engine).toBe(true);
  });
});

describe('repli par défaut (P5)', () => {
  it('en Essentiel, après la configuration de départ, « Les programmes » et « Modèles recommandés » sont repliés', () => {
    for (const id of ['install-les-programmes', 'install-modeles-recommandes']) {
      expect(defaultFold(id, false, 'essential', false), `${id} avant`).toBe(false);
      expect(defaultFold(id, false, 'essential', true), `${id} après`).toBe(true);
      expect(defaultFold(id, false, 'advanced', true), `${id} en Avancé : repli de la 0.29`).toBe(false);
    }
  });

  it('en Essentiel, « Modèles installés » est repliée avant comme après la configuration', () => {
    expect(defaultFold('modeles-installes', false, 'essential', false)).toBe(true);
    expect(defaultFold('modeles-installes', false, 'essential', true)).toBe(true);
    expect(defaultFold('modeles-installes', false, 'advanced', true)).toBe(false);
  });

  it('les autres cartes gardent leur repli ; un repli déjà mémorisé n’est jamais lu ici (Card.svelte : savedFold d’abord)', () => {
    expect(defaultFold('moteurs', false, 'essential', true)).toBe(false);
    expect(defaultFold('dashboard-vitesse-clavier', true, 'essential', true)).toBe(true);
  });
});

describe('cartes verrouillées (P6)', () => {
  const ok: LockFacts = { loaded: true, setupDone: true, engineFound: true, models: 2, localCleanupUsable: true, rewriteAvailable: true, transcriptionUsable: true };
  const conditions: [string, Partial<LockFacts>][] = [
    ['install-versions-des-moteurs', { engineFound: false }],
    ['modeles-installes', { models: 0 }],
    ['banc-essai-mise-au-propre', { localCleanupUsable: false }],
    ['bench-banc-de-dictee-les-17-phrases-de-scribe', { transcriptionUsable: false }],
    ['bench-ce-passage', { transcriptionUsable: false }],
    ['commandes-reformulation', { localCleanupUsable: false }],
  ];

  it('reformulation : pas de verrou là où elle n’existe pas ; banc de dictée : après la configuration, vers l’installation', () => {
    expect(lockFor('commandes-reformulation', { ...ok, rewriteAvailable: false, localCleanupUsable: false })).toBeNull();
    expect(lockFor('bench-ce-passage', { ...ok, transcriptionUsable: false })).toMatchObject({ page: 'engines', anchor: 'install-etat-de-linstallation' });
    expect(lockFor('bench-ce-passage', { ...ok, transcriptionUsable: false, setupDone: false })).toMatchObject({ page: 'dashboard' });
  });

  it('chaque verrou : condition fausse → message et une cible qui existe ; condition vraie → carte normale', () => {
    for (const [id, bad] of conditions) {
      expect(lockFor(id, ok), `${id} déverrouillée`).toBeNull();
      const lock = lockFor(id, { ...ok, ...bad });
      expect(lock, `${id} verrouillée`).not.toBeNull();
      expect(lock!.message.length).toBeGreaterThan(0);
      expect(lock!.button.length).toBeGreaterThan(0);
      expect(menus.pages.some((p) => p.id === lock!.page), `page cible de ${id}`).toBe(true);
      if (lock!.anchor) {
        const target = navTarget('carte', lock!.anchor);
        expect(target, `carte cible de ${id}`).not.toBeNull();
        expect(target!.tab).toBe(lock!.page);
      }
    }
  });

  it('tous les verrous de LOCKABLE sont couverts, et chacun est une carte du registre', () => {
    expect(conditions.map(([id]) => id).sort()).toEqual([...LOCKABLE].sort());
    for (const id of LOCKABLE) expect(menus.cards.some((c) => c.id === id), id).toBe(true);
  });

  it('le bouton mène à l’Accueil tant que la configuration de départ n’est pas faite, sinon à la carte qui installe', () => {
    expect(lockFor('install-versions-des-moteurs', { ...ok, engineFound: false, setupDone: false })).toMatchObject({ page: 'dashboard' });
    expect(lockFor('install-versions-des-moteurs', { ...ok, engineFound: false })).toMatchObject({ page: 'engines', anchor: 'install-les-programmes' });
    expect(lockFor('modeles-installes', { ...ok, models: 0, setupDone: false })).toMatchObject({ page: 'dashboard' });
    expect(lockFor('modeles-installes', { ...ok, models: 0 })).toMatchObject({ page: 'engines', anchor: 'install-modeles-recommandes' });
  });

  it('réglages pas encore lus : aucun verrou (jamais de carte fermée par erreur)', () => {
    for (const id of LOCKABLE) expect(lockFor(id, { ...ok, loaded: false, engineFound: false, models: 0 }), id).toBeNull();
  });

  it('une carte non verrouillable n’a jamais de verrou', () => {
    expect(lockFor('moteurs', { ...ok, engineFound: false, models: 0, transcriptionUsable: false })).toBeNull();
  });
});
