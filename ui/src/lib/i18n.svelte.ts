import { api } from './api';
import { uiState } from './uiState';
import { hasPack, resolveLanguage, setPack, translate, tx, type Lang, type LanguageInfo, type UiLanguage, type Vars } from './i18n';

/** La copie du choix gardée dans le fichier d'états de Scriibe (lue avant l'affichage), sinon la langue du système. */
function savedChoice(): UiLanguage {
  return uiState.state.uiLanguage ?? 'auto';
}

const systemLanguages = (): readonly string[] => (typeof navigator === 'undefined' ? [] : navigator.languages?.length ? navigator.languages : [navigator.language ?? '']);

const FALLBACK: LanguageInfo[] = [
  { code: 'fr', name: 'Français', nameFr: 'français' },
  { code: 'en', name: 'English', nameFr: 'anglais' },
];

/** La langue de l'interface : le réglage « Langue de l'interface », gardé aussi dans la page pour éviter un instant de français au démarrage. */
class I18n {
  choice = $state<UiLanguage>(savedChoice());
  /** Les packs de langue que le programme livre (avant sa réponse : le français et l'anglais). */
  languages = $state<LanguageInfo[]>(FALLBACK);
  /** La langue affichée : celle du choix une fois son pack chargé (jusque-là, la précédente, pour ne rien montrer d'une autre langue). */
  lang = $state<Lang>(resolveLanguage(savedChoice(), systemLanguages()));
  private turn = 0;

  /** Prend le choix du fichier de réglages. */
  use(choice: UiLanguage | undefined): void {
    const next = choice ?? 'auto';
    this.choice = next;
    if (uiState.state.uiLanguage !== next) uiState.save({ uiLanguage: next });
    void this.refresh();
  }

  /** Reprend la copie du choix une fois les états lus (ce module est chargé avant leur lecture). */
  restore(): void {
    this.choice = savedChoice();
    this.lang = resolveLanguage(this.choice, systemLanguages(), this.languages.map((l) => l.code));
  }

  /** Lit la liste des packs puis la traduction de la langue choisie : à attendre avant d'afficher la fenêtre. Ne lève jamais d'erreur ; sans réponse (ou sous deux secondes), la langue reste celle d'avant. */
  async init(): Promise<void> {
    const list = await withTimeout(api<LanguageInfo[]>('langues'));
    if (Array.isArray(list) && list.length) this.languages = list.filter((l) => l && typeof l.code === 'string');
    await this.refresh();
  }

  /** Charge ce qu'il faut pour la langue du choix (son pack, et l'anglais en repli) puis l'affiche. */
  async refresh(): Promise<void> {
    const turn = ++this.turn;
    const target = resolveLanguage(this.choice, systemLanguages(), this.languages.map((l) => l.code));
    const needed = target === 'fr' ? [] : target === 'en' ? ['en'] : [target, 'en'];
    await Promise.all(needed.filter((code) => !hasPack(code)).map(loadPack));
    // Un choix plus récent est passé devant ; ou le pack n'a pas pu être lu : on garde la langue d'avant.
    if (turn !== this.turn || !needed.every(hasPack)) return;
    this.lang = target;
  }

  /** Pour les dates et les nombres. */
  get locale(): string {
    return this.lang === 'en' ? 'en-GB' : this.lang === 'fr' ? 'fr-FR' : this.lang;
  }
}

async function loadPack(code: string): Promise<void> {
  const entries = await withTimeout(api<Record<string, string>>(`langues/${code}/interface`));
  if (!entries || typeof entries !== 'object' || Array.isArray(entries)) return;
  // Une erreur du programme (`{ok: false, error}`) n'est pas un pack : seules les traductions en texte sont gardées, et rien si aucune.
  const texts = Object.entries(entries).filter((e): e is [string, string] => typeof e[1] === 'string');
  if (texts.length) setPack(code, Object.fromEntries(texts));
}

/** Ne lève jamais d'erreur et n'attend pas plus de deux secondes (même règle que la lecture des états gardés). */
async function withTimeout<T>(promise: Promise<T>): Promise<T | undefined> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([promise, new Promise<undefined>((resolve) => (timer = setTimeout(() => resolve(undefined), 2000)))]);
  } catch {
    return undefined;
  } finally {
    clearTimeout(timer);
  }
}

export const i18n = new I18n();

export { tx };

/** Le nom d'une touche ou d'une combinaison du programme (« Ctrl gauche + F9 ») dans la langue de l'interface. */
export function keyName(label: string): string {
  return label
    .split(' + ')
    .map((part) => translate(part, i18n.lang))
    .join(' + ');
}

/** Réunit des noms de touches avec « + » en sautant les vides (sous GNOME sans raccourci de traduction, le libellé de traduction est vide). */
export function joinKeys(...labels: (string | undefined)[]): string {
  return labels.filter(Boolean).map((l) => keyName(l as string)).join(' + ');
}

/** Le texte dans la langue de l'interface ; `{nom}` est remplacé par la valeur de `vars`. Se relit tout seul quand la langue change. */
export function t(text: string, vars?: Vars): string {
  return translate(text, i18n.lang, vars);
}
