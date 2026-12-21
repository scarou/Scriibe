<script lang="ts">
  import Card from '../components/Card.svelte';
  import { onMount, tick } from 'svelte';
  import { nav } from '../lib/nav.svelte';
  import { api, type HistoryItem, type Stats } from '../lib/api';
  import { status } from '../lib/status.svelte';
  import { milliers, spoken } from '../lib/format';
  import { settings } from '../lib/settings.svelte';
  import { i18n, keyName, t, tx } from '../lib/i18n.svelte';
  import { GO_FURTHER, type GoFurtherId } from '../lib/firstLaunch';
  import Assistant from '../components/Assistant.svelte';
  import FirstLaunch from '../components/FirstLaunch.svelte';
  import type { TabId } from '../lib/tabs';
  import { shouldAnimate } from '../lib/logotype';
  import SplitGrip from '../components/SplitGrip.svelte';
  import { clampSplit, savedSplit, splitLayout } from '../lib/split';
  import { uiState } from '../lib/uiState';

  let { goto }: { goto: (tab: TabId, anchor?: string) => void } = $props();
  let showAssistant = $state(false);
  /** « Terminer » vient d'être cliqué : l'encart « Pour aller plus loin » s'ouvre une fois ; pour qui avait déjà fini (ou vient de la 0.29), il reste replié. */
  let justFinished = $state(false);
  const goFurtherText: Record<GoFurtherId, { title: string; text: string; button: string }> = {
    modes: { title: tx('Modes d’écriture'), text: tx('Le mode décide comment ton texte est mis au propre. Choisis-en un autre, ou crée le tien.'), button: tx('Ouvrir les modes d’écriture') },
    dictionary: { title: tx('Dictionnaire'), text: tx('Apprends à Scriibe les noms propres, les sigles et les mots qu’il écrit de travers.'), button: tx('Ouvrir le dictionnaire') },
    display: { title: tx('Affichage avancé'), text: tx('Passe en « Avancé » pour voir tous les réglages : moteurs, modes et commandes personnels, mesures.'), button: tx('Ouvrir l’affichage') },
  };
  /** « Choisir autrement » (écran de bienvenue) : les chaînes de l'assistant actuel remplacent l'accueil de premier lancement. */
  let otherChains = $state(false);
  // Réglage propre à l'onde (carte « Animations ») ; même respect de « réduire les animations » que le logo.
  let waving = $derived(shouldAnimate(settings.value?.animatedWave, !!settings.value, status.value?.reduced_motion));

  let s = $state<Stats | null>(null);
  let recent = $state<HistoryItem[]>([]);

  /** Largeur des cartes « Mots dictés par jour » et « Où je dicte » : part de la première (%), réglée par la poignée et retenue d'un
   * lancement à l'autre ; `null` = largeur d'origine (1,4 pour 1). */
  const DEFAULT_SPLIT = 58;
  let split = $state<number | null>(savedSplit(uiState.state.dashboardSplit));
  let pairWidth = $state(0);
  let layout = $derived(splitLayout(pairWidth, split ?? DEFAULT_SPLIT));
  function setSplit(n: number | null) {
    split = n === null ? null : clampSplit(n);
    // Pendant le glissement les changements s'enchaînent : un seul envoi au repos.
    uiState.save({ dashboardSplit: split }, 300);
  }

  let tallest = $derived(Math.max(1, ...(s?.last_days.map((d) => d.words) ?? [1])));
  const shortDay = (iso: string) => new Date(iso).toLocaleDateString(i18n.locale, { day: 'numeric', month: 'short' });
  /** L'onde du bandeau : la hauteur relative de chaque barre. */
  const wave = [0.18, 0.3, 0.5, 0.36, 0.7, 0.95, 0.62, 0.82, 0.45, 0.6, 0.32, 0.5, 0.24, 0.36, 0.16];

  /** Montre l'assistant et le met en vue : la demande vient aussi de Moteurs et modèles et de l'Aide. */
  async function openAssistant() {
    showAssistant = true;
    await tick();
    document.getElementById('assistant')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  $effect(() => {
    if (nav.assistantRequested) {
      nav.assistantRequested = false;
      void openAssistant();
    }
  });

  onMount(() => {
    void settings.load();
    const load = () => {
      void api<Stats>('stats').then((r) => (s = r));
      void api<{ items: HistoryItem[] }>('history').then((r) => (recent = r.items.filter((d) => !d.command).slice(0, 5)));
    };
    load();
    const timer = setInterval(load, 5000);
    return () => clearInterval(timer);
  });
</script>

<div class="banner">
  <div class="welcome">
    <h1>{status.value?.first_name ? t('Salut {name}', { name: status.value.first_name }) : t('Salut')}</h1>
    <p>{t('Maintiens la touche, parle, relâche : ton texte s’écrit tout seul là où tu es.')}</p>
    {#if status.value?.profile && status.value.profile_count >= 2}
      <p class="user">{t('Utilisateur : {name}', { name: status.value.profile.name })} · <button class="link" onclick={() => goto('profile', 'utilisateurs')}>{t('changer')}</button></p>
    {/if}
    <div class="hint">
      <span class="key">{keyName(status.value?.dictation_label ?? 'Ctrl droit')}</span>
      <span>{t('maintenir pour dicter')}</span>
    </div>
  </div>
  <div class="wave" class:still={!waving} aria-hidden="true">
    {#each wave as h, i (i)}<span style="height: {Math.round(h * 100)}%; opacity: {0.35 + 0.6 * h}; animation-delay: {(-i * 0.37).toFixed(2)}s"></span>{/each}
  </div>
</div>

{#if showAssistant || (settings.value && !settings.value.setupDone && otherChains)}
  <div id="assistant">
    <Assistant onclose={() => { showAssistant = false; otherChains = false; void settings.load(); }} ongoto={(tab, anchor) => goto(tab, anchor)} />
  </div>
{:else if settings.value && !settings.value.setupDone}
  <!-- Premier lancement : bienvenue, installation, essai. « Choisir autrement » mène aux chaînes de l'assistant. -->
  <div id="assistant">
    <FirstLaunch onother={() => (otherChains = true)} onclose={() => { justFinished = true; void settings.load(); }} />
  </div>
{/if}

{#if settings.value?.setupDone && !showAssistant && (justFinished || settings.value.interfaceView === 'essential')}
  <!-- Après « Terminer » (premier contact § 3.3) : trois pages à découvrir, avec un lien vers chaque carte. Repliable, retenue par `Card`. -->
  <Card id="dashboard-pour-aller-plus-loin" title={t('Pour aller plus loin')} folded={!justFinished}>
    <p class="muted">{t('Scriibe marche déjà comme ça. Quand tu veux aller plus loin, trois pages t’attendent.')}</p>
    {#each GO_FURTHER as g (g.id)}
      <div class="further">
        <div class="what"><b>{t(goFurtherText[g.id].title)}</b><span class="muted">{t(goFurtherText[g.id].text)}</span></div>
        <button onclick={() => goto(g.tab, g.anchor)}>{t(goFurtherText[g.id].button)}</button>
      </div>
    {/each}
  </Card>
{/if}

{#if s}
  <div class="grid">
    <div class="card tile"><div class="muted">{t('Mots dictés')}</div><div class="n">{milliers(s.total_words, i18n.lang)}</div><div class="muted">{t('{n} dictée(s)', { n: s.dictations })}</div></div>
    <div class="card tile"><div class="muted">{t('Aujourd’hui')}</div><div class="n">{milliers(s.today_words, i18n.lang)}</div>
      <div class="muted" class:bad={s.today_change !== null && s.today_change < 0}>{s.today_change !== null ? t('{change} % par rapport à hier à la même heure', { change: (s.today_change >= 0 ? '+' : '') + s.today_change }) : t('rien hier à cette heure')}</div></div>
    <div class="card tile"><div class="muted">{t('Vitesse')}</div><div class="n">{s.average_wpm} <small>{t('mots/min')}</small></div><div class="muted">{t('en moyenne (au clavier : {n})', { n: s.typing_wpm })}</div></div>
    <div class="card tile"><div class="muted">{t('Temps gagné')}</div><div class="n">{spoken(s.time_saved)}</div><div class="muted">{t('par rapport à la frappe')}</div></div>
  </div>

  <div class="two" bind:clientWidth={pairWidth} style:grid-template-columns={layout.columns}>
    <Card help="measures" id="dashboard-mots-par-jour" title={t('Mots dictés par jour')}>
      {#if s.streak > 0}<div class="streak">🔥 {t('{n} jour(s) d’affilée', { n: s.streak })}</div>{/if}
      <p class="muted">{t('14 derniers jours. Les chiffres restent justes même si l’historique est limité dans le temps.')}</p>
      <div class="chart">
        {#each s.last_days as d, i (d.day)}
          <div class="col" title={t('{n} mots', { n: milliers(d.words, i18n.lang) })}>
            <div class="bar-v" style="height: {Math.round((d.words / tallest) * 100)}%"></div>
            <div class="muted day">{i % 2 === 0 ? shortDay(d.day) : ''}</div>
          </div>
        {/each}
      </div>
    </Card>

    {#if !layout.stacked}<SplitGrip share={layout.share} label={t('Largeur des cartes « Mots dictés par jour » et « Où je dicte »')} onchange={setSplit} />{/if}

    <Card help="measures" id="dashboard-ou-je-dicte" title={t('Où je dicte')}>
      <p class="muted">{t('Part des mots par appli')}</p>
      {#each s.top_apps as a (a.name)}
        <div class="app"><div class="line"><span>{a.name}</span><span class="pct">{Math.round(a.share * 100)} %</span></div><div class="share"><div style="width: {Math.round(a.share * 100)}%"></div></div></div>
      {:else}
        <p class="muted">{t('Pas encore de dictée.')}</p>
      {/each}
    </Card>
  </div>

  <Card help="measures" id="dashboard-dernieres-dictees" title={t('Dernières dictées')}>
    <div class="row head"><span class="muted">{t('Les cinq dernières, sur cet ordinateur.')}</span><button onclick={() => goto('history')} disabled={!recent.length}>{t('Tout voir')}</button></div>
    {#each recent as d (d.id)}
      <div class="recent">
        <span class="muted time">{new Date(d.date).toLocaleTimeString(i18n.locale, { hour: '2-digit', minute: '2-digit' })}</span>
        <div><span class="muted">{t('{app} · {n} mots', { app: d.app, n: d.words })}</span><div class="text">{d.has_text ? d.text : t('Texte non gardé (réglage de confidentialité)')}</div></div>
      </div>
    {:else}
      <p class="muted">{t('Maintiens {key} dans n’importe quelle appli et parle : ta première dictée apparaîtra ici.', { key: keyName(status.value?.dictation_label ?? 'Ctrl droit') })}</p>
    {/each}
  </Card>
{:else}
  <p class="muted">{t('Chargement…')}</p>
{/if}

<style>
  .banner { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 24px 28px; margin: 0 0 14px; border-radius: 20px; color: #fff; background: linear-gradient(135deg, var(--brand-deep), var(--brand) 55%, var(--brand-bright)); }
  .banner h1 { margin: 0 0 6px; font-size: 1.9rem; }
  .banner p { margin: 0 0 12px; opacity: .92; }
  .user { margin: 4px 0 8px; font-size: .9rem; }
  .link { all: unset; cursor: pointer; text-decoration: underline; }
  .link:focus-visible { outline: 2px solid var(--accent-ink); border-radius: 4px; }
  .hint { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; font-size: .9rem; }
  .key { background: #fff; color: var(--brand-deep); font-weight: 700; padding: 3px 10px; border-radius: 7px; }
  .wave { display: flex; align-items: center; gap: 6px; height: 90px; flex: none; }
  .wave span { display: block; width: 6px; border-radius: 3px; background: #fff; }
  /* L'onde ondule doucement (hauteur × 0,75 à 1, décalée d'une barre à l'autre, comme dans le film A v13) ; immobile si l'on préfère moins d'animation. */
  .wave span { animation: wave 2.6s ease-in-out infinite; transform-origin: center; }
  @keyframes wave { 0%, 100% { transform: scaleY(0.75); } 50% { transform: scaleY(1); } }
  .wave.still span { animation: none; }
  @media (prefers-reduced-motion: reduce) { .wave span { animation: none; } }
  .further { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px 16px; margin: 10px 0; }
  .further .what { display: flex; flex-direction: column; min-width: 0; flex: 1 1 260px; }
  .head { justify-content: space-between; margin: 0 0 6px; }
  .recent { display: flex; gap: 14px; padding: 8px 0; border-top: 1px solid var(--line); }
  .recent:first-of-type { border-top: 0; }
  .time { width: 46px; flex: none; font-variant-numeric: tabular-nums; }
  .text { overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 12px; margin-bottom: 14px; grid-auto-rows: 1fr; }
  .tile { margin: 0; padding: 14px 16px; }
  .n { font-size: 1.8rem; font-weight: 700; line-height: 1.2; }
  .n small { font-size: .8rem; font-weight: 400; color: var(--muted); }
  /* Colonnes calculées par `splitLayout` selon la largeur réelle de la paire (carte, poignée, carte ; ou une seule colonne). */
  .two { display: grid; column-gap: 0; align-items: stretch; }
  .two :global(.card) { margin: 0 0 14px; min-width: 0; }
  @media (max-width: 760px) { .wave { display: none; } }
  .streak { float: right; background: color-mix(in srgb, var(--warn) 15%, transparent); color: var(--warn); border-radius: 999px; padding: 2px 12px; font-size: .85rem; font-weight: 600; }
  .chart { display: flex; gap: 6px; align-items: flex-end; height: 140px; }
  .col { flex: 1; min-width: 0; height: 100%; display: flex; flex-direction: column; justify-content: flex-end; align-items: stretch; }
  .bar-v { background: var(--brand); border-radius: 4px 4px 0 0; min-height: 2px; }
  .day { text-align: center; font-size: .7rem; height: 1.2em; white-space: nowrap; overflow: hidden; }
  .app { margin: 10px 0; }
  .line { display: flex; justify-content: space-between; gap: 8px; font-weight: 600; font-size: .9rem; margin-bottom: 3px; }
  .line span:first-child { min-width: 0; overflow-wrap: anywhere; }
  .pct { flex: none; }
  .pct { color: var(--accent); }
  .share { height: 6px; background: var(--line); border-radius: 3px; overflow: hidden; }
  .share > div { height: 100%; background: var(--brand); }
</style>
