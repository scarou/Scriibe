/** Logique de l'option « Hors ligne strict » côté page (règle de fond : `crates/core/src/offline.rs`, le Rust refuse de toute façon). */

/** Adresse de cet ordinateur ? Même lecture stricte que `rewrite::is_loopback_address` : `http(s)://`, hôte `localhost`, `127.0.0.1` ou `[::1]`,
 *  port facultatif ; `127.0.0.1.exemple.org`, `localhost@exemple.org`, `?`/`#` et adresse sans `http://` sont refusés. */
export function isLocalAddress(url: string): boolean {
  const lower = url.toLowerCase();
  if (/[?#]/.test(lower)) return false;
  const rest = lower.startsWith('http://') ? lower.slice(7) : lower.startsWith('https://') ? lower.slice(8) : null;
  if (rest === null) return false;
  const authority = rest.split('/')[0];
  if (/[@\\%\s\u0000-\u001f\u007f]/.test(authority)) return false;
  let host: string;
  let port: string;
  if (authority.startsWith('[')) {
    const end = authority.indexOf(']');
    if (end < 0) return false;
    host = authority.slice(0, end + 1);
    port = authority.slice(end + 1);
  } else {
    const at = authority.indexOf(':');
    host = at < 0 ? authority : authority.slice(0, at);
    port = at < 0 ? '' : authority.slice(at);
  }
  const portOk = port === '' || (port.startsWith(':') && /^\d{1,5}$/.test(port.slice(1)));
  return portOk && ['127.0.0.1', 'localhost', '[::1]'].includes(host);
}

export interface OfflineView {
  /** Les choix en ligne (moteur de transcription en ligne, OpenRouter) sont grisés. */
  disableOnlineTranscription: boolean;
  disableOpenRouter: boolean;
  /** Le moteur déjà choisi sera refusé à la prochaine dictée (à signaler). */
  transcriptionRefused: boolean;
  cleanupRefused: boolean;
  /** LM Studio ou Ollama choisi à une adresse qui n'est pas celle de cet ordinateur. */
  remoteAddress: boolean;
}

/** Ce que la page montre selon l'option, le moteur de transcription, celui de mise au propre et l'adresse du serveur local choisi. */
export function offlineView(strict: boolean, transcriptionLocal: boolean, cleanup: string, localAddress: string | null): OfflineView {
  return {
    disableOnlineTranscription: strict,
    disableOpenRouter: strict,
    transcriptionRefused: strict && !transcriptionLocal,
    cleanupRefused: strict && cleanup === 'openRouter',
    remoteAddress: strict && localAddress !== null && !isLocalAddress(localAddress),
  };
}

/** Les moteurs de mise au propre rangés pour le sélecteur (C2, R1) : ceux qu'on voit d'abord, puis le groupe « Avancé » (LM Studio,
 *  Unsloth Desktop, Ollama : une autre appli à installer et régler à part). La liste des avancés vient de Rust (`advanced_engines`) ; à
 *  défaut (état pas encore chargé), les trois connus. */
export const MAIN_ENGINES = ['none', 'llamaCpp', 'openRouter'] as const;
export const DEFAULT_ADVANCED_ENGINES = ['lmStudio', 'unsloth', 'ollama'];

export function engineGroups(advanced: string[] | undefined): { main: string[]; advanced: string[] } {
  const adv = advanced && advanced.length ? advanced : DEFAULT_ADVANCED_ENGINES;
  return { main: [...MAIN_ENGINES], advanced: [...adv] };
}

/** Le modèle ou le programme se télécharge-t-il ? Jamais en hors ligne strict : la page n'envoie alors aucune requête (le Rust refuse aussi). */
export function mayGoOnline(strict: boolean): boolean {
  return !strict;
}

export interface CardLine {
  /** Le modèle en service, ou `null` si aucun n'est choisi ; `others` : combien d'autres sont installés (« et N autres »). */
  name: string | null;
  size: number | null;
  others: number;
}

/** La ligne d'un modèle de la carte « État de l'installation » : celui en service, plus le nombre des autres. */
export function cardLine(current: string | undefined, others: number | undefined, size: number | null = null): CardLine {
  return { name: current ? current : null, size: current ? size : null, others: current ? (others ?? 0) : 0 };
}
