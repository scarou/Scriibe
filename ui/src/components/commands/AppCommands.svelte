<script lang="ts">
  import Card from '../Card.svelte';
  import { api } from '../../lib/api';
  import { settings } from '../../lib/settings.svelte';
  import { i18n, t } from '../../lib/i18n.svelte';
  import '../commands/commands.css';
  import { onMount } from 'svelte';
  import { addRefusal, APP_LIMITS, isOff, takenMessage, snippetPhraseMessage, namesOf, nameTaker, nameOf, labelOf, type AppsView, type Check, type VoiceApp } from './shared';
  import CommandSwitch from './CommandSwitch.svelte';

  let v = $derived(settings.value);
  let drafts = $state<Record<string, string>>({});
  let errors = $state<Record<string, string>>({});
  type Installed = { id: string; name: string };
  let voiceApps = $derived((v?.voiceApps ?? []) as VoiceApp[]);
  let installed = $state<Installed[]>([]);
  let installedLoaded = $state(false);
  let appDraft = $state({ appId: '', phrase: '' });
  let appError = $state('');
  let view = $state<AppsView | null>(null);
  const openers = $derived(view?.openers ?? []);
  const nextAppId = () => 'appli.' + (Math.max(0, ...voiceApps.map((a) => Number(a.id.split('.')[1]) || 0)) + 1);

  async function loadInstalled() {
    try {
      installed = (await api<{ apps: Installed[] }>('installed-apps')).apps;
      installedLoaded = true;
    } catch {
      installedLoaded = false;
    }
  }

  /** Les phrases calculées et les doublons écartés : relus à chaque changement des applications ou des mots d'ouverture. */
  async function loadView() {
    try {
      view = (await api<{ apps: AppsView }>('commands')).apps;
    } catch {
      view = null;
    }
  }
  $effect(() => {
    void JSON.stringify(v?.voiceApps);
    void JSON.stringify(v?.voiceAppOpeners);
    void loadView();
  });

  /** L'application choisie dans la liste, et ce qu'on dirait pour l'ouvrir (son nom est proposé d'office). */
  const chosen = $derived(installed.find((a) => a.id === appDraft.appId));
  const alreadyListed = $derived(chosen ? voiceApps.find((a) => a.appId === chosen.id) : undefined);
  /** L'application de la liste qui se dit déjà par le nom proposé : les phrases de la nouvelle seraient toutes écartées. */
  const takenBy = $derived(chosen && !alreadyListed ? nameTaker(voiceApps, chosen.name) : undefined);
  const previewPhrases = $derived(chosen ? openers.slice(0, 3).map((o) => o + ' ' + chosen.name) : []);

  async function addApp() {
    const app = chosen;
    if (!app) {
      appError = t('Choisis une application installée.');
      return;
    }
    if (alreadyListed) {
      appError = t('Cette application est déjà dans la liste (« {name} »).', { name: alreadyListed.name });
      return;
    }
    if (takenBy) {
      appError = t('« {name} » sert déjà à l’application « {app} ».', { name: app.name, app: takenBy.name });
      return;
    }
    // Aucune phrase à écrire : l'application se dit par les mots d'ouverture et son nom ; les phrases libres s'ajoutent ensuite sur sa carte.
    appError = '';
    await settings.change({ voiceApps: [...voiceApps, { id: nextAppId(), name: app.name, appId: app.id, phrases: [] }] });
    appDraft = { appId: '', phrase: '' };
  }

  const updateApp = (id: string, patch: Partial<VoiceApp>) => settings.change({ voiceApps: voiceApps.map((a) => (a.id === id ? { ...a, ...patch } : a)) });
  const removeApp = (id: string) => settings.change({ voiceApps: voiceApps.filter((a) => a.id !== id) });

  async function addAppPhrase(a: VoiceApp) {
    const key = a.id + ':phrase';
    const typed = (drafts[key] ?? '').trim();
    if (!typed) return;
    const check = await api<Check>('commands/validate-phrase', { id: a.id, lang: i18n.lang, phrase: typed });
    if (!check.ok) {
      errors[key] = check.error === 'taken' ? takenMessage(check.other) : snippetPhraseMessage();
      return;
    }
    errors[key] = '';
    drafts[key] = '';
    if (!a.phrases.some((p) => p.toLowerCase() === check.phrase!.toLowerCase())) await updateApp(a.id, { phrases: [...a.phrases, check.phrase!] });
  }

  async function addName(a: VoiceApp) {
    const key = a.id + ':name';
    const typed = (drafts[key] ?? '').trim().replace(/\s+/g, ' ');
    if (!typed) return;
    drafts[key] = '';
    const names = namesOf(a);
    // Un nom déjà dit pour une autre application ferait écarter ses phrases : on le refuse en disant à qui il sert.
    const other = nameTaker(voiceApps, typed, a.id);
    if (other) {
      errors[key] = t('« {name} » sert déjà à l’application « {app} ».', { name: typed, app: other.name });
      drafts[key] = typed;
      return;
    }
    // Doublon, trop long ou trop de noms : un message, jamais un refus silencieux.
    const refusal = addRefusal('name', typed, names);
    if (refusal) {
      errors[key] = t(refusal, { word: typed, max: APP_LIMITS.name, count: APP_LIMITS.names });
      drafts[key] = typed;
      return;
    }
    errors[key] = '';
    await updateApp(a.id, { names: [...names, typed] });
  }

  const removeName = (a: VoiceApp, i: number) => updateApp(a.id, { names: namesOf(a).filter((_, j) => j !== i) });

  const customOpeners = $derived(v?.voiceAppOpeners != null);
  const setOpeners = (list: string[] | null) => settings.change({ voiceAppOpeners: list });

  async function addOpener() {
    // Tant que la liste n'est pas lue, ajouter un mot remplacerait les mots proposés par ce seul mot.
    if (!view) return;
    const typed = (drafts['openers'] ?? '').trim().replace(/\s+/g, ' ');
    if (!typed) return;
    const refusal = addRefusal('opener', typed, openers);
    if (refusal) {
      openerError = t(refusal, { word: typed, max: APP_LIMITS.opener, count: APP_LIMITS.openers });
      return;
    }
    openerError = '';
    drafts['openers'] = '';
    await setOpeners([...openers, typed]);
  }

  let openerError = $state('');

  /** Pourquoi une phrase calculée est écartée : ce qui la détient déjà. */
  function conflictMessage(c: { phrase: string; taken_by: string; taken_name: string | null }) {
    if (c.taken_by === 'signe') return t('Phrase écartée : « {phrase} » est un signe dicté.', { phrase: c.phrase });
    return t('Phrase écartée : « {phrase} » sert déjà à « {name} ».', { phrase: c.phrase, name: nameOf(c.taken_by) ?? t(labelOf(c.taken_by)) });
  }

  /** Une phrase calculée gardée mais qui commence comme une commande à complément : dite avec un reste, elle l'emporte sur cette commande. */
  function shadowMessage(c: { phrase: string; command: string }) {
    return t('Attention : « {phrase} » commence comme la commande « {name} » ; dite avec un complément, c’est cette application qui s’ouvre.', {
      phrase: c.phrase,
      name: nameOf(c.command) ?? t(labelOf(c.command))
    });
  }

  /** Quelques phrases calculées en exemple, pour que la personne voie ce qu'elle peut dire. */
  function examples(id: string): string {
    const list = view?.calculated[id] ?? [];
    return list.length > 0 ? ' — ' + list.slice(0, 3).map((p) => '« ' + p + ' »').join(', ') + (list.length > 3 ? '…' : '') : '';
  }

  onMount(() => void loadInstalled());
