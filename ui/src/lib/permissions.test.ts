import { describe, expect, it } from 'vitest';
import { allGranted, hasContent, visibleItems, type PermissionItem, type PermissionsView } from './permissions';

const item = (id: PermissionItem['id'], state: PermissionItem['state'], restart = false): PermissionItem => ({ id, state, restart });
const view = (items: PermissionItem[], wayland = false): PermissionsView => ({ ok: true, items, restart: items.some((i) => i.restart), wayland });

describe('bloc « Autorisations » de l’accueil', () => {
  it('Mac : les trois lignes, quel que soit leur état', () => {
    const v = view([item('microphone', 'granted'), item('input-monitoring', 'denied'), item('accessibility', 'undetermined')]);
    expect(visibleItems('macos', v).map((i) => i.id)).toEqual(['microphone', 'input-monitoring', 'accessibility']);
    expect(hasContent('macos', v)).toBe(true);
  });

  it('Windows : rien si le micro est permis ou jamais décidé, le bouton seulement s’il est refusé', () => {
    for (const state of ['granted', 'undetermined', 'unknown'] as const) {
      expect(visibleItems('windows', view([item('microphone', state)]))).toEqual([]);
      expect(hasContent('windows', view([item('microphone', state)]))).toBe(false);
    }
    expect(visibleItems('windows', view([item('microphone', 'denied')])).map((i) => i.id)).toEqual(['microphone']);
  });

  it('Linux : l’explication de GNOME seulement sous Wayland, jamais de ligne', () => {
    expect(visibleItems('linux', view([], true))).toEqual([]);
    expect(hasContent('linux', view([], true))).toBe(true);
    expect(hasContent('linux', view([], false))).toBe(false);
  });

  it('avant la première lecture, rien n’est montré', () => {
    expect(visibleItems('macos', null)).toEqual([]);
    expect(hasContent('macos', null)).toBe(false);
  });

  it('✔ partout seulement quand toutes les lignes sont accordées', () => {
    expect(allGranted([item('microphone', 'granted'), item('accessibility', 'granted')])).toBe(true);
    expect(allGranted([item('microphone', 'granted'), item('accessibility', 'unknown')])).toBe(false);
    expect(allGranted([])).toBe(false);
  });
});
