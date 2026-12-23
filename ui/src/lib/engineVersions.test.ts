import { describe, expect, it } from 'vitest';
import app from '../App.svelte?raw';
import card from '../components/EngineVersions.svelte?raw';
import {
  canReturnToDefault, engineBusyMessage, installId, marks, percentOf, progressOf, releaseLine, rowActions, rowShown, seconds, stateLabel, uninstallMessage, uninstallState, type VersionRow,
} from './engineVersions';

const t = (text: string, vars?: Record<string, string | number>) => text.replace(/\{(\w+)\}/g, (_, k) => String(vars?.[k] ?? ''));
const fmt = (n: number) => String(n).replace('.', ',');

const row = (over: Partial<VersionRow>): VersionRow => ({
  version: 'b12977', label: 'b12977 (v1.1.1)', default: false, recommended: false, state: 'to-download', chosen: false, program: 'llama-server-mac',
  variant: 'metal', ...over,
});

describe('versions des moteurs : actions', () => {
  it('une version à télécharger s’installe seulement, une installée ou précédente se teste et se met en service, celle en service ne fait rien', () => {
    expect(rowActions(row({ state: 'to-download' }))).toEqual({ install: true, putInService: false, test: false, reinstall: false });
    expect(rowActions(row({ state: 'installed' }))).toEqual({ install: false, putInService: true, test: true, reinstall: false });
    expect(rowActions(row({ state: 'previous' }))).toEqual({ install: false, putInService: true, test: true, reinstall: false });
    expect(rowActions(row({ state: 'damaged' }))).toEqual({ install: false, putInService: false, test: false, reinstall: true });
    expect(rowActions(row({ state: 'in-service' }))).toEqual({ install: false, putInService: false, test: false, reinstall: false });
  });

  it('sans bouton de programme pour ce système, rien ne s’installe ni ne se met en service (mais une version prête se teste)', () => {
    expect(rowActions(row({ state: 'to-download', program: null })).install).toBe(false);
    expect(rowActions(row({ state: 'installed', program: null }))).toEqual({ install: false, putInService: false, test: true, reinstall: false });
  });

  it('« Revenir à la version par défaut » seulement quand une autre version est en service', () => {
    const rows = [row({ default: true, state: 'installed', version: 'b1' }), row({ state: 'in-service', version: 'b2' })];
    expect(canReturnToDefault(rows)).toBe(true);
    expect(canReturnToDefault([row({ default: true, state: 'in-service' }), row({ state: 'installed' })])).toBe(false);
    expect(canReturnToDefault([row({ default: true, state: 'installed' })])).toBe(false);
  });

  it('l’identifiant d’installation dit si la version est installée à côté ou mise en service', () => {
    expect(installId(row({}), true)).toBe('llama-server-mac@b12977#a-cote');
    expect(installId(row({}), false)).toBe('llama-server-mac@b12977');
    const progress = { 'llama-server-mac@b12977#a-cote': { state: 'running' as const, done: 1, total: 2 } };
    expect(progressOf(progress, row({}))?.state).toBe('running');
    expect(progressOf(undefined, row({}))).toBeUndefined();
  });

  it('les états et les repères sont lisibles', () => {
    expect(stateLabel(row({ state: 'in-service' }), t)).toBe('en service');
    expect(stateLabel(row({ state: 'damaged' }), t)).toBe('en service, refusée : à réinstaller');
    expect(stateLabel(row({ state: 'previous' }), t)).toBe('précédente, gardée');
    expect(marks(row({ default: true }), t)).toEqual(['par défaut']);
    expect(marks(row({ default: true, recommended: true, chosen: true }), t)).toEqual(['recommandée', 'choisie']);
  });
});

describe('versions des moteurs : mesures et veille', () => {
  it('formate durées et parts sans inventer de valeur', () => {
    expect(seconds(1234, fmt)).toBe('1,2 s');
    expect(seconds(null, fmt)).toBe('—');
    expect(percentOf(0.666)).toBe('67 %');
    expect(percentOf(undefined)).toBe('—');
  });

  it('la ligne de la veille donne l’étiquette, la build liée, la date et l’écart de builds', () => {
    const when = (iso: string) => iso.slice(0, 10);
    const seen = {
      stable: { tag: 'v1.1.1', published: '2026-12-01T10:00:00Z', url: 'https://github.com/x', build: 'b12977' },
      latest: { tag: 'b13267', published: '2026-12-12T08:00:00Z', url: 'https://github.com/y' },
      builds_since: 403,
      reference: 'b12864',
    };
    expect(releaseLine('stable', seen, when, t)).toBe('v1.1.1 = b12977 (2026-12-01)');
    expect(releaseLine('latest', seen, when, t)).toBe('b13267 (2026-12-12) · 403 builds depuis b12864');
    expect(releaseLine('stable', { stable: { ...seen.stable, build: null }, latest: null }, when, t)).toContain('= ?');
    expect(releaseLine('latest', undefined, when, t)).toBe('—');
  });
});

