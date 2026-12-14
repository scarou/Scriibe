import { beforeAll, describe, expect, it } from 'vitest';
import type { EngineFound } from './api';
import { engineVersionLine } from './engineVersion';
import { clearPacks, setPack, translate } from './i18n';

// Les packs livrés, lus tels quels : la ligne se dit dans les trois langues.
const packFiles = import.meta.glob('../../../langues/*/interface.json', { import: 'default', eager: true }) as Record<string, Record<string, string>>;
const pack = (code: string) => Object.entries(packFiles).find(([file]) => file.includes(`/${code}/`))![1];

const managed = (extra: Partial<EngineFound>): EngineFound => ({ path: '/e/llama-server', origin: 'managed', version: 'b12864', variant: 'metal', ...extra });

beforeAll(() => {
  clearPacks();
  setPack('en', pack('en'));
  setPack('es', pack('es'));
});

describe('ligne de version des cartes Whisper et llama.cpp', () => {
  const fr = (text: string, vars?: Record<string, string | number>) => translate(text, 'fr', vars);
  const en = (text: string, vars?: Record<string, string | number>) => translate(text, 'en', vars);
  const es = (text: string, vars?: Record<string, string | number>) => translate(text, 'es', vars);

  it('dit la version par défaut, sa variante et qui la gère', () => {
    const e = managed({ label: 'b12864', role: 'default' });
    expect(engineVersionLine(e, fr)).toBe('Version : b12864 · par défaut · Metal · géré par Scriibe');
    expect(engineVersionLine(e, en)).toBe('Version: b12864 · default · Metal · managed by Scriibe');
    expect(engineVersionLine(e, es)).toBe('Versión: b12864 · predeterminada · Metal · gestionado por Scriibe');
  });

  it('montre le libellé d’une version du catalogue, ou la recommandée', () => {
    expect(engineVersionLine(managed({ version: 'b12977', label: 'b12977 (v1.1.1)', role: 'catalogue' }), fr)).toBe('Version : b12977 (v1.1.1) · Metal · géré par Scriibe');
    expect(engineVersionLine(managed({ label: 'b12864', role: 'recommended', variant: 'cuda' }), en)).toBe('Version: b12864 · recommended · CUDA · managed by Scriibe');
  });

  it('retombe sur la version brute quand elle n’est plus au catalogue', () => {
    expect(engineVersionLine(managed({ label: null, role: null, variant: null }), fr)).toBe('Version : b12864 · géré par Scriibe');
  });

  it('dit qu’un moteur du système n’est pas vérifié par Scriibe, dans les trois langues', () => {
    const system: EngineFound = { path: '/opt/homebrew/bin/llama-server', origin: 'system', version: null, variant: null };
    expect(engineVersionLine(system, fr)).toBe('Moteur du système, version non vérifiée par Scriibe');
    expect(engineVersionLine(system, en)).toBe('System engine, version not verified by Scriibe');
    expect(engineVersionLine(system, es)).toBe('Motor del sistema, versión no verificada por Scriibe');
  });

  it('ne dit rien sans moteur, ni pour un moteur géré sans version connue', () => {
    expect(engineVersionLine(null, fr)).toBe('');
    expect(engineVersionLine(undefined, fr)).toBe('');
    expect(engineVersionLine(managed({ version: null, variant: null }), fr)).toBe('');
  });

  it('dit qu’un moteur rangé avant les moteurs gérés a une version inconnue', () => {
    expect(engineVersionLine({ path: '/a/llama-server', origin: 'app', version: null, variant: null }, en)).toBe('Stored by Scriibe before managed engines, version unknown');
  });
});
