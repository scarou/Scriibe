import type { EngineFound } from './api';
import type { Vars } from './i18n';

/** La fonction de traduction de la page (`t` de i18n.svelte), passée en paramètre pour que ce calcul se teste sans la page. */
export type Translate = (text: string, vars?: Vars) => string;

/** Les variantes sont des noms propres (matériel ou bibliothèque) : jamais traduits. */
const VARIANTS: Record<string, string> = { cpu: 'CPU', metal: 'Metal', vulkan: 'Vulkan', cuda: 'CUDA' };

/**
 * La ligne « Version » des cartes Whisper et llama.cpp de l'onglet Moteurs : la version en service (son libellé du catalogue, « b12977
 * (v1.1.1) »), sa place au catalogue (par défaut, recommandée), sa variante et qui la gère. Un moteur du système n'est pas vérifié par
 * Scriibe, et la ligne le dit. Vide : aucun moteur trouvé (la carte le dit déjà ailleurs).
 */
export function engineVersionLine(engine: EngineFound | null | undefined, t: Translate): string {
  if (!engine) return '';
  if (engine.origin === 'system') return t('Moteur du système, version non vérifiée par Scriibe');
  if (engine.origin === 'app') return t('Rangé par Scriibe avant les moteurs gérés, version inconnue');
  const version = engine.label ?? engine.version ?? '';
  if (!version) return '';
  const parts = [t('Version : {version}', { version })];
  if (engine.role === 'recommended') parts.push(t('recommandée'));
  else if (engine.role === 'default') parts.push(t('par défaut'));
  if (engine.variant) parts.push(VARIANTS[engine.variant] ?? engine.variant);
  parts.push(t('géré par Scriibe'));
  return parts.join(' · ');
}
