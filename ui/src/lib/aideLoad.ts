import { api } from './api';
import { parseHelp, type HelpDoc } from './aide';

/** L'Aide (Markdown) de chaque langue, lue une fois : le programme sert celle du pack, sinon l'anglaise, sinon la française. */
const cache = new Map<string, Promise<HelpDoc | null>>();

export function loadHelp(code: string): Promise<HelpDoc | null> {
  let found = cache.get(code);
  if (!found) {
    found = api<{ code?: string; text?: string }>(`langues/${code}/aide`)
      .then((answer) => (typeof answer?.text === 'string' && answer.text ? parseHelp(answer.text) : null))
      .catch(() => null);
    cache.set(code, found);
    // Un échec ne se garde pas : la prochaine ouverture de l'Aide réessaie.
    void found.then((doc) => {
      if (!doc) cache.delete(code);
    });
  }
  return found;
}
