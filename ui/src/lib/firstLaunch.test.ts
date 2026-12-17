import { describe, expect, it } from 'vitest';
import { installPhase, itemPercent, receivedDictation, totalPercent, trialActions, type InstallState, type Plan, type PlanItem } from './firstLaunch';

const item = (id: string, size: number, present = false): PlanItem => ({ id, label: id, kind: 'model', name: id, size, source: 'GitHub', present, verified: true });
const plan = (items: PlanItem[]): Plan => ({ ok: true, chain: 'mac-apple', items, total: 0, to_install: 0, all_verified: true });
const state = (items: InstallState['items'], busy = true): InstallState => ({ items, busy });

describe('accueil : avancement de l’installation', () => {
  const p = plan([item('a', 100), item('b', 300), item('c', 500, true)]);

  it('compte un élément déjà présent pour fini, sans le mettre dans la barre totale', () => {
    expect(itemPercent(p.items[2], undefined)).toBe(100);
    expect(totalPercent(p, null)).toBe(0);
    expect(totalPercent(plan([item('c', 500, true)]), null)).toBe(100);
  });

  it('mesure chaque barre et la barre totale en octets', () => {
    const s = state({ a: { state: 'done' }, b: { state: 'running', done: 100, total: 300 } });
    expect(itemPercent(p.items[1], s.items.b)).toBe(33);
    expect(totalPercent(p, s)).toBe(50);
  });

  it('ne dépasse jamais 100', () => {
    expect(itemPercent(p.items[0], { state: 'running', done: 900, total: 100 })).toBe(100);
    expect(totalPercent(p, state({ a: { state: 'running', done: 900, total: 100 }, b: { state: 'done' } }))).toBe(100);
  });

  it('distingue fini, en cours et échoué', () => {
    expect(installPhase(p, state({ a: { state: 'done' }, b: { state: 'done' } }, false))).toBe('done');
    expect(installPhase(p, state({ a: { state: 'done' }, b: { state: 'running', done: 1, total: 3 } }))).toBe('running');
    expect(installPhase(p, state({ a: { state: 'done' }, b: { state: 'failed', error: 'x' } }, false))).toBe('failed');
    expect(installPhase(p, state({ a: { state: 'failed' }, b: { state: 'running' } }))).toBe('running');
  });
});

describe('accueil : zone d’essai (P10)', () => {
  it('« Terminer » seulement après une dictée reçue, « Passer » toujours', () => {
    expect(trialActions(false)).toEqual({ finish: false, skip: true });
    expect(trialActions(true)).toEqual({ finish: true, skip: true });
  });

  it('reconnaît une dictée nouvelle, jamais une commande ni une dictée déjà dans l’historique', () => {
    const before = new Set(['old']);
    expect(receivedDictation([{ id: 'old' }], before)).toBeNull();
    expect(receivedDictation([{ id: 'cmd', command: 'x' }, { id: 'old' }], before)).toBeNull();
    expect(receivedDictation([{ id: 'new' }, { id: 'old' }], before)?.id).toBe('new');
  });
});
