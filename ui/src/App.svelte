<script lang="ts">
  import { confirmBox, notice } from './lib/dialog.svelte';
  import { onMount } from 'svelte';
  import { api, STALE_FLAG } from './lib/api';
  import { status } from './lib/status.svelte';
  import { createKeyRelay } from './lib/keyrelay';
  import { nav } from './lib/nav.svelte';
  import { i18n, keyName, t } from './lib/i18n.svelte';
  import { settings } from './lib/settings.svelte';
  import { engineBusyMessage } from './lib/engineVersions';
  import { helpTab, tabGroups, type TabId } from './lib/tabs';
  import { activeGroupId, isMenuFolded, menuFoldKey, menuFoldsOf, toggleMenuGroup } from './lib/menuFolds';
  import { saveFold } from './lib/folds';
  import { view } from './lib/view.svelte';
  import { isAdvancedPage } from './lib/view';
  import { uiState } from './lib/uiState';
  import Dictate from './tabs/Dictate.svelte';
  import StylePage from './tabs/StylePage.svelte';
  import Commands from './tabs/Commands.svelte';
  import EnginesPage from './tabs/EnginesPage.svelte';
  import Profile from './tabs/Profile.svelte';
  import AppearancePage from './tabs/AppearancePage.svelte';
  import Data from './tabs/Data.svelte';
  import Measures from './tabs/Measures.svelte';
  import Dictionary from './tabs/Dictionary.svelte';
  import History from './tabs/History.svelte';
  import Dashboard from './tabs/Dashboard.svelte';
  import HelpPage from './tabs/HelpPage.svelte';
  import { logotype, shouldAnimate } from './lib/logotype';
  import { applyTheme, isDark } from './lib/theme';
  import Dialog from './components/Dialog.svelte';

  let stopped = $state(false);
  let logo = $derived(logotype(status.os, shouldAnimate(settings.value?.animatedLogo, !!settings.value, status.value?.reduced_motion)));
  let systemDark = $state(false);
  let dark = $derived(isDark(settings.value?.theme, systemDark));

  // Groupes repliés du menu : retenus avec les autres états d'affichage (`folds` de ui-state.json, clés `menu-…`).
  let menuFolds = $state<Record<string, boolean>>(menuFoldsOf(uiState.state.folds, tabGroups));
  let activeGroup = $derived(activeGroupId(tabGroups, nav.tab));

  function toggleGroup(groupId: string) {
    const next = toggleMenuGroup(menuFolds, groupId, activeGroup);
    const key = menuFoldKey(groupId);
    if (next[key] === menuFolds[key]) return;
    menuFolds = next;
    saveFold(key, next[key]);
  }

  function choose(id: TabId, anchor?: string) {
    void nav.go(id, anchor);
  }

  /** La bascule du menu : Essentiel ↔ Avancé, effet immédiat. Revenir à l'Essentiel depuis une page avancée mène à l'Accueil. */
  async function toggleView() {
    const next = view.essential ? 'advanced' : 'essential';
    const leaving = next === 'essential' && isAdvancedPage(nav.tab);
    if (await view.set(next) && leaving) void nav.go('dashboard');
  }

  async function quit() {
    if (!(await confirmBox(t('Quitter Scriibe ?'), { confirm: t('Quitter') }))) return;
    await api('quit', {});
    stopped = true;
  }

  // Le crochet clavier du système ne reçoit rien quand cette fenêtre a le focus : la page relaie ses touches (dicter dans le Dictionnaire…).
  const relay = createKeyRelay((body) => api('keys/page', body));
  const isEditable = (el: Element | null) =>
    !!el && (el instanceof HTMLTextAreaElement || (el instanceof HTMLInputElement && !['button', 'checkbox', 'radio', 'range', 'submit', 'reset', 'file', 'color'].includes(el.type)) || (el as HTMLElement).isContentEditable);
  const onKeyDown = (e: KeyboardEvent) => relay.down({ code: e.code, repeat: e.repeat, editable: isEditable(document.activeElement) });
  const onKeyUp = (e: KeyboardEvent) => relay.up(e);
  const onBlur = () => relay.blur();

  $effect(() => {
    document.documentElement.lang = i18n.lang;
  });

  $effect(() => applyTheme(document.documentElement, settings.value?.theme));

  onMount(() => {
    const scheme = window.matchMedia('(prefers-color-scheme: dark)');
    const followSystem = () => (systemDark = scheme.matches);
    followSystem();
    scheme.addEventListener('change', followSystem);
    status.start();
    void settings.load();
    // La page vient d'être rechargée parce que l'utilisateur actif avait changé (menu de l'icône, autre onglet) : ce qu'elle envoyait n'a pas été écrit.
    try {
      if (sessionStorage.getItem(STALE_FLAG)) {
        sessionStorage.removeItem(STALE_FLAG);
        void notice(t('L’utilisateur actif a changé : la page s’est rechargée et ce que tu venais de faire n’a pas été enregistré. Recommence si besoin.'));
      }
    } catch {
      /* pas de mémoire de session : pas de message */
    }
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('blur', onBlur);
      scheme.removeEventListener('change', followSystem);
    };
  });
