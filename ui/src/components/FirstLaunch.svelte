<script lang="ts">
  // Accueil du premier lancement (premier contact § 3.3, écrans 1 à 3), tant que `setupDone` est faux : bienvenue et « Tout installer »,
  // installation en cours, essai de dictée. « Choisir autrement » ouvre les chaînes de l'assistant actuel (`Assistant.svelte`).
  import { onDestroy, onMount } from 'svelte';
  import { api, type HistoryItem } from '../lib/api';
  import { notice } from '../lib/dialog.svelte';
  import { i18n, keyName, t, tx } from '../lib/i18n.svelte';
  import { settings } from '../lib/settings.svelte';
  import { status } from '../lib/status.svelte';
  import { taille } from '../lib/format';
  import type { Assistant } from '../lib/assistant';
  import {
    installPhase, itemPercent, receivedDictation, totalPercent, trialActions, TRIAL_HINT_AFTER_MS,
    type InstallState, type Plan,
  } from '../lib/firstLaunch';
  import Card from './Card.svelte';
  import CppRuntimeAlert from './CppRuntimeAlert.svelte';
  import Permissions from './Permissions.svelte';

  let { onother, onclose }: { onother: () => void; onclose: () => void } = $props();

  type Step = 'welcome' | 'installing' | 'trial';
  let step = $state<Step>('welcome');
  let machine = $state<Assistant['machine'] | null>(null);
  let plan = $state<Plan | null>(null);
  let planError = $state('');
  let install = $state<InstallState | null>(null);
  let starting = $state(false);

  let strictOffline = $derived(!!settings.value?.strictOffline);
  let phase = $derived(plan ? installPhase(plan, install) : 'running');
  let key = $derived(keyName(status.value?.dictation_label ?? ''));

  const dictationLanguages = $derived([
    { id: 'fr', label: tx('Français'), native: false },
    { id: 'en', label: tx('Anglais'), native: false },
    { id: 'es', label: tx('Espagnol'), native: false },
    ...i18n.languages.filter((l) => !['fr', 'en', 'es'].includes(l.code)).map((l) => ({ id: l.code, label: l.name, native: true })),
    { id: 'multi', label: tx('Plusieurs langues'), native: false },
  ]);

  async function loadPlan() {
    planError = '';
    const out = await api<Plan | { ok: false; error: string }>('premier-lancement/plan', {});
    if (out.ok) plan = out;
    else planError = out.error;
  }

  /** « Tout installer » : la liste est l'accord (P7). La chaîne conseillée est d'abord appliquée aux réglages, puis tout est téléchargé. */
  async function installAll() {
    if (!plan || starting) return;
    starting = true;
    try {
      const applied = await api('assistant/apply', { chain: plan.chain, finish: false });
      if (!applied.ok) return void (await notice(applied.error));
      await settings.load();
      await download();
    } finally {
      starting = false;
    }
  }

  async function download() {
    if (!plan) return;
    const out = await api('premier-lancement/installer', { chain: plan.chain, confirmed: true });
    if (!out.ok) return void (await notice(out.error));
    step = 'installing';
    await poll();
  }

  async function poll() {
    install = await api<InstallState>('premier-lancement/etat');
    if (install?.busy === false && plan && installPhase(plan, install) === 'done') await status.refresh();
  }

  /** « Réessayer » : la même demande ; ce qui est déjà là est sauté, la reprise `.part` continue le reste. */
  async function retry() {
    if (starting) return;
    starting = true;
    try {
      await download();
    } finally {
      starting = false;
    }
  }

  // — Écran 3 : essai de dictée —
  let before = new Set<string>();
  let received = $state<HistoryItem | null>(null);
  let trialSince = $state(0);
  let now = $state(Date.now());
  let hint = $derived(!received && step === 'trial' && now - trialSince >= TRIAL_HINT_AFTER_MS);
  let actions = $derived(trialActions(!!received));

  async function startTrial() {
    const list = await api<{ items: HistoryItem[] }>('history');
    before = new Set(list.items.map((d) => d.id));
    received = null;
    trialSince = Date.now();
    now = trialSince;
    step = 'trial';
  }

  async function watchTrial() {
    const list = await api<{ items: HistoryItem[] }>('history');
    received = receivedDictation(list.items, before) as HistoryItem | null;
  }

  /** « Terminer » comme « Passer l'essai » : le serveur refuse tant qu'il manque un moteur ou un modèle de transcription (`assistant::unfinished`). */
  async function finish() {
    const out = await api('assistant/finish', {});
    if (!out.ok) return void (await notice(out.error));
    onclose();
  }

  let timer: ReturnType<typeof setInterval> | undefined;
  onMount(async () => {
    void status.refresh();
    machine = (await api<Assistant>('assistant')).machine;
    if (!strictOffline) await loadPlan();
    const state = await api<InstallState>('premier-lancement/etat');
    if (state.busy) {
      install = state;
      step = 'installing';
    }
    timer = setInterval(() => {
      now = Date.now();
      if (step === 'installing') void poll();
      else if (step === 'trial' && !received) void watchTrial();
    }, 1000);
  });
  onDestroy(() => clearInterval(timer));
