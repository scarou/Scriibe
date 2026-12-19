/** Accueil, écran 2 : le bloc « Autorisations » (la logique sans écran). Les routes sont celles de `crates/cli/src/web/permissions_view.rs`. */

export type PermissionId = 'microphone' | 'input-monitoring' | 'accessibility';

export interface PermissionItem {
  id: PermissionId;
  /** `granted`, `denied`, `undetermined` (jamais demandée) ou `unknown` (le système n'a pas pu répondre). */
  state: 'granted' | 'denied' | 'undetermined' | 'unknown';
  /** Accordée après le lancement mais prise en compte seulement au démarrage : proposer « Relancer Scriibe ». */
  restart: boolean;
}

export interface PermissionsView {
  ok: true;
  items: PermissionItem[];
  restart: boolean;
  /** Linux : session Wayland (GNOME ouvre ses propres fenêtres). */
  wayland: boolean;
}

/** Relecture du contrôle, en millisecondes (cadrage § 3.3). */
export const PERMISSIONS_POLL_MS = 2000;

/**
 * Ce que le bloc montre : Mac, les trois lignes ; Windows, le micro **seulement s'il est refusé** (rien si déjà permis) ; Linux, aucune ligne
 * (l'explication de GNOME se montre à part).
 */
export function visibleItems(os: string, view: PermissionsView | null): PermissionItem[] {
  if (!view) return [];
  if (os === 'windows') return view.items.filter((i) => i.id === 'microphone' && i.state === 'denied');
  if (os === 'macos') return view.items;
  return [];
}

/** Le bloc a-t-il quelque chose à dire ? (sinon la page ne montre même pas son titre) */
export function hasContent(os: string, view: PermissionsView | null): boolean {
  if (!view) return false;
  return visibleItems(os, view).length > 0 || (os === 'linux' && view.wayland);
}

/** Toutes les lignes montrées sont accordées (Mac) : ✔ partout. */
export function allGranted(items: PermissionItem[]): boolean {
  return items.length > 0 && items.every((i) => i.state === 'granted');
}
