/** L'apparence de l'indicateur à l'écran : mêmes styles, positions et couleurs que Scribe (`Models.swift`). */
import { tx } from './i18n';

export type CaptureStyle = 'pill' | 'dot' | 'meter';
export type CapturePosition = 'left' | 'center' | 'right';
export type CaptureColor = 'scribe' | 'gray' | 'red' | 'blue' | 'black' | 'orange' | 'green' | 'teal' | 'purple' | 'pink' | 'indigo' | 'brown';

export const styles: { id: CaptureStyle; label: string }[] = [
  { id: 'pill', label: tx('Pastille avec texte') },
  { id: 'dot', label: tx('Point') },
  { id: 'meter', label: tx('Vumètre') },
];

export const positions: { id: CapturePosition; label: string }[] = [
  { id: 'left', label: tx('À gauche') },
  { id: 'center', label: tx('Au centre') },
  { id: 'right', label: tx('À droite') },
];

/** Teinte claire puis foncée du dégradé. */
export const colors: { id: CaptureColor; label: string; hex: [string, string] }[] = [
  // La couleur de la marque : turquoise sur Mac (comme Scribe), bleu sur Windows, violet sur Linux (variables CSS `--brand*`, voir app.css).
  { id: 'scribe', label: tx('Couleur de Scriibe'), hex: ['var(--brand)', 'var(--brand-deep)'] },
  { id: 'gray', label: tx('Gris'), hex: ['#8E8E93', '#6E6E73'] },
  { id: 'red', label: tx('Rouge'), hex: ['#E5484D', '#C62F35'] },
  { id: 'blue', label: tx('Bleu'), hex: ['#3B82F6', '#2563EB'] },
  { id: 'black', label: tx('Noir'), hex: ['#2C2C2E', '#1C1C1E'] },
  // Sept teintes de plus, chacune a un rapport de contraste d'au moins 4,5 : 1 avec le texte blanc à ses deux extrémités (testé), sur fond clair comme sur fond sombre.
  { id: 'orange', label: tx('Orange'), hex: ['#C94D0A', '#A63A06'] },
  { id: 'green', label: tx('Vert'), hex: ['#278653', '#1B6B40'] },
  { id: 'teal', label: tx('Turquoise'), hex: ['#0E8376', '#0A665C'] },
  { id: 'purple', label: tx('Violet'), hex: ['#8E4EC6', '#6E3AA8'] },
  { id: 'pink', label: tx('Rose'), hex: ['#CB3C97', '#A82A78'] },
  { id: 'indigo', label: tx('Indigo'), hex: ['#5B5BD6', '#4040B0'] },
  { id: 'brown', label: tx('Marron'), hex: ['#8B7150', '#6E5940'] },
];

export function gradient(color: CaptureColor): string {
  const [light, dark] = (colors.find((c) => c.id === color) ?? colors[0]).hex;
  return `linear-gradient(to right, ${light}, ${dark})`;
}

/** Le style de l'étiquette « Commande vocale » de l'Historique : la couleur choisie dans « Couleur en commande » (rose par défaut, comme la pastille), texte blanc comme sur la pastille. Appelée avec le réglage courant, elle suit tout changement de couleur. */
export function commandLabelStyle(commandColor?: CaptureColor): string {
  const color = commandColor ?? 'pink';
  return `background: ${gradient(color)}; color: #fff; border-color: transparent; ${rimStyle(color)}`;
}

/** Les couleurs qui se perdent sur un fond sombre (ombre quasi invisible, « Noir » sur noir) : la pastille y porte un fin liseré clair. */
export const needsRim: CaptureColor[] = ['indigo', 'purple', 'black'];

/** Variable CSS du liseré (`--edge`) à poser sur la pastille ; vide pour les autres couleurs. */
export function rimStyle(color: CaptureColor): string {
  return needsRim.includes(color) ? '--edge: rgba(255, 255, 255, 0.55)' : '';
}

/** Le texte de la pastille pendant l'écoute : l'alerte de micro d'abord, sinon « J'écoute… ». */
export function listeningText(mic: 'ok' | 'weak' | 'silent', tr: (text: string) => string = (text) => text): string {
  return tr(mic === 'silent' ? tx('Je n’entends rien…') : mic === 'weak' ? tx('Je t’entends à peine…') : tx('J’écoute…'));
}

/** La légende des styles sans texte (point, vumètre) : l'alerte de micro et la langue de traduction ; `null` s'il n'y a rien à dire. */
export function caption(mic: 'ok' | 'weak' | 'silent', translation: string | null, tr: (text: string) => string = (text) => text): string | null {
  const warning = mic === 'silent' ? tr(tx('Je n’entends rien…')) : mic === 'weak' ? tr(tx('Je t’entends à peine…')) : null;
  const parts = [warning, translation ? `→ ${tr(translation)}` : null].filter((p): p is string => p !== null);
  return parts.length ? parts.join('  ') : null;
}

/** La transparence choisie, sauf pendant un avertissement de micro : il doit rester lisible. */
export function listeningOpacity(mic: 'ok' | 'weak' | 'silent', opacity: number): number {
  return mic === 'ok' ? opacity : 1;
}

/** La couleur de la pastille : celle de la commande ou de la traduction quand l'une est en cours (la commande l'emporte, comme à la dictée), sinon celle du réglage « Couleur ». */
export function modeColor(view: {
  command?: boolean;
  translation: string | null;
  appearance: { color: CaptureColor; commandColor?: CaptureColor; translationColor?: CaptureColor };
}): CaptureColor {
  const a = view.appearance;
  if (view.command) return a.commandColor ?? a.color;
  if (view.translation) return a.translationColor ?? a.color;
  return a.color;
}

/** Le signe qui double la couleur : « ›_ » pour une commande, « A→ » pour une traduction, « ›_ A→ » pour les deux (recherche traduite) ; `null` pour une dictée ordinaire. */
export function modeSign(view: { command?: boolean; translation: string | null }): { glyph: string; title: () => string } | null {
  if (view.command && view.translation) return { glyph: '›_ A→', title: () => tx('Commande avec traduction') };
  if (view.command) return { glyph: '›_', title: () => tx('Dictée de commande') };
  if (view.translation) return { glyph: 'A→', title: () => tx('Traduction') };
  return null;
}
