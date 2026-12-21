/** Accueil du premier lancement (écrans 1 à 3) : la logique sans écran, testée à part. Les routes sont celles de `crates/cli/src/web/first_launch.rs`. */

/** Un élément de la liste « Tout installer » (réponse de `api/premier-lancement/plan`). */
export interface PlanItem {
  id: string;
  /** Le libellé du catalogue (français : à passer par `t`). */
  label: string;
  kind: string;
  name: string;
  size: number;
  /** « GitHub » ou « Hugging Face ». */
  source: string;
  /** Déjà sur l'ordinateur : rien à télécharger. */
  present: boolean;
  verified: boolean;
}

export interface Plan {
  ok: true;
  chain: string;
  items: PlanItem[];
  total: number;
  to_install: number;
  all_verified: boolean;
}

/** L'état d'un élément (`api/premier-lancement/etat`). */
export interface ItemState {
  state: 'idle' | 'queued' | 'running' | 'done' | 'failed';
  done?: number;
  total?: number;
  error?: string;
}

export interface InstallState {
  items: Record<string, ItemState>;
  busy: boolean;
}

/** Part d'un élément déjà reçue, en octets (un élément fini compte pour sa taille entière). */
export function receivedBytes(item: PlanItem, st: ItemState | undefined): number {
  if (item.present || st?.state === 'done') return item.size;
  if (st?.state === 'running') return Math.min(item.size, st.done ?? 0);
  return 0;
}

/** Avancement de chaque ligne, 0 à 100. */
export function itemPercent(item: PlanItem, st: ItemState | undefined): number {
  if (item.present || st?.state === 'done') return 100;
  if (st?.state === 'running') {
    const total = st.total && st.total > 0 ? st.total : item.size;
    return total > 0 ? Math.min(100, Math.round(((st.done ?? 0) / total) * 100)) : 0;
  }
  return 0;
}

/** Avancement de la barre totale, 0 à 100, sur ce qu'il reste à installer. */
export function totalPercent(plan: Plan, state: InstallState | null): number {
  const todo = plan.items.filter((i) => !i.present);
  const size = todo.reduce((n, i) => n + i.size, 0);
  if (size <= 0) return 100;
  const got = todo.reduce((n, i) => n + receivedBytes(i, state?.items[i.id]), 0);
  return Math.min(100, Math.round((got / size) * 100));
}

/** Où en est l'installation : tout est là, en cours, ou au moins un élément a échoué (les autres continuent, `start_sequence`). */
export type InstallPhase = 'done' | 'running' | 'failed';

export function installPhase(plan: Plan, state: InstallState | null): InstallPhase {
  const todo = plan.items.filter((i) => !i.present);
  const states = todo.map((i) => state?.items[i.id]?.state);
  if (states.every((s) => s === 'done')) return 'done';
  if (state?.busy) return 'running';
  return states.includes('failed') ? 'failed' : 'running';
}

/** Une dictée est « reçue » quand l'historique contient une dictée (hors commande) qui n'y était pas à l'ouverture de l'écran d'essai. */
export function receivedDictation(history: { id: string; command?: unknown }[], before: ReadonlySet<string>): { id: string } | null {
  return history.find((d) => !d.command && !before.has(d.id)) ?? null;
}

/** Délai (ms) avant de dire la cause probable d'un essai sans résultat. */
export const TRIAL_HINT_AFTER_MS = 60_000;

export type GoFurtherId = 'modes' | 'dictionary' | 'display';

/** Les trois pages de l'encart « Pour aller plus loin » (Accueil, après « Terminer ») : la page et la carte que chaque bouton ouvre. */
export const GO_FURTHER: { id: GoFurtherId; tab: 'style' | 'dictionary' | 'appearance'; anchor?: string }[] = [
  { id: 'modes', tab: 'style' },
  { id: 'dictionary', tab: 'dictionary', anchor: 'dictionary-mots-a-ecrire-exactement' },
  { id: 'display', tab: 'appearance', anchor: 'affichage' },
];

/** « Terminer » n'apparaît qu'après une dictée reçue ; « Passer l'essai » reste toujours possible (P10). */
export function trialActions(received: boolean): { finish: boolean; skip: boolean } {
  return { finish: received, skip: true };
}
