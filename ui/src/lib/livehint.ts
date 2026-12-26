import { t } from './i18n.svelte';

/**
 * La consigne de l'essai en direct (page Journal). Sous GNOME (Wayland), les touches sont des raccourcis réglés dans GNOME, pas des
 * touches tenues « en plus » : le texte le dit au lieu de nommer une touche. Ailleurs : « maintiens {key}, {translate} en plus ».
 */
export function liveHint(app: string, key: string, translate: string, gnome: boolean): string {
  if (gnome) {
    return translate
      ? t('Ouvre {app}, tiens le raccourci de GNOME {key}, parle, relâche. Pour traduire, tiens {translate} à la place.', { app, key, translate })
      : t('Ouvre {app}, tiens le raccourci de GNOME {key}, parle, relâche.', { app, key });
  }
  return translate
    ? t('Ouvre {app}, maintiens {key}, parle, relâche. {translate} en plus : traduction. Toute autre touche pendant l’appui : annulation.', { app, key, translate })
    : t('Ouvre {app}, maintiens {key}, parle, relâche. Toute autre touche pendant l’appui : annulation.', { app, key });
}