describe('versions des moteurs : alerte « Ne dicte pas »', () => {
  it('l’alerte suit l’état du serveur : un test, un essai de version, ou rien', () => {
    expect(engineBusyMessage('test', t)).toBe('Ne dicte pas pendant le test, cela l’interrompt.');
    expect(engineBusyMessage('trial', t)).toBe('Ne dicte pas pendant l’essai de la version, cela le perturbe.');
    expect(engineBusyMessage(null, t)).toBeNull();
    expect(engineBusyMessage(undefined, t)).toBeNull();
  });

  it('l’alerte est dans la page (tous les onglets), annoncée avant le test, sans bloquer la dictée ni l’enregistrement', () => {
    expect(app).toContain("engineBusyMessage(status.activity?.engine_busy, t)");
    expect(app.indexOf('data-testid="engine-busy"')).toBeGreaterThan(0);
    expect(app.indexOf('data-testid="engine-busy"')).toBeLessThan(app.indexOf('{#each status.value?.config_problems'));
    expect(card).toContain('data-testid="test-warning"');
    // Le bouton « Enregistrer » ne dépend pas de l'alerte : seul un test en cours (running) le grise, comme avant.
    expect(card).toContain("disabled={recording !== null || !!running}>{test?.recorded[i]");
  });
});

describe('versions des moteurs : désinstaller', () => {
  it('le bouton n’existe que pour une version installée ou précédente, grisé si la mise à jour de Scriibe l’a mise de côté', () => {
    expect(uninstallState(row({ state: 'installed' }))).toBe('allowed');
    expect(uninstallState(row({ state: 'previous' }))).toBe('allowed');
    expect(uninstallState(row({ state: 'installed', setAside: true }))).toBe('set-aside');
    expect(uninstallState(row({ state: 'previous', setAside: true }))).toBe('set-aside');
    expect(uninstallState(row({ state: 'in-service' }))).toBe('none');
    expect(uninstallState(row({ state: 'damaged' }))).toBe('none');
    expect(uninstallState(row({ state: 'to-download' }))).toBe('none');
  });

  it('la confirmation dit la version, la place libérée et « suppression définitive »', () => {
    const text = uninstallMessage('llama.cpp', 'b12977', '38 Mo', false, t);
    expect(text).toContain('Désinstaller llama.cpp b12977 ?');
    expect(text).toContain('Place libérée : 38 Mo');
    expect(text).toContain('Suppression définitive');
    expect(text).not.toContain('Revenir');
  });

  it('pour la version précédente, la confirmation ajoute la fin de « Revenir » et du retour automatique', () => {
    const text = uninstallMessage('llama.cpp', 'b12977', '38 Mo', true, t);
    expect(text).toContain('« Revenir » et le retour automatique en cas de panne ne seront plus possibles');
  });
});

describe('versions des moteurs : lignes montrées', () => {
  const upstream = row({ version: 'b13673', label: 'b13673', unverified: true });

  it('une version non vérifiée absente de l’ordinateur n’a pas de ligne ; une version du catalogue garde la sienne', () => {
    expect(rowShown({}, upstream)).toBe(false);
    expect(rowShown(undefined, upstream)).toBe(false);
    expect(rowShown({}, row({ state: 'to-download' }))).toBe(true);
  });

  it('une version non vérifiée présente sur l’ordinateur garde sa ligne', () => {
    for (const state of ['in-service', 'damaged', 'previous', 'installed'] as const) expect(rowShown({}, { ...upstream, state })).toBe(true);
  });

  it('pendant le téléchargement ou après un échec, la ligne se montre (avancement, erreur, nouvel essai)', () => {
    expect(rowShown({ [installId(upstream, true)]: { state: 'running' } }, upstream)).toBe(true);
    expect(rowShown({ [installId(upstream, false)]: { state: 'failed' } }, upstream)).toBe(true);
    expect(rowShown({ [installId(upstream, true)]: { state: 'done' } }, upstream)).toBe(false);
  });

  it('la carte applique ce filtre', () => {
    expect(card).toContain('rowShown(progress, r)');
  });
});