</script>

<Card id="commandes-applications" title={t('Mes applications')} help="commands">
<div class="vc">
    <p class="muted">{t('Choisis une application installée sur cet ordinateur : dite sous la touche de commande avec un mot d’ouverture (« ouvre Safari »), elle s’ouvre. Seules les applications de cette liste peuvent s’ouvrir, sans rien d’autre (ni commande, ni option). Cette liste reste sur cet ordinateur : elle n’est pas exportée avec l’utilisateur.')}</p>
    <div class="command">
      <div class="head"><b>{t('Mots d’ouverture communs')}</b></div>
      <p class="muted nomargin">{t('Chaque mot d’ouverture se combine avec chaque nom d’application : « ouvre » + « Safari » donne « ouvre Safari ». Modifier cette liste vaut aussitôt pour toutes les applications.')}</p>
      <div class="chips">
        {#each openers as o, i (o)}
          <span class="chip">{o}<button class="x" title={t('Retirer')} onclick={() => setOpeners(openers.filter((_, j) => j !== i))}>×</button></span>
        {/each}
        <input type="text" class="phrase" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" placeholder={t('Ajouter un mot d’ouverture')} bind:value={drafts['openers']} disabled={!view} maxlength={APP_LIMITS.opener} oninput={() => (openerError = '')} onkeydown={(e) => e.key === 'Enter' && addOpener()} />
        <button onclick={addOpener} disabled={!view || !(drafts['openers'] ?? '').trim()}>{t('Ajouter')}</button>
        {#if customOpeners}<button class="link" onclick={() => setOpeners(null)}>{t('Rétablir les mots proposés')}</button>{/if}
      </div>
      {#if openerError}<p class="error nomargin">{openerError}</p>{/if}
    </div>
    {#each voiceApps as a (a.id)}
      <div class="command" class:off={isOff(a.id)}>
        <div class="head">
          <b>{a.name}</b>
          <button class="link" onclick={() => removeApp(a.id)}>{t('Supprimer')}</button>
          <CommandSwitch id={a.id} />
        </div>
        <div class="langrow">
          <span class="lang muted">{t('Noms à dire')}</span>
          <div class="chips">
            {#each namesOf(a) as name, i (name)}
              <span class="chip">{name}<button class="x" title={namesOf(a).length < 2 ? t('Un nom au moins') : t('Retirer')} disabled={namesOf(a).length < 2} onclick={() => removeName(a, i)}>×</button></span>
            {/each}
            <input type="text" class="phrase" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" placeholder={t('Ajouter un nom (ex. : le traitement de texte)')} bind:value={drafts[a.id + ':name']} maxlength={APP_LIMITS.name} onkeydown={(e) => e.key === 'Enter' && addName(a)} />
            <button onclick={() => addName(a)} disabled={!(drafts[a.id + ':name'] ?? '').trim()}>{t('Ajouter')}</button>
          </div>
        </div>
        {#if view?.calculated[a.id]}<p class="muted nomargin">{t('Phrases obtenues : {count}', { count: view.calculated[a.id].length })}{examples(a.id)}</p>{/if}
        {#if errors[a.id + ':name']}<p class="error nomargin">{errors[a.id + ':name']}</p>{/if}
        {#each (view?.conflicts ?? []).filter((c) => c.app === a.id).slice(0, 5) as c, i (c.phrase + ':' + i)}<p class="error nomargin">{conflictMessage(c)}</p>{/each}
        {#each (view?.shadowing ?? []).filter((c) => c.app === a.id).slice(0, 5) as c, i (c.phrase + ':' + i)}<p class="error nomargin">{shadowMessage(c)}</p>{/each}
        <div class="langrow">
          <span class="lang muted">{t('Phrases')}</span>
          <div class="chips">
            {#each a.phrases as phrase, i (phrase)}
              <span class="chip">{phrase}<button class="x" title={t('Retirer')} onclick={() => updateApp(a.id, { phrases: a.phrases.filter((_, j) => j !== i) })}>×</button></span>
            {/each}
            <input type="text" class="phrase" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" placeholder={t('Ajouter une phrase')} bind:value={drafts[a.id + ':phrase']} onkeydown={(e) => e.key === 'Enter' && addAppPhrase(a)} />
            <button onclick={() => addAppPhrase(a)} disabled={!(drafts[a.id + ':phrase'] ?? '').trim()}>{t('Ajouter')}</button>
          </div>
        </div>
        {#if errors[a.id + ':phrase']}<p class="error">{errors[a.id + ':phrase']}</p>{/if}
        {#if installedLoaded && !installed.some((x) => x.id === a.appId)}<p class="error">{t('Cette application n’est plus installée : la phrase ne l’ouvrira pas.')}</p>{/if}
      </div>
    {/each}
    {#if voiceApps.length === 0}<p class="muted">{t('Aucune application pour l’instant.')}</p>{/if}
    <div class="command newcommand">
      <div class="head"><b>{t('Nouvelle application')}</b></div>
      <div class="chips">
        <select aria-label={t('Application installée')} bind:value={appDraft.appId}>
          <option value="">{t('Choisir une application…')}</option>
          {#each installed as a (a.id)}<option value={a.id}>{a.name}</option>{/each}
        </select>
        <button onclick={addApp} disabled={!chosen || !!alreadyListed || !!takenBy}>{t('Ajouter l’application')}</button>
      </div>
      {#if chosen && alreadyListed}<p class="error nomargin">{t('Cette application est déjà dans la liste (« {name} »).', { name: alreadyListed.name })}</p>
      {:else if chosen && takenBy}<p class="error nomargin">{t('« {name} » sert déjà à l’application « {app} ».', { name: chosen.name, app: takenBy.name })}</p>
      {:else if chosen}<p class="muted nomargin">{t('Nom à dire : « {name} » (modifiable ensuite). Exemples : {examples}', { name: chosen.name, examples: previewPhrases.map((p) => '« ' + p + ' »').join(', ') })}</p>{/if}
      {#if appError}<p class="error nomargin">{appError}</p>{/if}
    </div>

</div>
</Card>
