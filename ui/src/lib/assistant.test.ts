import { describe, expect, it } from 'vitest';
import type { Status } from './api';
import { isInstalled, missing, type AssistantChain } from './assistant';
import { speechEnginesLine, transcriptionReady } from './speech';

const status = (over: Partial<Status> = {}): Status =>
  ({
    whisper: { binary: 'C:\\w\\whisper-server.exe', models: ['C:\\m\\ggml-base.bin'], chosen: '' },
    llama: { binary: null, models: [], chosen: '' },
    keys: { deepgram: false, openrouter: false },
    ...over,
  }) as Status;

const cloud: AssistantChain = {
  id: 'cloud-cleanup', title: '', detail: '', timing: '', measured: true,
  needs: ['whisper-server', 'whisper-base', 'whisper-small'], needs_key: 'openrouter', online: true,
};

describe('assistant de premier lancement', () => {
  it('reconnaît ce qui est installé', () => {
    const s = status();
    expect(isInstalled('whisper-server', s)).toBe(true);
    expect(isInstalled('whisper-base', s)).toBe(true);
    expect(isInstalled('whisper-small', s)).toBe(false);
    expect(isInstalled('llama-server', s)).toBe(false);
    expect(isInstalled('whisper-server-linux', s)).toBe(true);
    expect(isInstalled('llama-server-linux', s)).toBe(false);
    expect(isInstalled('inconnu', s)).toBe(false);
  });
  it('C15 : un modèle Whisper déjà installé tient lieu du modèle conseillé sans carte graphique', () => {
    expect(isInstalled('whisper-small-q8', status())).toBe(true);
    const none = status({ whisper: { binary: 'C:\\w\\whisper-server.exe', models: [], chosen: '' } });
    expect(isInstalled('whisper-small-q8', none)).toBe(false);
    const q8 = status({ whisper: { binary: 'C:\\w\\whisper-server.exe', models: ['C:\\m\\ggml-small-q8_0.bin'], chosen: '' } });
    expect(isInstalled('whisper-small-q8', q8)).toBe(true);
    expect(isInstalled('whisper-small', q8)).toBe(false);
    expect(isInstalled('whisper-base', q8)).toBe(false);
  });
  it('dit ce qui manque, clé comprise', () => {
    expect(missing(cloud, status())).toEqual({ items: ['whisper-small'], key: true });
    const ready = status({ keys: { deepgram: false, openrouter: true, unsloth: false } });
    expect(missing({ ...cloud, needs: ['whisper-server'] }, ready)).toEqual({ items: [], key: false });
  });
});

describe('moteurs de transcription (speech_engines)', () => {
  const engines = (over: Partial<Status> = {}) =>
    status({
      speech_engines: [
        { id: 'whisper', available: true, reason: null, local: true, models: ['C:\\m\\ggml-small.bin'], chosen: true },
        { id: 'deepgram', available: false, reason: 'Il manque la clé de ce moteur en ligne : enregistre-la dans Profil.', local: false, models: ['nova-3'], chosen: false },
      ],
      ...over,
    });
  it('lit les modèles Whisper de la liste des moteurs, pas de l’ancien champ', () => {
    const s = engines();
    expect(isInstalled('whisper-small', s)).toBe(true);
    expect(isInstalled('whisper-base', s)).toBe(false);
  });
  it('transcriptionReady suit le moteur choisi, avec l’ancienne règle sans liste', () => {
    expect(transcriptionReady(engines(), 'whisper')).toBe(true);
    const deepgramChosen = engines({ speech_engines: [{ id: 'deepgram', available: false, reason: 'x', local: false, models: [], chosen: true }] });
    expect(transcriptionReady(deepgramChosen, 'deepgram')).toBe(false);
    expect(transcriptionReady(status(), 'whisper')).toBe(true);
    expect(transcriptionReady(status(), 'deepgram')).toBe(false);
  });
  it('la ligne du rapport nomme chaque moteur, sa raison et jamais de clé', () => {
    const line = speechEnginesLine(engines());
    expect(line).toBe('Moteurs de transcription : whisper (choisi) : prêt ; deepgram : indisponible, Il manque la clé de ce moteur en ligne : enregistre-la dans Profil.\n');
    expect(speechEnginesLine(status())).toBe('');
    const page = speechEnginesLine(engines({ speech_engines: [{ id: 'whisper', available: false, reason: 'Installe-le dans {page:engines}.', local: true, models: [], chosen: true }] }));
    expect(page).not.toContain('{page:');
  });
});
