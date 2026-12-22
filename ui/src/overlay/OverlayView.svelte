<script lang="ts" module>
  import type { CaptureColor, CapturePosition, CaptureStyle } from '../lib/appearance';

  export interface View {
    visible: boolean;
    state: 'hidden' | 'listening' | 'working' | 'done' | 'message';
    message: string | null;
    translation: string | null;
    /** Dictée de commande en cours (absent dans les illustrations de l'Aide). */
    command?: boolean;
    mic: 'ok' | 'weak' | 'silent';
    level: number;
    /** Une erreur qui reste affichée jusqu'à la croix ou la dictée suivante (le genre choisit le titre) ; `null` sinon. */
    error?: { kind: 'not_recognised' | 'not_done' | 'dictation'; message: string } | null;
    /** « windows », « macos » ou « linux » : la couleur de la marque (absent dans les illustrations de l'Aide). */
    os?: string;
    /** Le message dit qu'un moteur est refusé : bouton « Réinstaller », ou `offline` (hors ligne strict) qui l'interdit. */
    repair?: { offline: boolean } | null;
    appearance: {
      enabled: boolean;
      style: CaptureStyle;
      position: CapturePosition;
      color: CaptureColor;
      /** Couleurs propres à la commande et à la traduction (absentes : celle de la pastille). */
      commandColor?: CaptureColor;
      translationColor?: CaptureColor;
      opacity: number;
    };
  }
</script>

<script lang="ts">
  import { caption, gradient, listeningOpacity, listeningText, modeColor, modeSign, rimStyle } from '../lib/appearance';
  import { t } from '../lib/i18n.svelte';
  import { api } from '../lib/api';
  import { firstTarget } from '../lib/menus';
  import { isSelfTitled, stripTitle } from '../lib/failureText';
  import { windowReduced, type Shape } from '../lib/overlayShape';

  /** `inline` : posé dans une page (illustration de l'Aide) au lieu de remplir la fenêtre de la pastille. */
  let { view, levels = [], inline = false }: { view: View; levels?: number[]; inline?: boolean } = $props();

  let v = $derived(view);
  let color = $derived(modeColor(v));
  let sign = $derived(modeSign(v));
  let fill = $derived(gradient(color));
  let rim = $derived(rimStyle(color));
  let note = $derived(caption(v.mic, v.translation, t));
  let align = $derived(v.appearance.position === 'left' ? 'flex-start' : v.appearance.position === 'right' ? 'flex-end' : 'center');
  let opacity = $derived(v.state === 'listening' ? listeningOpacity(v.mic, v.appearance.opacity) : v.state === 'message' ? 1 : v.appearance.opacity);
  let bars = [0.45, 0.8, 1, 0.7, 0.4];

  // Erreur qui reste : titre selon le genre, raison dessous (rien si elle répète le titre). Une erreur de dictée n'a pas de titre.
  let err = $derived(v.state === 'message' ? (v.error ?? null) : null);
  // Le titre dit quoi, le détail dit pourquoi : un message qui est déjà un titre (« Commande inconnue ») s'affiche seul, et le titre
  // n'est pas répété en tête du détail (« Commande non faite : sélection illisible… »).
  let selfTitled = $derived(!!err && err.kind !== 'dictation' && isSelfTitled(err.message));
  let headline = $derived(
    selfTitled && err ? t(err.message) : err?.kind === 'not_recognised' ? t('Commande non reconnue') : err?.kind === 'not_done' ? t('Commande non faite') : '',
  );
  // À côté du bouton « Réinstaller », le chemin du menu cité par le message est de trop (et la capsule dépasserait sa fenêtre) : la capsule
  // reste cliquable et ouvre la même carte.
  let detail = $derived(err && !selfTitled ? stripTitle(t(err.message), headline).replace(v.repair ? ` (${t('{carte:install-etat-de-linstallation}')})` : '', '') : '');
  let showDetail = $derived(detail !== '' && detail !== headline);
  // Un message qui cite une page ou une carte (jeton) : un clic sur la pastille ouvre la fenêtre de Scriibe à cet endroit.
  let target = $derived(inline ? null : firstTarget(err ? err.message : v.state === 'message' ? (v.message ?? '') : ''));

  // La marge de 12 px ne tombe (`.failing`) que quand la fenêtre est réellement réduite à la capsule mesurée : avant, la capsule saute.
  let inner = $state({ width: 0, height: 0 });
  let sent = $state<Shape | null>(null);
  let reduced = $derived(!inline && windowReduced(inner, sent));

  /** Mesure la capsule d'erreur et la dit à Scriibe : la fenêtre s'y réduit, et c'est alors seulement qu'elle accepte la souris. */
  function measure(node: HTMLElement) {
    if (inline) return {};
    let last = '';
    const send = () => {
      const r = node.getBoundingClientRect();
      const key = `${Math.ceil(r.width) + 1}x${Math.ceil(r.height) + 1}`;
      if (key === last) return;
      last = key;
      const shape = { width: Math.ceil(r.width) + 1, height: Math.ceil(r.height) + 1 };
      sent = shape;
      void api('overlay/shape', shape).catch(() => {});
    };
    const observer = new ResizeObserver(send);
    observer.observe(node);
    send();
    return {
      destroy: () => {
        observer.disconnect();
        sent = null;
      },
    };
  }

  function openTarget() {
    if (target) void api('overlay/open', { kind: target.kind, id: target.id }).catch(() => {});
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      openTarget();
    }
  }

  function reinstall(e: Event) {
    e.stopPropagation();
    void api('engines/reinstall', {}).catch(() => {});
  }

  function dismiss() {
    void api('overlay/dismiss', {}).catch(() => {});
  }
