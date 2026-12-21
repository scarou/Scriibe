/** Messages d'erreur de commande qui sont déjà un titre complet : rien à ajouter dessous. */
const SELF_TITLED = ['Commande inconnue', 'Commande non reconnue'];

/** Ce message (texte français tel qu'envoyé par Scriibe) tient lieu de titre : la capsule l'affiche seul. */
export function isSelfTitled(message: string): boolean {
  return SELF_TITLED.includes(message);
}

/**
 * Le titre dit quoi, le détail dit pourquoi : retire du détail traduit le titre qu'il répète en tête
 * (« Commande non faite : sélection illisible… » sous « Commande non faite » devient « sélection illisible… »).
 * Le titre est celui de la même langue (fr, en, es : « Command not done: … », « Comando no ejecutado: … »).
 */
export function stripTitle(detail: string, headline: string): string {
  if (!headline || !detail.toLowerCase().startsWith(headline.toLowerCase())) return detail;
  const rest = detail.slice(headline.length);
  if (rest.trim() === '') return '';
  const colon = /^\s*[:：]\s*/;
  return colon.test(rest) ? rest.replace(colon, '').trim() : detail;
}
