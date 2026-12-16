import { describe, expect, it } from 'vitest';
import { DEFAULT_ADVANCED_ENGINES, cardLine, engineGroups, isLocalAddress, mayGoOnline, offlineView } from './offline';

describe('hors ligne strict : adresses (même lecture que le Rust, D6)', () => {
  it('permet cet ordinateur, refuse tout le reste', () => {
    for (const ok of ['http://localhost:1234', 'http://127.0.0.1:11434', 'https://localhost', 'http://[::1]:1234', 'HTTP://LOCALHOST:1234/v1']) {
      expect(isLocalAddress(ok), ok).toBe(true);
    }
    for (const bad of [
      'http://192.168.1.20:1234',
      'http://exemple.org',
      'http://127.0.0.1.exemple.org',
      'http://localhost@exemple.org',
      'http://127.0.0.2',
      'http://[0:0:0:0:0:0:0:1]',
      'localhost:1234',
      '127.0.0.1',
      '',
      'http://localhost:abc',
      'http://localhost?x=1',
    ]) {
      expect(isLocalAddress(bad), bad).toBe(false);
    }
  });
});

describe('hors ligne strict : ce que la page grise ou signale', () => {
  it('option décochée : rien n’est grisé ni signalé', () => {
    const v = offlineView(false, 'deepgram', 'openRouter', 'http://exemple.org');
    expect(v).toEqual({
      disableDeepgram: false,
      disableOpenRouter: false,
      transcriptionRefused: false,
      cleanupRefused: false,
      remoteAddress: false,
    });
  });

  it('option cochée : Deepgram et OpenRouter grisés ; le moteur déjà choisi est signalé', () => {
    const local = offlineView(true, 'whisper', 'lmStudio', 'http://localhost:1234');
    expect(local).toEqual({
      disableDeepgram: true,
      disableOpenRouter: true,
      transcriptionRefused: false,
      cleanupRefused: false,
      remoteAddress: false,
    });
    const online = offlineView(true, 'deepgram', 'openRouter', null);
    expect(online.transcriptionRefused).toBe(true);
    expect(online.cleanupRefused).toBe(true);
    expect(online.remoteAddress).toBe(false);
  });

  it('option cochée : LM Studio ou Ollama à une adresse non locale est signalé', () => {
    expect(offlineView(true, 'whisper', 'ollama', 'http://192.168.1.20:11434').remoteAddress).toBe(true);
    expect(offlineView(true, 'whisper', 'ollama', 'http://127.0.0.1:11434').remoteAddress).toBe(false);
    expect(offlineView(true, 'whisper', 'llamaCpp', null).remoteAddress).toBe(false);
  });
});

describe('C2 : moteurs avancés et hors ligne strict sans téléchargement', () => {
  it('range LM Studio, Unsloth Desktop et Ollama dans le groupe avancé, le reste en tête', () => {
    const g = engineGroups(['lmStudio', 'unsloth', 'ollama']);
    expect(g.main).toEqual(['none', 'llamaCpp', 'openRouter']);
    expect(g.advanced).toEqual(['lmStudio', 'unsloth', 'ollama']);
    expect(engineGroups(undefined).advanced).toEqual(DEFAULT_ADVANCED_ENGINES);
    expect(g.main.some((id) => g.advanced.includes(id))).toBe(false);
  });

  it('aucun téléchargement n’est permis en hors ligne strict', () => {
    expect(mayGoOnline(true)).toBe(false);
    expect(mayGoOnline(false)).toBe(true);
  });

  it('la carte d’état : le modèle en service puis « et N autres », jamais la liste', () => {
    expect(cardLine('a.gguf', 2, 100)).toEqual({ name: 'a.gguf', size: 100, others: 2 });
    expect(cardLine('', 3)).toEqual({ name: null, size: null, others: 0 });
    expect(cardLine(undefined, undefined)).toEqual({ name: null, size: null, others: 0 });
  });
});