</script>


<svelte:window bind:innerWidth={inner.width} bind:innerHeight={inner.height} />

{#if v.state !== 'hidden'}
  <div class="stage" class:inline class:failing={(!!err || !!target) && reduced} style="align-items: {align}">
    <div class="wrap" style="align-items: {align}; opacity: {opacity}">
      {#if err}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_to_interactive_role -->
        <div class="capsule message failure" class:cites={!!target} style="background: {fill}; {rim}" use:measure
          role={target ? 'button' : undefined} tabindex={target ? 0 : undefined} title={target ? t('Ouvrir dans Scriibe') : undefined}
          onclick={openTarget} onkeydown={target ? onKey : undefined}>
          <span class="icon">{err.kind === 'not_recognised' ? '?' : '!'}</span>
          <span class="body">
            {#if headline}<span class="text">{headline}</span>{/if}
            {#if showDetail}<span class="detail" class:soft={!!headline}>{detail}</span>{/if}
            {#if v.repair?.offline}<span class="detail soft">{t('Hors ligne strict : décoche-le pour réinstaller.')}</span>
            {:else if v.repair}<button class="repair" type="button" onclick={reinstall} onkeydown={(e) => e.stopPropagation()}>{t('Réinstaller')}</button>{/if}
          </span>
          <button class="close" type="button" aria-label={t('Fermer')} onclick={(e) => { e.stopPropagation(); dismiss(); }}>✕</button>
        </div>
      {:else if v.state === 'message'}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_to_interactive_role -->
        <div class="capsule message" class:cites={!!target} style="background: {fill}; {rim}" use:measure
          role={target ? 'button' : undefined} tabindex={target ? 0 : undefined} title={target ? t('Ouvrir dans Scriibe') : undefined}
          onclick={openTarget} onkeydown={target ? onKey : undefined}>
          <span class="icon">!</span><span class="text">{v.message ? t(v.message) : ''}</span>
        </div>
      {:else if v.appearance.style === 'pill'}
        <div class="capsule" style="background: {fill}; {rim}">
          {#if sign}<span class="sign" title={sign.title()}>{sign.glyph}</span>{/if}
          {#if v.state === 'listening'}
            <span class="bars">{#each bars as b, i (i)}<i style="height: {5 + 15 * b * Math.max(0.15, v.level)}px"></i>{/each}</span>
            <span class="text">{listeningText(v.mic, t)}</span>
            {#if v.translation}<span class="text soft">→ {t(v.translation)}</span>{/if}
          {:else if v.state === 'working'}
            <span class="spinner"></span><span class="text">{v.translation && !v.command ? t('Traduction en {language}…', { language: t(v.translation) }) : t('Mise au propre…')}</span>
          {:else}
            <span class="icon">✓</span><span class="text">{v.translation && !v.command ? t('Collé en {language}', { language: t(v.translation) }) : t('Collé')}</span>
          {/if}
        </div>
      {:else if v.appearance.style === 'dot'}
        {#if v.state === 'listening' && note}<div class="capsule compact above" style="background: {fill}; {rim}"><span class="text">{note}</span></div>{/if}
        {#if v.state === 'listening'}
          <div class="dotbox"><div class="dot" style="background: {fill}; {rim}; width: {14 + 12 * v.level}px; height: {14 + 12 * v.level}px"></div></div>
        {:else}
          <div class="dotbox"><div class="dot fixed" style="background: {fill}; {rim}">{#if v.state === 'working'}<span class="spinner small"></span>{:else}<span class="icon small">✓</span>{/if}</div></div>
        {/if}
      {:else}
        {#if v.state === 'listening' && note}<div class="capsule compact above" style="background: {fill}; {rim}"><span class="text">{note}</span></div>{/if}
        <div class="capsule" style="background: {fill}; {rim}">
          {#if sign}<span class="sign" title={sign.title()}>{sign.glyph}</span>{/if}
          {#if v.state === 'listening'}
            <span class="curve">{#each levels as l, i (i)}<i style="height: {Math.max(2, 24 * l)}px; opacity: {0.45 + (0.55 * i) / Math.max(1, levels.length)}"></i>{/each}</span>
          {:else if v.state === 'working'}
            <span class="spinner"></span>
          {:else}
            <span class="icon">✓</span>
          {/if}
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .stage { position: fixed; inset: 0; display: flex; flex-direction: column; justify-content: flex-end; padding: 12px; font: 600 13px/1 system-ui, 'Segoe UI', sans-serif; color: #fff; }
  /* Erreur qui reste : la fenêtre est réduite à la capsule (Scriibe la place à l'endroit d'une pastille ordinaire). */
  .stage.failing { padding: 0; }
  .capsule.cites { cursor: pointer; }
  .capsule.cites:focus-visible { outline: 2px solid #fff; outline-offset: -4px; }
  .stage.inline { position: static; padding: 8px; font-size: 13px; }
  .wrap { display: flex; flex-direction: column; gap: 6px; transition: opacity 0.15s ease-out; }
  .capsule { display: inline-flex; align-items: center; gap: 10px; height: 40px; padding: 0 18px; border-radius: 999px; box-shadow: 0 4px 10px rgba(0, 0, 0, 0.18), 0 0 0 1px var(--edge, transparent); white-space: nowrap; max-width: 100%; }
  .capsule.compact { height: 28px; padding: 0 12px; }
  /* Un message est une phrase entière (« Reformulation impossible : moteur hors de cet ordinateur, sans accord… ») : elle passe à la ligne au lieu d'être coupée. */
  .capsule.message { height: auto; min-height: 40px; padding: 9px 18px; border-radius: 22px; white-space: normal; line-height: 1.3; }
  .capsule.message .icon { flex: none; }
  .text.soft { opacity: 0.85; }
  .failure .body { display: flex; flex-direction: column; gap: 3px; }
  .failure .detail.soft { font-weight: 500; opacity: 0.9; }
  .repair { align-self: flex-start; margin-top: 2px; padding: 5px 12px; border: 0; border-radius: 999px; background: #fff; color: #222; font: inherit; font-size: 12px; cursor: pointer; }
  .repair:hover, .repair:focus-visible { background: #eee; outline: none; }
  .close { flex: none; width: 24px; height: 24px; margin: -4px -8px -4px 2px; padding: 0; border: 0; border-radius: 50%; background: transparent; color: inherit; font: inherit; font-size: 12px; line-height: 1; cursor: pointer; }
  .close:hover, .close:focus-visible { background: rgba(255, 255, 255, 0.25); outline: none; }
  .icon { font-weight: 800; }
  /* Le signe du mode (commande, traduction) : double la couleur, pour ne pas dépendre d'elle seule. */
  .sign { font: 800 12px/1 ui-monospace, 'Cascadia Mono', Menlo, monospace; padding: 3px 6px; border-radius: 6px; background: rgba(255, 255, 255, 0.28); letter-spacing: 0.02em; }
  .bars { display: inline-flex; align-items: center; gap: 3px; height: 20px; }
  .bars i { display: block; width: 3px; border-radius: 2px; background: #fff; transition: height 0.08s ease-out; }
  .curve { display: inline-flex; align-items: center; gap: 1px; width: 140px; height: 24px; }
  .curve i { display: block; flex: 1; min-width: 1.5px; max-width: 3px; border-radius: 1px; background: #fff; }
  .dotbox { width: 26px; height: 26px; display: flex; align-items: center; justify-content: center; }
  .dot { border-radius: 50%; border: 1.5px solid rgba(255, 255, 255, 0.9); box-shadow: 0 2px 4px rgba(0, 0, 0, 0.25), 0 0 0 1px var(--edge, transparent); transition: width 0.08s, height 0.08s; }
  .dot.fixed { width: 26px; height: 26px; display: flex; align-items: center; justify-content: center; border: 0; }
  .spinner { width: 13px; height: 13px; border-radius: 50%; border: 2px solid #fff; border-right-color: transparent; animation: turn 0.8s linear infinite; }
  .spinner.small { width: 12px; height: 12px; }
  .icon.small { font-size: 11px; }
  @keyframes turn { to { transform: rotate(360deg); } }
</style>
