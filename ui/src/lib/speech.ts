import type { SpeechEngineStatus, Status } from './api';
import { resolveTokens } from './menus';

/** Le moteur de transcription choisi d'après `api/status` (`speech_engines`), ou `undefined` si le serveur ne donne pas la liste. */
export function chosenSpeechEngine(s: Status): SpeechEngineStatus | undefined {
  return s.speech_engines?.find((e) => e.chosen);
}

/**
 * La transcription peut-elle servir maintenant ? Le moteur choisi dit lui-même s'il est disponible (programme et modèle, clé, hors ligne
 * strict) ; sans liste (serveur plus ancien), l'ancienne règle : clé Deepgram, ou programme et modèle Whisper.
 */
export function transcriptionReady(s: Status, engine: 'whisper' | 'deepgram'): boolean {
  const chosen = chosenSpeechEngine(s);
  if (chosen) return chosen.available;
  return engine === 'deepgram' ? !!s.keys.deepgram : !!s.whisper.binary && s.whisper.models.length > 0;
}

/** Une ligne par moteur pour le rapport d'erreur : choisi ou non, prêt ou la raison (en français, jetons de page résolus). Jamais de clé. */
export function speechEnginesLine(s: Status): string {
  const list = s.speech_engines;
  if (!list?.length) return '';
  const parts = list.map((e) => `${e.id}${e.chosen ? ' (choisi)' : ''} : ${e.available ? 'prêt' : 'indisponible, ' + resolveTokens(e.reason ?? 'raison inconnue')}`);
  return `Moteurs de transcription : ${parts.join(' ; ')}\n`;
}
