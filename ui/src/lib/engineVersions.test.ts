import { describe, expect, it } from 'vitest';
import {
  canReturnToDefault, installId, marks, percentOf, progressOf, releaseLine, rowActions, seconds, stateLabel, type VersionRow,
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
