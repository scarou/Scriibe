/** Le sélecteur du modèle GGUF : les modèles classés par le Rust (`library::Fit`), en groupes, essayés d'abord. */

export type Fit = 'tried' | 'fits' | 'too-big' | 'split' | 'not-downloaded';

export interface LlamaChoice {
  path: string;
  size: number | null;
  fit: Fit;
  /** Dans le dossier de Scriibe (sinon : dossier choisi, lecture seule). */
  own: boolean;
}

export interface ChoiceGroups {
  tried: LlamaChoice[];
  fits: LlamaChoice[];
  /** Non adaptés : trop gros (sélectionnables avec avertissement), en plusieurs fichiers ou pas téléchargés (non sélectionnables). */
  others: LlamaChoice[];
  /** Le modèle des réglages s'il n'est dans aucun groupe (fichier déplacé, disque débranché) : montré tel quel, jamais effacé. */
  outside: string | null;
}

export function groupChoices(choices: LlamaChoice[], chosen: string): ChoiceGroups {
  const tried = choices.filter((c) => c.fit === 'tried');
  const fits = choices.filter((c) => c.fit === 'fits');
  const others = choices.filter((c) => c.fit !== 'tried' && c.fit !== 'fits');
  const outside = chosen && !choices.some((c) => c.path === chosen) ? chosen : null;
  return { tried, fits, others, outside };
}

/** Un modèle non adapté se choisit-il quand même ? Trop gros : oui (avertissement) ; en morceaux ou dans le nuage : non (jamais lancé). */
export function selectable(fit: Fit): boolean {
  return fit !== 'split' && fit !== 'not-downloaded';
}

/** Le classement du modèle choisi, s'il est dans la liste. */
export function fitOf(choices: LlamaChoice[], chosen: string): Fit | null {
  return choices.find((c) => c.path === chosen)?.fit ?? null;
}
