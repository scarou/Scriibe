/** La carte « Dossier des modèles » (Installation) : le message d'état du dossier choisi et le compte de ses modèles. */

import type { ExtraFolder } from './api';
import { tx } from './i18n';

/** Le message de chaque état du dossier choisi (code venu du Rust, `library::FolderStatus`). `ready` se compte à part. */
const MESSAGES: Record<string, string> = {
  'not-set': tx('Aucun dossier choisi : Scriibe utilise seulement les modèles de son dossier.'),
  empty: tx('Aucun modèle trouvé dans ce dossier.'),
  missing: tx('Dossier introuvable (renommé, supprimé ou disque débranché) : seuls les modèles de Scriibe servent. Le réglage est gardé : tout revient quand le dossier revient.'),
  'not-a-folder': tx('Ce n’est pas un dossier.'),
  denied: tx('Scriibe ne peut pas lire ce dossier (droits).'),
  slow: tx('Dossier lent ou injoignable : seuls les modèles de Scriibe servent pour l’instant.'),
  'too-big': tx('Dossier trop grand : choisis le dossier des modèles lui-même, pas tout le disque ni ton dossier personnel.'),
  'inside-scriibe': tx('C’est déjà le dossier de Scriibe : choisis un autre dossier, ou « Aucun ».'),
};

/** Sur Mac, un refus de lecture vient souvent de la protection des dossiers : où le lever. */
export const MAC_DENIED = tx('Sur Mac : Réglages Système → Confidentialité et sécurité → Fichiers et dossiers (ou Accès complet au disque), autorise Scriibe.');

export interface FolderSummary {
  /** Le texte à traduire (`t`) ; pour `ready`, il porte `{count}` et `{adapted}`. */
  message: string;
  /** Un problème (texte en rouge) plutôt qu'une information. */
  problem: boolean;
  count: number;
  adapted: number;
  ignored: number;
}

const ADAPTED = new Set(['tried', 'fits']);

export function summarize(extra: ExtraFolder): FolderSummary {
  const count = extra.models.length;
  const adapted = extra.models.filter((m) => ADAPTED.has(m.fit)).length;
  const base = { count, adapted, ignored: extra.ignored };
  if (extra.status === 'ready') return { ...base, message: tx('Modèles trouvés : {count}, dont {adapted} adaptés à Scriibe.'), problem: false };
  const message = MESSAGES[extra.status] ?? MESSAGES.missing;
  return { ...base, message, problem: extra.status !== 'not-set' && extra.status !== 'empty' };
}
