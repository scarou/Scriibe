import { SvelteSet } from 'svelte/reactivity';
import { settings } from './settings.svelte';
import { status } from './status.svelte';
import {
  advancedEngineShown, cardOnlyRevealed, cardShown, defaultFold, isAdvancedPage, lockFor, revealKey, NO_USE,
  type InUse, type InterfaceView, type Lock, type LockFacts,
} from './view';

/**
 * L'affichage « Essentiel » / « Avancé » à l'écran (la logique pure est dans `view.ts`). Tant que les réglages ne sont pas lus, et pour un
 * fichier de réglages sans la clé, c'est « Avancé » : l'interface de la 0.29, que connaît déjà la personne.
 */
class ViewStore {
  /** Les cartes qu'un lien (nav.go, message de la pastille, Aide) a demandées en Essentiel : elles restent affichées jusqu'au retour à l'Essentiel. */
  revealed = new SvelteSet<string>();
  /** Les pages avancées demandées de la même façon (Mesures et essais, depuis l'Aide ou la pastille d'erreur). */
  revealedPages = new SvelteSet<string>();
  mode = $derived<InterfaceView>(settings.value?.interfaceView === 'essential' ? 'essential' : 'advanced');
  essential = $derived(this.mode === 'essential');

  use = $derived<InUse>(
    settings.value
      ? {
          customModes: (settings.value.customModes as unknown[] | undefined)?.length ?? 0,
          webSearches: settings.value.webSearches?.length ?? 0,
          snippets: settings.value.snippets?.length ?? 0,
          voiceApps: settings.value.voiceApps?.length ?? 0,
          customCommands: settings.value.customCommands?.length ?? 0,
          rewriteConsent: !!settings.value.rewriteConsent,
          users: status.value?.profile_count ?? 0,
          extraModelsFolder: settings.value.extraModelsFolder ?? '',
          cleanupEngine: settings.value.cleanupEngine,
        }
      : NO_USE,
  );

  /** La carte est-elle à l'écran ? */
  shown(id: string): boolean {
    return cardShown(id, this.mode, this.revealed, this.use);
  }

  /** La carte n'est là que parce qu'un lien l'a demandée (bandeau « Réglage avancé »). */
  onlyRevealed(id: string): boolean {
    return cardOnlyRevealed(id, this.mode, this.revealed, this.use);
  }

  /** La page est-elle au menu ? (Une page avancée demandée par un lien reste au menu tant qu'on y est : voir `App.svelte`.) */
  pageShown(id: string): boolean {
    return this.mode === 'advanced' || !isAdvancedPage(id) || this.revealedPages.has(id);
  }

  /** Les moteurs avancés (LM Studio, Unsloth Desktop, Ollama) sont-ils à montrer dans la liste des moteurs ? */
  advancedEnginesShown(): boolean {
    return advancedEngineShown(this.mode, settings.value?.cleanupEngine ?? 'none');
  }

  /** Le repli d'une carte tant que la personne n'y a pas touché. */
  fold(id: string, initial: boolean): boolean {
    return defaultFold(id, initial, this.mode, !!settings.value?.setupDone);
  }

  /** Un lien vers une carte (ou une page) masquée l'affiche (P3) : rien n'est jamais injoignable. */
  reveal(page: string, anchor?: string): void {
    if (this.mode !== 'essential') return;
    if (anchor) this.revealed.add(revealKey(anchor));
    else if (isAdvancedPage(page)) this.revealedPages.add(page);
    // Une carte d'une page avancée demande aussi la page.
    if (anchor && isAdvancedPage(page)) this.revealedPages.add(page);
  }

  /** « Tout afficher » du bandeau d'une carte ou d'une page : bascule en Avancé. */
  async set(mode: InterfaceView): Promise<boolean> {
    const ok = await settings.change({ interfaceView: mode });
    if (ok) {
      this.revealed.clear();
      this.revealedPages.clear();
    }
    return ok;
  }

  /** Ce que les verrous lisent (P6) : calculé à chaque lecture, jamais mémorisé. */
  facts = $derived<LockFacts>(this.#facts());

  #facts(): LockFacts {
    const s = status.value;
    const v = settings.value;
    if (!s || !v) return { loaded: false, setupDone: false, managedEngine: false, models: 0, localCleanupUsable: false, rewriteAvailable: true, transcriptionUsable: false };
    const llamaModels = s.llama.choices?.length ?? s.llama.models.length;
    return {
      loaded: true,
      setupDone: !!v.setupDone,
      managedEngine: s.whisper.engine?.origin === 'managed' || s.llama.engine?.origin === 'managed',
      models: s.whisper.models.length + llamaModels,
      localCleanupUsable: v.cleanupEngine !== 'none' && (v.cleanupEngine !== 'llamaCpp' || llamaModels > 0),
      rewriteAvailable: s.rewrite?.available ?? true,
      transcriptionUsable: v.transcriptionEngine === 'deepgram' ? !!s.keys.deepgram : !!s.whisper.binary && s.whisper.models.length > 0,
    };
  }

  lock(id: string): Lock | null {
    return lockFor(id, this.facts);
  }
}

export const view = new ViewStore();