</script>

<Card id="accueil-premier-lancement" accent title={step === 'welcome' ? t('Bienvenue dans Scriibe') : step === 'installing' ? t('Installation en cours') : t('Essaie maintenant')}>
  {#if step === 'welcome'}
    <p>{t('Maintiens une touche, parle, relâche : ton texte s’écrit, propre, là où tu écris.')}</p>
    <div class="langs">
      <label>{t('Langue de l’interface :')}
        <select value={settings.value?.uiLanguage ?? 'auto'} onchange={(e) => settings.change({ uiLanguage: e.currentTarget.value as never })}>
          <option value="auto">{t('Automatique (celle du système)')}</option>
          {#each i18n.languages as language (language.code)}<option value={language.code}>{language.name}</option>{/each}
        </select>
      </label>
      <label>{t('Langue dictée :')}
        <select value={settings.value?.language ?? 'fr'} onchange={(e) => settings.change({ language: e.currentTarget.value as never })}>
          {#each dictationLanguages as l (l.id)}<option value={l.id}>{l.native ? l.label : t(l.label)}</option>{/each}
        </select>
      </label>
    </div>
    {#if machine}
      <p class="muted">{t('Ton ordinateur :')} <b>{t('{n} cœurs', { n: machine.physical_cores })}</b>, <b>{t('{n} Go', { n: machine.ram_gb })}</b> {t('de mémoire')}. {t('Conseillé : tout sur cet ordinateur, rien n’est envoyé sur Internet.')}</p>
    {/if}

    {#if strictOffline}
      <p class="alert">{t('Hors ligne strict : télécharger un modèle va sur Internet (Hugging Face). Décoche « Hors ligne strict » ({page:engines}) le temps de l\'installer, puis recoche-la.')}</p>
    {:else if planError}
      <p class="alert">{planError}</p>
      <div class="row"><button onclick={loadPlan}>{t('Réessayer')}</button></div>
    {:else if !plan}
      <p class="muted">{t('Préparation de la liste…')}</p>
    {:else}
      <p>{plan.to_install > 0 ? t('Voici ce qui sera installé sur cet ordinateur :') : t('Tout est déjà installé sur cet ordinateur :')}</p>
      <ul class="items">
        {#each plan.items as i (i.id)}
          <li>{t(i.label)} <span class="muted">— {taille(i.size, i18n.lang)}, {i.source}{i.verified ? ` · ${t('vérifié')}` : ''}{i.present ? ` · ${t('déjà installé')}` : ''}</span></li>
        {/each}
      </ul>
    {/if}

    <div class="row">
      {#if plan && plan.to_install === 0 && !strictOffline}
        <button class="primary" onclick={() => void installAll()} disabled={starting}>{t('Continuer')}</button>
      {:else}
        <button class="primary" onclick={() => void installAll()} disabled={strictOffline || !plan || starting}>
          {plan ? t('Tout installer ({size})', { size: taille(plan.to_install, i18n.lang) }) : t('Tout installer (taille en cours de calcul…)')}
        </button>
      {/if}
    </div>
    <p class="links">
      <button class="link" onclick={onother}>{t('Choisir autrement')}</button>
    </p>
  {:else if step === 'installing'}
    <CppRuntimeAlert />
    <p class="muted">{t('Tu peux continuer pendant ce temps.')}</p>
    {#if plan}
      <div class="line total"><b>{t('Total')}</b><span>{totalPercent(plan, install)} %</span></div>
      <div class="bar"><div style="width: {totalPercent(plan, install)}%"></div></div>
      {#each plan.items as i (i.id)}
        {@const st = install?.items[i.id]}
        <div class="line"><span>{t(i.label)}</span><span class="muted">{st?.state === 'failed' ? t('échec') : i.present || st?.state === 'done' ? t('✔ installé') : st?.state === 'running' ? `${itemPercent(i, st)} %` : t('en attente')}</span></div>
        <div class="bar"><div style="width: {itemPercent(i, st)}%"></div></div>
        {#if st?.state === 'failed'}<p class="alert">{st.error ? t(st.error) : t('Le téléchargement a échoué.')}</p>{/if}
      {/each}
    {:else}
      <p class="muted">{t('Préparation de la liste…')}</p>
    {/if}

    <!-- Bloc « Autorisations » (3c) : micro, surveillance de l'entrée, accessibilité sur Mac ; micro sur Windows ; fenêtres de GNOME sur Linux. -->
    <Permissions />

    <div class="row">
      {#if phase === 'failed'}<button class="primary" onclick={() => void retry()} disabled={starting}>{t('Réessayer')}</button>{/if}
      <button class="primary" onclick={() => void startTrial()} disabled={phase !== 'done'}>{t('Passer à l’essai')}</button>
    </div>
  {:else}
    <CppRuntimeAlert />
    <p>{t('Clique ici, maintiens {key}, dis « Bonjour, je teste Scriibe. », relâche.', { key })}</p>
    <textarea class="trial" rows="3" value={received?.text ?? ''} placeholder={t('Ton texte dicté apparaîtra ici.')} aria-label={t('Zone d’essai de la dictée')}></textarea>
    {#if received}
      <p class="ok">{t('C’est réussi ! Maintenant, dicte où tu veux : Notes, Mail, Word…')}</p>
    {:else if hint}
      <p class="alert">{t('Rien reçu pour l’instant. Causes probables : une autorisation manquante (micro, clavier), le micro choisi, ou un moteur qui ne démarre pas.')}</p>
      <div class="row"><button onclick={() => (step = 'installing')}>{t('Revoir l’installation et les autorisations')}</button></div>
    {/if}
    <div class="row">
      {#if actions.finish}<button class="primary" onclick={() => void finish()}>{t('Terminer')}</button>{/if}
      {#if actions.skip}<button onclick={() => void finish()}>{t('Passer l’essai')}</button>{/if}
    </div>
  {/if}
</Card>

<style>
  .langs { display: flex; flex-wrap: wrap; gap: 16px; margin: 10px 0; }
  .items { margin: 6px 0 10px; padding-left: 20px; }
  .items li { margin: 3px 0; }
  .alert { color: var(--warn); font-weight: 600; }
  .links { margin: 8px 0 0; font-size: 0.9rem; }
  .link { all: unset; cursor: pointer; text-decoration: underline; color: var(--muted); }
  .link:focus-visible { outline: 2px solid var(--accent); border-radius: 4px; }
  .line { display: flex; justify-content: space-between; gap: 8px; margin: 10px 0 3px; font-size: 0.9rem; }
  .line.total { font-size: 1rem; }
  .trial { width: 100%; box-sizing: border-box; margin: 8px 0; font: inherit; }
</style>
