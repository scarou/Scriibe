import { t } from './i18n.svelte';

/**
 * Où va le fichier d'un export. Mac et Windows : une boîte « Enregistrer sous ». Linux : la boîte du bureau (portail FileChooser) ; sans
 * portail, le dossier Documents (ou personnel), et la page affiche alors l'emplacement réel (« Enregistré : … »). La page ne sait pas à
 * l'avance si le portail répond : le texte dit la boîte d'abord, puis le repli. Il ne parle que du système en cours.
 */
export function exportWhere(os: string): string {
  return os === 'linux'
    ? t('Une boîte te demande où l’enregistrer ; si ton bureau n’en offre pas, le fichier est placé dans le dossier Documents (ou ton dossier personnel) et son emplacement est affiché.')
    : t('Une boîte te demande où l’enregistrer.');
}
