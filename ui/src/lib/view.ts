import { tx } from './i18n';
import { menus, type MenuRegistry } from './menus';

/**
 * L'affichage « Essentiel » / « Avancé » (chantier premier contact, tâche 2) : la logique pure, sans état ni page.
 *
 * En Essentiel, les pages et les cartes que `crates/core/data/menus.json` marque `advanced` ne sont ni dans le menu ni à l'écran ; en Avancé,
 * tout est affiché (l'interface de la 0.29). Rien n'est supprimé : un lien vers une carte masquée l'affiche (`view.svelte.ts`), et une carte
 * qui porte un réglage en service ou des données de la personne reste affichée (`inUse`).
 */

export type InterfaceView = 'essential' | 'advanced';

/** La carte qui décide pour elle : une carte d'export ou d'import ouverte depuis une autre porte son `parent`. */
function root(id: string, reg: MenuRegistry): { id: string; advanced: boolean } | null {
  let card = reg.cards.find((c) => c.id === id);
  // Un seul niveau de parent (le test du registre l'exige).
  if (card?.parent) card = reg.cards.find((c) => c.id === card!.parent) ?? card;
  return card ? { id: card.id, advanced: card.advanced === true } : null;
}

/** La carte est-elle marquée « avancée » au registre (par elle-même ou par sa carte d'origine) ? Une carte inconnue ne l'est pas. */
export function isAdvancedCard(id: string, reg: MenuRegistry = menus): boolean {
  return root(id, reg)?.advanced ?? false;
}

/** La carte à laquelle un lien vers `id` doit donner la parole (la carte d'origine pour une carte d'export ou d'import). */
export function revealKey(id: string, reg: MenuRegistry = menus): string {
  return root(id, reg)?.id ?? id;
}

export function isAdvancedPage(id: string, reg: MenuRegistry = menus): boolean {
  return reg.pages.find((p) => p.id === id)?.advanced === true;
}

/** Ce que la personne a déjà réglé ou rempli : de quoi garder une carte avancée à l'écran en Essentiel (P4). */
export interface InUse {
  customModes: number;
  webSearches: number;
  snippets: number;
  voiceApps: number;
  customCommands: number;
  rewriteConsent: boolean;
  users: number;
  extraModelsFolder: string;
  cleanupEngine: string;
}

export const NO_USE: InUse = {
  customModes: 0, webSearches: 0, snippets: 0, voiceApps: 0, customCommands: 0, rewriteConsent: false, users: 0, extraModelsFolder: '', cleanupEngine: 'none',
};

/** Les cartes avancées qui restent affichées en Essentiel parce qu'elles servent. */
export function cardInUse(id: string, use: InUse): boolean {
  switch (id) {
    case 'modes-mes-modes': return use.customModes > 0;
    case 'commandes-sites': return use.webSearches > 0;
    case 'commandes-extraits': return use.snippets > 0;
    case 'commandes-applications': return use.voiceApps > 0;
    case 'commandes-perso': return use.customCommands > 0;
    case 'commandes-reformulation': return use.rewriteConsent;
    case 'utilisateurs': return use.users > 1;
    case 'install-dossier-des-modeles':
    case 'reglages-emplacements': return use.extraModelsFolder.trim() !== '';
    default: return false;
  }
}

/** La carte est-elle à l'écran ? Avancé : toujours ; Essentiel : sauf si elle est avancée, sans usage et pas demandée par un lien. */
export function cardShown(id: string, view: InterfaceView, revealed: ReadonlySet<string>, use: InUse, reg: MenuRegistry = menus): boolean {
  if (view === 'advanced') return true;
  const key = revealKey(id, reg);
  return !isAdvancedCard(id, reg) || revealed.has(key) || cardInUse(key, use);
}

/** La carte n'est à l'écran que parce qu'un lien l'a demandée : elle porte le bandeau « Réglage avancé ». */
export function cardOnlyRevealed(id: string, view: InterfaceView, revealed: ReadonlySet<string>, use: InUse, reg: MenuRegistry = menus): boolean {
  if (view === 'advanced' || !isAdvancedCard(id, reg)) return false;
  const key = revealKey(id, reg);
  return revealed.has(key) && !cardInUse(key, use);
}

