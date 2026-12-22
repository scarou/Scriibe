import { t } from './i18n.svelte';

/** Libellé de la case « mode actif à côté de l'icône » ; `null` : pas de case (Windows n'écrit pas de texte à côté de l'icône). */
export function modeBesideIconLabel(os: string): string | null {
  if (os === 'macos') return t('Écrire le mode actif à côté de l’icône de la barre des menus');
  if (os === 'linux') return t('Écrire le mode actif à côté de l’icône de la barre du haut');
  return null;
}