</script>

<Dialog />

{#if stopped}
  <main class="stopped"><p>{t('Scriibe est arrêté. Tu peux fermer cette page.')}</p></main>
{:else}
  <div class="shell">
    <nav aria-label={t('Menu principal')}>
      <div class="brand"><img src={dark ? logo.dark : logo.light} alt="Scriibe" /></div>
      {#each tabGroups as group (group.label)}
        {@const folded = isMenuFolded(menuFolds, group.id, activeGroup)}
        <!-- Affichage Essentiel : les pages avancées ne sont pas au menu (sauf celle où l'on est, venue par un lien) ; un groupe sans page disparaît. -->
        {@const visible = group.tabs.filter((tab) => view.pageShown(tab.id) || nav.tab === tab.id)}
        {#if visible.length}
        <button class="group" aria-expanded={!folded} aria-controls={`menu-${group.id}`} title={folded ? t('Déplier') : t('Replier')} onclick={() => toggleGroup(group.id)}><span class="chevron" aria-hidden="true">{folded ? '▸' : '▾'}</span>{t(group.label)}</button>
        <div class="tabs" class:folded id={`menu-${group.id}`}>
          {#each visible as tab (tab.id)}
            <button class="nav" class:active={nav.tab === tab.id} aria-current={nav.tab === tab.id ? 'page' : undefined} onclick={() => choose(tab.id)}><span class="icon" aria-hidden="true">{tab.icon}</span>{t(tab.label)}{#if tab.id === 'data' && status.value?.update}<span class="new" title={t('Nouvelle version disponible')}>●</span>{/if}</button>
          {/each}
        </div>
        {/if}
      {/each}
      <div class="spacer"></div>
      <button class="nav view-toggle" onclick={toggleView} title={view.essential ? t('Afficher toutes les pages et toutes les cartes') : t('Ne garder que l’essentiel')}><span class="icon" aria-hidden="true">{view.essential ? '＋' : '－'}</span>{view.essential ? t('Afficher tout (affichage avancé)') : t('Revenir à l’essentiel')}</button>
      <button class="nav" class:active={nav.tab === helpTab.id} aria-current={nav.tab === helpTab.id ? 'page' : undefined} onclick={() => choose(helpTab.id)}><span class="icon" aria-hidden="true">{helpTab.icon}</span>{t(helpTab.label)}</button>
      {#if status.value}
        {@const a = status.activity}
        <div class="state" title={status.value.keys_error ?? ''}>
          <span class="dot" class:rec={a?.recording} class:busy={!a?.recording && a?.busy} class:off={!!status.value.keys_error}></span>
          <span>{a?.recording ? t('J’écoute…') : a?.busy ? t('Mise au propre…') : status.value.keys_error ? t('Touche indisponible') : t('Prêt · {key}', { key: keyName(status.value.dictation_label) })}</span>
        </div>
      {/if}
      {#if status.value?.update}
        <button class="nav news" onclick={() => choose('data', 'update-version')} title={status.value.update.title}>↑ {t('Nouvelle version disponible')}</button>
      {/if}
      <div class="muted version">{status.value ? t('version {version}', { version: status.value.version }) : ''}</div>
      <button class="nav" onclick={quit}>{t('Quitter Scriibe')}</button>
    </nav>
    <main>
      {#if status.failed}
        <div class="card bad">{status.os === 'macos' ? t('Scriibe ne répond plus. Relance-le depuis l’icône de la barre des menus.') : status.value?.os === 'linux' ? t('Scriibe ne répond plus. Relance-le depuis la liste des applications.') : t('Scriibe ne répond plus. Relance-le depuis l’icône de la zone de notification.')}</div>
      {/if}
      {#if engineBusyMessage(status.activity?.engine_busy, t)}
        <div class="card engine-busy" role="alert" data-testid="engine-busy"><b class="warn">⚠ {engineBusyMessage(status.activity?.engine_busy, t)}</b></div>
      {/if}
      {#each status.value?.config_problems ?? [] as problem (problem.file)}
        <div class="card bad">
          {problem.reason === 'newer'
            ? t('Le fichier {file} vient d’une version plus récente de Scriibe : Scriibe n’y écrit rien pour ne pas l’abîmer. Mets Scriibe à jour.', { file: problem.file })
            : t('Le fichier {file} est illisible : Scriibe n’y écrit plus rien (tes changements ne sont pas enregistrés) tant qu’il n’est pas réparé ou supprimé.', { file: problem.file })}
          {#if problem.backup}{t('Une copie a été mise de côté : {backup}.', { backup: problem.backup })}{/if}
        </div>
      {/each}
      {#if view.essential && isAdvancedPage(nav.tab)}
        <div class="card advanced-page">{t('Réglage avancé')} · <button class="linkbtn" onclick={() => void view.set('advanced')}>{t('Tout afficher')}</button></div>
      {/if}
      {#if nav.tab === 'dashboard'}<Dashboard goto={choose} />
      {:else if nav.tab === 'history'}<History />
      {:else if nav.tab === 'dictate'}<Dictate />
      {:else if nav.tab === 'style'}<StylePage />
      {:else if nav.tab === 'dictionary'}<Dictionary />
      {:else if nav.tab === 'commands'}<Commands />
      {:else if nav.tab === 'engines'}<EnginesPage />
      {:else if nav.tab === 'profile'}<Profile />
      {:else if nav.tab === 'appearance'}<AppearancePage />
      {:else if nav.tab === 'data'}<Data />
      {:else if nav.tab === 'measures'}<Measures />
      {:else if nav.tab === 'help'}<HelpPage />
      {/if}
    </main>
  </div>
{/if}

<style>
  /* Une carte montrée par un lien (ancre) et le défilement au clavier (PageUp, Espace, Tab) s'arrêtent sous l'en-tête fixe de la page (et sous la recherche de l'Aide). */
  :global(html) { scroll-padding-top: calc(var(--page-head, 0px) + var(--help-search, 0px) + 8px); }
  .shell { display: flex; min-height: 100vh; }
  nav { width: 210px; flex: none; background: var(--side); border-right: 1px solid var(--line); padding: 14px 10px; display: flex; flex-direction: column; gap: 2px; position: sticky; top: 0; height: 100vh; }
  .brand { display: block; padding: 4px 10px 12px; }
  .brand img { display: block; width: 100%; height: auto; }
  .nav { text-align: left; border: 0; background: transparent; padding: 8px 10px; border-radius: 8px; }
  .nav:hover { background: var(--line); }
  .nav.active { background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  .icon { display: inline-block; width: 1.6em; }
  .group { display: flex; align-items: center; gap: 4px; width: 100%; text-align: left; border: 0; background: transparent; border-radius: 8px; padding: 10px 10px 2px; font-size: .72rem; font-weight: 600; letter-spacing: .04em; text-transform: uppercase; color: var(--muted); }
  .group:hover { color: var(--text, inherit); }
  .chevron { display: inline-block; width: 1em; }
  .tabs { display: flex; flex-direction: column; gap: 2px; }
  .tabs.folded { display: none; }
  .new { color: var(--warn); margin-left: 6px; font-size: .7rem; }
  .spacer { flex: 1; }
  .state { display: flex; align-items: center; gap: 8px; padding: 4px 10px; font-size: .82rem; color: var(--muted); }
  .dot { width: 8px; height: 8px; flex: none; border-radius: 50%; background: var(--ok); opacity: .55; }
  .dot.rec { background: var(--rec); opacity: 1; }
  .dot.busy { background: var(--warn); opacity: 1; }
  .dot.off { background: var(--bad); opacity: 1; }
  .news { color: var(--accent); font-size: .85rem; font-weight: 600; }
  .view-toggle { font-size: .85rem; color: var(--muted); }
  .advanced-page { color: var(--muted); font-size: .88rem; margin-bottom: 14px; }
  .linkbtn { all: unset; cursor: pointer; color: var(--accent); text-decoration: underline; }
  .linkbtn:focus-visible { outline: 2px solid var(--accent); border-radius: 4px; }
  .version { padding: 4px 10px; font-size: .78rem; word-break: break-all; }
  /* Tous les onglets (cartes comprises) suivent la largeur de la fenêtre. */
  main { flex: 1; min-width: 0; padding: 20px; }
  main.stopped { padding: 40px; }
  /* L'en-tête de page remonte de 20 px sur le bandeau : sans cette marge il en mordrait 6 (20 − 14 de la carte). */
  main > :global(.card.bad) { margin-bottom: 20px; }
  main > .engine-busy { margin-bottom: 20px; }
  /* Entre deux bandeaux, l'écart reste celui des cartes (14 px) : seul le dernier compense l'en-tête (enquête M9). */
  main > :global(.card.bad:has(+ .card.bad)) { margin-bottom: 14px; }
  @media (max-width: 640px) {
    .shell { flex-direction: column; }
    /* Une seule bande qui défile de côté, au lieu de treize boutons sur plusieurs lignes. */
    nav { width: auto; height: auto; position: static; flex-direction: row; flex-wrap: nowrap; overflow-x: auto; padding: 8px 10px; }
    .nav { flex: none; white-space: nowrap; padding: 8px; }
    .spacer, .version, .state, .brand, .group { display: none; }
    /* Bande de côté : les titres de groupe n'y sont pas, donc rien n'y est replié. */
    .tabs, .tabs.folded { display: contents; }
  }
</style>
