/** Le suivi d'un chargement demandé à Unsloth Desktop (catalogue Unsloth, C2 tâche 3) : ce que la route `api/unsloth/progress` rend. */
export type LoadView =
  | { state: 'idle' }
  | { state: 'running'; id: string; name: string; phase: 'downloading' | 'loading' | 'unknown'; done: number; total: number }
  | { state: 'done'; id: string; name: string }
  | { state: 'failed'; id: string; name: string; error: string };

/** La ligne d'avancement : « Téléchargement : 1,2 Go sur 4,2 Go (28 %) », « Chargement… », ou « en cours… » quand Unsloth ne dit rien de lisible. */
export function loadLabel(
  run: Extract<LoadView, { state: 'running' }>,
  size: (bytes: number) => string,
  t: (text: string, vars?: Record<string, string | number>) => string,
): string {
  if (run.phase === 'downloading') {
    if (run.total <= 0) return t('Téléchargement…');
    const pct = Math.min(100, Math.floor((run.done * 100) / run.total));
    return t('Téléchargement : {done} sur {total} ({percent} %)', { done: size(run.done), total: size(run.total), percent: pct });
  }
  if (run.phase === 'loading') return t('Chargement…');
  return t('en cours…');
}
