import { describe, expect, it } from 'vitest';
import type { Status } from './api';
import { speechEngineList, speechEngineName, transcriptionLocal } from './speech';

const status = (over: Partial<Status> = {}): Status =>
  ({
    whisper: { binary: 'C:\\w\\whisper-server.exe', models: ['C:\\m\\ggml-base.bin'], chosen: '' },
    llama: { binary: null, models: [], chosen: '' },
    keys: { deepgram: false, openrouter: false, unsloth: false },
    ...over,
  }) as Status;

describe('moteurs de transcription de la carte', () => {
  it('prend la liste du serveur telle quelle', () => {
    const list = [
      { id: 'whisper' as const, available: false, reason: 'Il manque un modèle de transcription : installe-en un dans {page:engines}.', local: true, models: [], chosen: true },
      { id: 'deepgram' as const, available: true, reason: null, local: false, models: ['nova-3'], chosen: false },
    ];
    expect(speechEngineList(status({ speech_engines: list }), 'whisper')).toBe(list);
  });
  it('sans liste (serveur plus ancien), les deux moteurs connus avec l’ancienne règle', () => {
    const list = speechEngineList(status(), 'deepgram');
    expect(list.map((e) => [e.id, e.available, e.local, e.chosen])).toEqual([
      ['whisper', true, true, false],
      ['deepgram', false, false, true],
    ]);
  });
  it('dit si la voix reste sur l’ordinateur d’après le moteur choisi', () => {
    const list = speechEngineList(status(), 'deepgram');
    expect(transcriptionLocal(list, 'whisper')).toBe(true);
    expect(transcriptionLocal(list, 'deepgram')).toBe(false);
    expect(transcriptionLocal([], 'whisper')).toBe(true);
    expect(transcriptionLocal([], 'autre')).toBe(false);
  });
  it('nomme les moteurs sans les traduire', () => {
    expect(speechEngineName('whisper')).toBe('Whisper');
    expect(speechEngineName('deepgram')).toBe('Deepgram');
    expect(speechEngineName('inconnu')).toBe('inconnu');
  });
});

describe('la carte « Transcription et mise au propre »', () => {
  const sources = import.meta.glob('../tabs/Settings.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
  it('liste les moteurs de la réponse du serveur au lieu de deux options écrites en dur', () => {
    const card = Object.values(sources)[0];
    expect(card).toContain('{#each engines as e (e.id)}');
    expect(card).not.toContain('<option value="deepgram"');
    expect(card).toContain('data-testid="online-voice"');
    expect(card).toContain('speechEngineName(v.transcriptionEngine)');
  });
});
