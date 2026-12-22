import { api, getKnownProfile, setKnownProfile, type Status } from './api';
import { guessOs } from './theme';
import { nav } from './nav.svelte';
import { navTarget } from './menus';

/** L'état de l'installation et des réglages, relu toutes les 8 s et après chaque changement. */
class StatusStore {
  value = $state<Status | null>(null);
  failed = $state(false);
  /** La dictée en cours, relue chaque seconde par la ligne d'état de la barre latérale. */
  activity = $state<{ recording: boolean; busy: boolean; keys_error: string | null; prefill?: boolean; nav?: boolean; engine_busy?: 'test' | 'trial' | null } | null>(null);
  private fetchingPrefill = false;
  private fetchingNav = false;

  /** Le système : celui du programme dès qu'il a répondu, deviné d'après le navigateur de la fenêtre d'ici là (logo, touches et couleur ne restent pas à Windows pendant l'attente). */
  get os(): string {
    return this.value?.os ?? guessOs(navigator.userAgent);
  }

  async refreshActivity(): Promise<void> {
    try {
      this.activity = await api('activity');
      if (this.activity?.prefill) void this.takePrefill();
      if (this.activity?.nav) void this.takeNav();
    } catch {
      /* `refresh` signale déjà l'absence de réponse */
    }
  }

  /** Un clic sur la pastille d'un message qui cite une page ou une carte : on prend la demande (une seule fois) et on ouvre cet endroit. */
  private async takeNav(): Promise<void> {
    if (this.fetchingNav) return;
    this.fetchingNav = true;
    try {
      const { target } = await api<{ target: { kind: string; id: string } | null }>('nav', {});
      const place = target ? navTarget(target.kind, target.id) : null;
      if (place) await nav.go(place.tab, place.anchor);
    } catch {
      /* la demande expire d'elle-même côté programme */
    } finally {
      this.fetchingNav = false;
    }
  }

  /** Une commande vocale a laissé le texte sélectionné : on le prend (une seule fois) et on ouvre le Dictionnaire sur « Entendu → écrit ». */
  private async takePrefill(): Promise<void> {
    if (this.fetchingPrefill) return;
    this.fetchingPrefill = true;
    try {
      const { heard, can_correct } = await api<{ heard: string | null; can_correct?: boolean }>('prefill', {});
      if (heard) {
        nav.dictionaryCanCorrect = can_correct === true;
        nav.dictionaryPrefill = heard;
        await nav.go('dictionary', 'dictionary-corrections-entendu-ecrit');
      }
    } catch {
      /* la demande expire d'elle-même côté programme */
    } finally {
      this.fetchingPrefill = false;
    }
  }

  async refresh(): Promise<void> {
    try {
      const latest = await api<Status>('status');
      // Un autre utilisateur est devenu actif ailleurs (menu de l'icône, autre onglet) : tout ce que cette page montre est celui de l'ancien.
      const id = latest.profile?.id ?? null;
      const known = getKnownProfile();
      if (known !== undefined && known !== id) {
        location.reload();
        return;
      }
      setKnownProfile(id);
      this.value = latest;
      if (this.value.os) document.documentElement.dataset.os = this.value.os;
      this.failed = false;
    } catch {
      this.failed = true;
    }
  }

  start(): void {
    void this.refresh();
    setInterval(() => void this.refresh(), 8000);
    void this.refreshActivity();
    setInterval(() => void this.refreshActivity(), 1000);
  }
}

export const status = new StatusStore();