/** Les moteurs « avancés » (LM Studio, Unsloth Desktop, Ollama) : visibles en Essentiel seulement si l'un d'eux est en service. */
export function advancedEngineShown(view: InterfaceView, cleanupEngine: string): boolean {
  return view === 'advanced' || ['lmStudio', 'unsloth', 'ollama'].includes(cleanupEngine);
}

/** Le repli d'une carte tant que la personne n'y a pas touché (P5) : en Essentiel, une fois la configuration de départ faite, « Les programmes » et
 *  « Modèles recommandés » ne servent plus qu'à changer de modèle. En Avancé : le repli de la 0.29, inchangé. */
export function defaultFold(id: string, initial: boolean, view: InterfaceView, setupDone: boolean): boolean {
  if (view === 'essential' && id === 'modeles-installes') return true;
  if (view === 'essential' && setupDone && (id === 'install-les-programmes' || id === 'install-modeles-recommandes')) return true;
  return initial;
}

/** Une carte verrouillée (P6) : la phrase « Il faut d'abord… » et la page et la carte où se fait l'étape manquante. */
export interface Lock {
  message: string;
  button: string;
  page: string;
  anchor?: string;
}

/** Ce que les verrous lisent : l'état de l'installation et les réglages, tels que la page les connaît. */
export interface LockFacts {
  loaded: boolean;
  setupDone: boolean;
  /** Au moins un programme trouvé, quelle que soit son origine (Scriibe, système, application). */
  engineFound: boolean;
  models: number;
  /** Mise au propre locale utilisable : un moteur choisi (pas « Aucune »), et pour llama.cpp un modèle présent. */
  localCleanupUsable: boolean;
  /** La reformulation existe sur ce système (`status.rewrite.available`, faux sous Linux). */
  rewriteAvailable: boolean;
  transcriptionUsable: boolean;
}

/** Les cartes qui peuvent être verrouillées, à une seule condition : la condition fausse, la carte est normale. Les textes sont français (l'appelant traduit). */
export function lockFor(id: string, f: LockFacts): Lock | null {
  if (!f.loaded) return null;
  const toInstall = (): { page: string; anchor?: string } => (f.setupDone ? { page: 'engines', anchor: 'install-les-programmes' } : { page: 'dashboard' });
  const toModels = (): { page: string; anchor?: string } => (f.setupDone ? { page: 'engines', anchor: 'install-modeles-recommandes' } : { page: 'dashboard' });
  switch (id) {
    case 'install-versions-des-moteurs':
      return f.engineFound ? null : { message: tx('Il faut d’abord installer les programmes.'), button: tx('Installer'), ...toInstall() };
    case 'modeles-installes':
      return f.models > 0 ? null : { message: tx('Aucun modèle pour l’instant.'), button: tx('Télécharger un modèle'), ...toModels() };
    case 'banc-essai-mise-au-propre':
      return f.localCleanupUsable ? null : { message: tx('Il faut d’abord une mise au propre en service.'), button: tx('Choisir la mise au propre'), page: 'engines', anchor: 'moteurs' };
    case 'bench-banc-de-dictee-les-17-phrases-de-scribe':
    case 'bench-ce-passage':
      return f.transcriptionUsable ? null : {
        message: tx('Il faut d’abord pouvoir dicter.'), button: tx('Configurer'),
        ...(f.setupDone ? { page: 'engines', anchor: 'install-etat-de-linstallation' } : { page: 'dashboard' }),
      };
    case 'commandes-reformulation':
      // Pas de verrou là où la reformulation n'existe pas (Linux) : rien ne pourrait le lever, la carte le dit elle-même.
      return !f.rewriteAvailable || f.localCleanupUsable ? null : { message: tx('Reformuler a besoin d’un modèle de mise au propre.'), button: tx('Choisir la mise au propre'), page: 'engines', anchor: 'moteurs' };
    default:
      return null;
  }
}

/** Les cartes verrouillables (le test vérifie que chacune existe au registre et que sa cible aussi). */
export const LOCKABLE = [
  'install-versions-des-moteurs', 'modeles-installes', 'banc-essai-mise-au-propre',
  'bench-banc-de-dictee-les-17-phrases-de-scribe', 'bench-ce-passage', 'commandes-reformulation',
] as const;
