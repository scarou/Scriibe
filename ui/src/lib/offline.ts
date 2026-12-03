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
  /** Les choix en ligne (Deepgram, OpenRouter) sont grisés. */
  disableDeepgram: boolean;
  disableOpenRouter: boolean;
  /** Le moteur déjà choisi sera refusé à la prochaine dictée (à signaler). */
  transcriptionRefused: boolean;
  cleanupRefused: boolean;
  /** LM Studio ou Ollama choisi à une adresse qui n'est pas celle de cet ordinateur. */
  remoteAddress: boolean;
}

/** Ce que la page montre selon l'option, le moteur de transcription, celui de mise au propre et l'adresse du serveur local choisi. */
export function offlineView(strict: boolean, transcription: string, cleanup: string, localAddress: string | null): OfflineView {
  return {
    disableDeepgram: strict,
    disableOpenRouter: strict,
    transcriptionRefused: strict && transcription === 'deepgram',
    cleanupRefused: strict && cleanup === 'openRouter',
    remoteAddress: strict && localAddress !== null && !isLocalAddress(localAddress),
  };
}
