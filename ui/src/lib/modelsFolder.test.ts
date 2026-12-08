import { describe, expect, it } from 'vitest';
import type { ExtraFolder, ExtraModel } from './api';
import { summarize } from './modelsFolder';

const m = (name: string, fit: string): ExtraModel => ({ name, path: `/lms/${name}`, size: 1, kind: 'llama', used: false, dataless: false, split: false, fit, readOnly: true });
const folder = (status: string, models: ExtraModel[] = [], ignored = 0): ExtraFolder => ({ path: '/lms', status, ignored, models });

describe('carte « Dossier des modèles »', () => {
  it('compte les modèles trouvés et ceux adaptés à Scriibe', () => {
    const s = summarize(folder('ready', [m('a.gguf', 'tried'), m('b.gguf', 'fits'), m('c.gguf', 'too-big')], 34));
    expect(s).toMatchObject({ count: 3, adapted: 2, ignored: 34, problem: false });
    expect(s.message).toContain('{adapted}');
  });

  it('dit chaque problème du dossier, sans en faire un pour « aucun » ni « vide »', () => {
    expect(summarize(folder('not-set')).problem).toBe(false);
    expect(summarize(folder('empty')).problem).toBe(false);
    for (const status of ['missing', 'not-a-folder', 'denied', 'slow', 'too-big', 'inside-scriibe']) {
      const s = summarize(folder(status));
      expect(s.problem, status).toBe(true);
      expect(s.message.length, status).toBeGreaterThan(10);
    }
    expect(summarize(folder('denied')).message).toContain('droits');
    expect(summarize(folder('inside-scriibe')).message).toContain('déjà le dossier de Scriibe');
  });

  it('un état inconnu (version plus récente du serveur) se lit comme « introuvable »', () => {
    expect(summarize(folder('autre')).message).toBe(summarize(folder('missing')).message);
  });
});
