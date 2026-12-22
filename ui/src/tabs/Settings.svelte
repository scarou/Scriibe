<script lang="ts">
  import { modeBesideIconLabel } from '../lib/barIcon';
  import Card from '../components/Card.svelte';
  import { notice } from '../lib/dialog.svelte';
  import HelpButton from '../components/HelpButton.svelte';
  import { api } from '../lib/api';
  import { base, taille } from '../lib/format';
  import { fitOf, groupChoices, selectable, type LlamaChoice } from '../lib/modelChoice';
  import { onMount, untrack } from 'svelte';
  import KeyPicker from '../components/KeyPicker.svelte';
  import LanguePacks from '../components/LanguePacks.svelte';
  import { colors, positions, styles } from '../lib/appearance';
  import { nav } from '../lib/nav.svelte';
  import { i18n, keyName, t, tx } from '../lib/i18n.svelte';
  import { idleOptions } from '../lib/idle';
  import { engineVersionLine } from '../lib/engineVersion';
  import { engineGroups, isLocalAddress, offlineView } from '../lib/offline';
  import UnslothCatalog from '../components/UnslothCatalog.svelte';
  import { settings } from '../lib/settings.svelte';
  import { speechEngineList, speechEngineName, transcriptionLocal } from '../lib/speech';
  import { status } from '../lib/status.svelte';
  import { view } from '../lib/view.svelte';

  /** Les cartes à montrer : chaque page du menu en prend ses cartes (Dicter, Moteurs, Profil, Apparence, Données et système). */
  let { section }: { section: 'dictation' | 'identity' | 'engines' | 'keys' | 'places' | 'appearance' } = $props();

  let s = $derived(status.value);
  /** Le nom d'un moteur « avancé » dans le sélecteur (la liste des avancés vient de Rust : `advanced_engines`). */
  function advancedLabel(id: string): string {
    return id === 'lmStudio' ? t('LM Studio (sur cet ordinateur)') : id === 'unsloth' ? t('Unsloth Desktop (sur cet ordinateur)') : id === 'ollama' ? t('Ollama (sur cet ordinateur)') : id;
  }
  let osName = $derived(status.os);
  let v = $derived(settings.value);
  // Sélecteur GGUF : essayés, adaptés, puis non adaptés avec leur raison (règle des 6 Go, `crates/engines/src/library.rs`).
  let ggufChoices = $derived<LlamaChoice[]>(s?.llama.choices ?? (s?.llama.models ?? []).map((path) => ({ path, size: null, fit: 'fits' as const, own: true })));
  let ggufGroups = $derived(groupChoices(ggufChoices, v?.llamaCppModel ?? ''));
  // Le menu natif (Mac) n'affiche pas d'infobulle : une copie lue dans le dossier choisi se distingue par son nom.
  function choiceName(m: LlamaChoice): string {
    return m.own ? base(m.path) : t('{name} (dossier choisi)', { name: base(m.path) });
  }
  function unfitLabel(m: LlamaChoice): string {
    const name = choiceName(m);
    if (m.fit === 'too-big') return t('{name} — trop gros ({size}) : trop lent pour une dictée', { name, size: taille(m.size ?? 0, i18n.lang) });
    if (m.fit === 'split') return t('{name} — modèle en plusieurs fichiers, non pris en charge', { name });
    return t('{name} — pas encore téléchargé (iCloud ou OneDrive)', { name });
  }
  let devices = $state<{ value: string; label: string }[]>([]);
  let listing = $state(false);
  let keyInput = $state({ deepgram: '', openrouter: '', unsloth: '' });
  let modelDraft = $state<string | null>(null);
  let urlDraft = $state<string | null>(null);
  let local = $state<{ models: string[]; status: string }>({ models: [], status: '' });

  /** Les langues dictées : les trois livrées, celles que la personne a ajoutées (dossier des langues : leur nom est écrit dans leur langue), puis « plusieurs langues ». */
  let languages = $derived([
    { id: 'fr', label: tx('Français'), native: false },
    { id: 'en', label: tx('Anglais'), native: false },
    { id: 'es', label: tx('Espagnol'), native: false },
    ...i18n.languages.filter((l) => !['fr', 'en', 'es'].includes(l.code)).map((l) => ({ id: l.code, label: l.name, native: true })),
    { id: 'multi', label: tx('Plusieurs langues'), native: false },
  ]);
  const translations = [
    { id: 'en', label: tx('Anglais') },
    { id: 'es', label: tx('Espagnol') },
    { id: 'de', label: tx('Allemand') },
    { id: 'it', label: tx('Italien') },
    { id: 'pt', label: tx('Portugais (Brésil)') },
  ];

  onMount(() => void settings.load());

  /** LM Studio et Ollama : le moteur du réglage, la clé de son modèle et celle de son adresse. */
  let localEngine = $derived(
    v?.cleanupEngine === 'lmStudio'
      ? { id: 'lmStudio', name: 'LM Studio', model: 'lmStudioModel', url: 'lmStudioURL' }
      : v?.cleanupEngine === 'ollama'
        ? { id: 'ollama', name: 'Ollama', model: 'ollamaModel', url: 'ollamaURL' }
        : v?.cleanupEngine === 'unsloth'
          ? { id: 'unsloth', name: 'Unsloth Desktop', model: 'unslothModel', url: 'unslothUrl' }
          : null,
  );
  let localModel = $derived(localEngine && v ? String(v[localEngine.model] ?? '') : '');
  /** Les moteurs de transcription (liste de `api/status`) et si le choisi garde la voix sur cet ordinateur. */
  let engines = $derived(s && v ? speechEngineList(s, v.transcriptionEngine) : []);
  let transcriptionIsLocal = $derived(transcriptionLocal(engines, v?.transcriptionEngine ?? ''));
  /** Un moteur indisponible, grisé s'il n'est pas déjà celui qui est choisi (le choisi reste sélectionné, avec sa raison dessous). */
  let engineReasons = $derived(
    engines.filter((e) => !e.available && e.reason && !(e.id === v?.transcriptionEngine && offline.transcriptionRefused)),
  );
  /** « Hors ligne strict » : ce qui est grisé ou signalé. */
  let offline = $derived(
    offlineView(
      !!v?.strictOffline,
      transcriptionIsLocal,
      v?.cleanupEngine ?? '',
      localEngine && v ? String(v[localEngine.url] ?? '') : null,
    ),
  );

  /** La liste des modèles du serveur (réponse tardive d'un autre moteur : ignorée). */
  async function refreshLocal() {
    const engine = localEngine;
    if (!engine) return;
    local = { models: [], status: t('Recherche du serveur {name}…', { name: engine.name }) };
    const out = await api<{ models: string[]; status: string }>('local-models', { engine: engine.id });
    if (localEngine?.id !== engine.id) return;
    local = { models: out.models, status: out.status };
    // Unsloth : un réglage vide veut dire « le modèle chargé dans Unsloth » (Scriibe ne choisit ni ne charge rien).
    if (!localModel && out.models.length && engine.id !== 'unsloth') await settings.change({ [engine.model]: out.models[0] });
  }

  /** Relit la liste quand le moteur ou son adresse change (et seulement alors, pas à chaque réglage). */
  let localId = $derived(localEngine?.id ?? '');
  let localAddress = $derived(localEngine && v ? String(v[localEngine.url] ?? '') : '');
  $effect(() => {
    void localAddress;
    if (localId && section === 'engines') untrack(() => void refreshLocal());
  });

  /** Joue un son au volume des réglages (le serveur le fait jouer par le système). */
  function playSound(name: string) {
    if (name && name !== 'Aucun') void api('sounds/play', { name, volume: v?.soundVolume ?? 0.5 });
  }

  /** « Choisir un fichier… » : la boîte d'ouverture de Windows, pour un modèle Whisper rangé ailleurs. */
  async function chooseWhisperFile() {
    const out = await api<{ ok: boolean; path?: string | null; error?: string }>('pick-file', { kind: 'whisper' });
    if (!out.ok) void notice(out.error ?? t('réglage refusé'));
    else if (out.path) await settings.change({ whisperModelPath: out.path });
  }

  async function saveKey(kind: 'deepgram' | 'openrouter' | 'unsloth') {
    const out = await api('keys', { kind, value: keyInput[kind] });
    keyInput[kind] = '';
    if (!out.ok) void notice(out.error ?? t('réglage refusé'));
    await status.refresh();
  }

  /** « Jamais », « 30 min », « 2 h » (un ancien réglage en heures rondes). */
  function idleText(m: number): string {
    return m === 0 ? t('Jamais') : m > 60 && m % 60 === 0 ? t('{n} h', { n: m / 60 }) : t('{n} min', { n: m });
  }

  async function listDevices() {
    listing = true;
    const out = await api<{ lines: string[] }>('llama/devices');
    for (const line of out.lines) {
      const m = /^(\w+\d+):\s*(.*)$/.exec(line.trim());
      if (m && !devices.some((d) => d.value === m[1])) devices.push({ value: m[1], label: `${m[1]} — ${m[2]}` });
    }
    listing = false;
  }

  let deviceChoices = $derived.by(() => {
    const list = [{ value: '', label: t('Automatique (toutes les cartes)') }, { value: 'none', label: t('Processeur seulement') }, ...devices];
    if (v && !list.some((d) => d.value === v.llamaDevice)) list.push({ value: v.llamaDevice, label: v.llamaDevice });
    return list;
  });
</script>

{#if s && v}
  {#if section === 'appearance'}
  <Card help="indicator" id="theme" title={t('Apparence de la fenêtre')} intro={t('Claire, sombre, ou celle du système (Automatique). Elle ne change que la fenêtre de Scriibe.')}>
    <label>{t('Apparence :')}
      <select value={v.theme} onchange={(e) => settings.change({ theme: e.currentTarget.value as never })}>
        <option value="auto">{t('Automatique (apparence du système)')}</option>
        <option value="light">{t('Claire')}</option>
        <option value="dark">{t('Sombre')}</option>
      </select>
    </label>
  </Card>

  <Card help="indicator" id="logo-anime" title={t('Animations')} intro={t('Le curseur du logo, en haut de la barre latérale, clignote lentement, et l’onde du bandeau de l’Accueil ondule doucement. Décoche pour les garder fixes. Ils restent fixes aussi quand le système demande de réduire les animations.')}>
    <label><input type="checkbox" checked={v.animatedLogo !== false} onchange={(e) => settings.change({ animatedLogo: e.currentTarget.checked })} />
      {t('Logo animé')}</label>
    <label><input type="checkbox" checked={v.animatedWave !== false} onchange={(e) => settings.change({ animatedWave: e.currentTarget.checked })} />
      {t('Onde animée de l’Accueil')}</label>
  </Card>

  <Card help="dictate" id="langue" title={t('Langue de l’interface')} intro={t('Celle des menus et des textes de Scriibe. Elle ne change ni la langue que tu dictes ni la langue de traduction.')}>
    <label>{t('Langue :')}
      <select value={v.uiLanguage} onchange={(e) => settings.change({ uiLanguage: e.currentTarget.value as never })}>
        <option value="auto">{t('Automatique (celle du système)')}</option>
        {#each i18n.languages as language (language.code)}
          <option value={language.code}>{language.name}</option>
        {/each}
      </select>
    </label>
  </Card>

  <Card id="affichage" title={t('Affichage')} intro={t('« Essentiel » montre ce qu’il faut pour dicter ; « Avancé » montre tout (moteurs, modes et commandes personnels, mesures, emplacements). Rien n’est supprimé en passant de l’un à l’autre, et un lien vers un réglage masqué l’affiche.')}>
    <label>{t('Affichage :')}
      <select value={view.mode} onchange={(e) => void view.set(e.currentTarget.value === 'essential' ? 'essential' : 'advanced')}>
        <option value="essential">{t('Essentiel')}</option>
        <option value="advanced">{t('Avancé')}</option>
      </select>
    </label>
  </Card>

  <LanguePacks />
  {/if}

  {#if section === 'engines'}
  <Card id="moteurs" title={t('Transcription et mise au propre')} help="privacy" intro={t('Où passent ta voix et ton texte : « Local » veut dire sur cet ordinateur, sans Internet ; « Cloud », chez un service en ligne. Le local reste la priorité ; le cloud sert de dépannage quand l’ordinateur est trop lent.')}>
    <p class="summary"><b>{t('Ce qui tourne quand tu dictes :')}</b>
      {t('transcription')} {speechEngineName(v.transcriptionEngine)} ({transcriptionIsLocal ? t('Local') : t('Cloud')})
      · {t('mise au propre')} {v.cleanupEngine === 'none' ? t('aucune') : v.cleanupEngine === 'openRouter' ? t('Cloud') : t('Local')}</p>
    <div class="setting stack">
      <label><input type="checkbox" checked={!!v.strictOffline} onchange={(e) => settings.change({ strictOffline: e.currentTarget.checked })} />
        {t('Hors ligne strict')}</label>
      <p class={v.strictOffline ? 'warn' : 'muted'}>{t('Rien ne sort de cet ordinateur : ni Deepgram ni OpenRouter, ni LM Studio ou Ollama à une adresse qui n’est pas celle de cet ordinateur, ni vérification automatique de version. Aucune connexion vers Internet : téléchargements, recherches et mises à jour sont refusés tant que la case est cochée.')}</p>
      {#if offline.transcriptionRefused}<p class="warn">{t('Hors ligne strict : Deepgram est un service en ligne, la dictée sera refusée. Choisis Whisper, ou décoche l’option.')}</p>{/if}
      {#if offline.cleanupRefused}<p class="warn">{t('Hors ligne strict : OpenRouter est un service en ligne, la mise au propre sera refusée. Choisis un moteur local, ou décoche l’option.')}</p>{/if}
    </div>
    <div class="row">
      <button onclick={() => nav.openAssistant()} title={t('Mesure l’ordinateur et propose les moteurs qui lui conviennent')}>{t('Relancer l’assistant')}</button>
      <button onclick={() => nav.openHelp('start')}>{t('À quoi servent ces choix ?')}</button>
    </div>
    <p class="muted">{t('La transcription est le moteur qui transforme ta voix en texte. Whisper tourne sur cet ordinateur (ta voix reste sur cet ordinateur) ; Deepgram est un service en ligne, utile sur un ordinateur peu puissant.')}</p>
    <div class="row">
      <label>{t('Transcription :')}
        <select value={v.transcriptionEngine} onchange={(e) => settings.change({ transcriptionEngine: e.currentTarget.value as never })}>
          {#each engines as e (e.id)}
            {@const name = e.id === 'whisper' ? t('Whisper (sur cet ordinateur)') : e.id === 'deepgram' ? t('Deepgram (cloud)') : speechEngineName(e.id)}
            {@const blocked = !e.available && e.id !== v.transcriptionEngine}
            <option value={e.id} disabled={blocked || (!e.local && offline.disableOnlineTranscription && e.id !== v.transcriptionEngine)}>{blocked ? t('{label} — indisponible', { label: name }) : name}</option>
          {/each}
        </select>
      </label>
      {#if v.transcriptionEngine === 'whisper'}
        <label>{t('Modèle Whisper :')}
          <select value={v.whisperModelPath} onchange={(e) => settings.change({ whisperModelPath: e.currentTarget.value })}>
            <option value="">{t('(automatique : le meilleur trouvé)')}</option>
            {#if v.whisperModelPath && !s.whisper.models.includes(v.whisperModelPath)}<option value={v.whisperModelPath}>{base(v.whisperModelPath)}</option>{/if}
            {#each s.whisper.models as m (m)}<option value={m}>{base(m)}</option>{/each}
          </select>
        </label>
        <button onclick={chooseWhisperFile}>{t('Choisir un fichier…')}</button>
      {:else}
        <label>{t('Modèle Deepgram :')}
          <select value={v.transcriptionModel} onchange={(e) => settings.change({ transcriptionModel: e.currentTarget.value })}>
            <option value="nova-3">{t('nova-3 (le plus précis)')}</option>
            <option value="nova-2">{t('nova-2 (secours)')}</option>
          </select>
        </label>
      {/if}
    </div>
    {#if !transcriptionIsLocal}<p class="warn" data-testid="online-voice">{t('Ta voix part chez {engine}, un service en ligne.', { engine: speechEngineName(v.transcriptionEngine) })}</p>{/if}
    {#each engineReasons as e (e.id)}<p class="muted" data-testid="engine-reason">{speechEngineName(e.id)} : {t(e.reason ?? '')}</p>{/each}
    {#if v.transcriptionEngine === 'whisper'}
      {#if engineVersionLine(s.whisper.engine, t)}<p class="muted" data-testid="whisper-version">{engineVersionLine(s.whisper.engine, t)}</p>{/if}
      <div class="row">
        <label>{t('Libérer Whisper au repos :')}
          <select value={String(v.whisperIdleMinutes)} onchange={(e) => settings.change({ whisperIdleMinutes: Number(e.currentTarget.value) })}>
            {#each idleOptions(v.whisperIdleMinutes) as m (m)}<option value={String(m)}>{idleText(m)}</option>{/each}
          </select>
        </label>
      </div>
      <p class="muted">
        {v.whisperIdleMinutes === 0
          ? t('Whisper reste en mémoire (environ 1 Go) tant que Scriibe tourne.')
          : t('Sans dictée pendant {n} min, Whisper s’arrête et rend sa mémoire ; il revient à l’appui de la touche (environ 1 s, pendant que tu parles).', { n: v.whisperIdleMinutes })}
      </p>
    {/if}
    <p class="muted">{t('La mise au propre est le modèle d’IA qui applique le mode choisi : il retire les « euh » et ponctue (voir {page:style}). llama.cpp, LM Studio, Unsloth Desktop ou Ollama le font tourner sur cet ordinateur ; OpenRouter donne accès en ligne à de plus gros modèles.')}</p>
    <div class="row">
      <label>{t('Mise au propre :')}
        <select value={v.cleanupEngine} onchange={(e) => settings.change({ cleanupEngine: e.currentTarget.value as never })}>
          <option value="none">{t('Aucune (transcription littérale)')}</option>
          <option value="llamaCpp">{t('llama.cpp (sur cet ordinateur)')}</option>
          <option value="openRouter" disabled={offline.disableOpenRouter}>{offline.disableOpenRouter ? t('{label} — refusé en hors ligne strict', { label: t('OpenRouter (cloud)') }) : t('OpenRouter (cloud)')}</option>
          {#if view.advancedEnginesShown()}
          <optgroup label={t('Avancé · applis de modèles')}>
            {#each engineGroups(s?.advanced_engines).advanced as id (id)}<option value={id}>{advancedLabel(id)}</option>{/each}
          </optgroup>
          {/if}
        </select>
      </label>
      {#if v.cleanupEngine === 'llamaCpp'}
        <label>{t('Modèle GGUF :')}
          <select value={v.llamaCppModel} onchange={(e) => settings.change({ llamaCppModel: e.currentTarget.value })}>
            <option value="">{t('(automatique : le meilleur trouvé)')}</option>
            {#if ggufGroups.outside}<option value={ggufGroups.outside}>{t('{name} (hors liste : fichier introuvable)', { name: base(ggufGroups.outside) })}</option>{/if}
            {#if ggufGroups.tried.length}
              <optgroup label={t('Essayés avec Scriibe')}>
                {#each ggufGroups.tried as m (m.path)}<option value={m.path}>{t('{name} — essayé', { name: choiceName(m) })}</option>{/each}
              </optgroup>
            {/if}
            {#if ggufGroups.fits.length}
              <optgroup label={t('Adaptés à Scriibe')}>
                {#each ggufGroups.fits as m (m.path)}<option value={m.path}>{choiceName(m)}</option>{/each}
              </optgroup>
            {/if}
            {#if ggufGroups.others.length}
              <optgroup label={t('Non adaptés')}>
                {#each ggufGroups.others as m (m.path)}<option value={m.path} disabled={!selectable(m.fit)}>{unfitLabel(m)}</option>{/each}
              </optgroup>
            {/if}
          </select>
        </label>
      {/if}
    </div>
    {#if v.cleanupEngine === 'llamaCpp' && v.llamaCppModel}
      <p class="muted">{t('Fichier : {path}', { path: v.llamaCppModel })}</p>
    {/if}
    {#if v.cleanupEngine === 'llamaCpp' && fitOf(ggufChoices, v.llamaCppModel) === 'too-big'}
      <p class="muted">{t('Ce modèle dépasse 6 Go : trop lent pour une dictée (plusieurs secondes, voire plus). Un modèle « adapté » est conseillé.')}</p>
    {/if}
    {#if localEngine}
      <p class="muted"><b>{t('Avancé')}</b> · {t('Moteurs avancés : ils passent par une autre appli (LM Studio, Unsloth Desktop, Ollama) que tu installes et règles toi-même ; llama.cpp, intégré à Scriibe, suffit pour commencer.')}</p>
      <div class="row">
        <label>{t('Modèle {name} :', { name: localEngine.name })}
          <select value={localModel} onchange={(e) => settings.change({ [localEngine.model]: e.currentTarget.value })}>
            {#if !localModel}<option value="">{localEngine.id === 'unsloth' ? t('(le modèle chargé dans Unsloth Desktop)') : t('Choisir un modèle')}</option>
            {:else if !local.models.includes(localModel)}<option value={localModel}>{localModel}</option>{/if}
            {#each local.models as m (m)}<option value={m}>{m}</option>{/each}
          </select>
        </label>
        <button onclick={refreshLocal}>{t('Actualiser')}</button>
      </div>
      <p class="muted">{t(local.status)}</p>
      {#if localEngine.id === 'unsloth'}<UnslothCatalog changed={refreshLocal} />{/if}
      <div class="row">
        <label>{t('Adresse du serveur :')}
          <input type="text" style="width: 18em" value={urlDraft ?? String(v[localEngine.url] ?? '')} oninput={(e) => (urlDraft = e.currentTarget.value)}
            onchange={async (e) => { await settings.change({ [localEngine.url]: e.currentTarget.value.trim() }); urlDraft = null; }} />
        </label>
      </div>
      {#if localEngine.id === 'unsloth'}
        {#if !isLocalAddress(localAddress)}<p class="warn">{t('Unsloth Desktop : seule l’adresse de cet ordinateur (localhost ou 127.0.0.1) est acceptée, car la clé n’est jamais envoyée ailleurs.')}</p>{/if}
        <div class="row">
          <b style="min-width: 7em">{t('Clé d’Unsloth Desktop')}</b>
          {#if s.keys.unsloth}<span class="ok">{t('✔ présente')}</span>{:else}<span class="muted">{t('absente')}</span>{/if}
          <input type="password" class="grow" placeholder={t('Colle la clé ici')} autocomplete="off" bind:value={keyInput.unsloth} />
          <button onclick={async () => { await saveKey('unsloth'); await refreshLocal(); }} disabled={!keyInput.unsloth}>{t('Enregistrer')}</button>
        </div>
        <p class="muted">{t('Crée la clé dans Unsloth Desktop (Réglages → clés d’API), puis colle-la ici. Scriibe la garde dans le coffre du système, jamais dans un fichier. Il ne charge ni ne décharge aucun modèle : charge le tien dans Unsloth Desktop.')}</p>
      {:else if offline.remoteAddress}<p class="warn">{t('Hors ligne strict : cette adresse n’est pas celle de cet ordinateur, le moteur sera refusé. Utilise localhost ou 127.0.0.1, ou décoche l’option.')}</p>{/if}
    {/if}
    {#if v.cleanupEngine === 'openRouter'}
      <div class="row">
        <label>{t('Modèle OpenRouter :')}
          <input type="text" style="width: 22em" value={modelDraft ?? v.cleanupModel} oninput={(e) => (modelDraft = e.currentTarget.value)}
            onchange={async (e) => { await settings.change({ cleanupModel: e.currentTarget.value }); modelDraft = null; }} />
        </label>
      </div>
    {/if}
    {#if s.rewrite?.available && s.rewrite.needsConsent}
      <p class="muted">{t('L’accord pour envoyer une sélection à ce moteur (reformulation) se donne dans {carte:commandes-reformulation}.')} <button onclick={() => nav.go('commands', 'commandes-reformulation')}>{t('Voir')}</button></p>
    {/if}
    {#if v.cleanupEngine === 'llamaCpp'}
      {#if engineVersionLine(s.llama.engine, t)}<p class="muted" data-testid="llama-version">{engineVersionLine(s.llama.engine, t)}</p>{/if}
      <div class="row">
        <label>{t('Carte graphique :')}
          <select value={v.llamaDevice} onchange={(e) => settings.change({ llamaDevice: e.currentTarget.value })}>
            {#each deviceChoices as d (d.value)}<option value={d.value}>{d.label}</option>{/each}
          </select>
        </label>
        <button onclick={listDevices} disabled={listing}>{listing ? t('Recherche…') : t('Lister les cartes')}</button>
      </div>
      <div class="row">
        <label>{t('Garder le modèle chargé :')}
          <select value={String(v.llamaIdleMinutes)} onchange={(e) => settings.change({ llamaIdleMinutes: Number(e.currentTarget.value) })}>
            {#each idleOptions(v.llamaIdleMinutes) as m (m)}<option value={String(m)}>{idleText(m)}</option>{/each}
          </select>
        </label>
      </div>
    {/if}
  </Card>
  {/if}

  {#if section === 'dictation'}
  <Card id="dictee" title={t('Dictée')} help="dictate" intro={t('Comment tu dictes : tu maintiens la touche, tu parles, tu relâches, et le texte se colle là où est ton curseur. Les sons confirment le début et la fin, sans regarder l’écran.')}>
    {#if s?.gnome_shortcut}
      <div class="procedure">
      <p>{t('Sous GNOME (Wayland), tu dictes avec un raccourci de GNOME : {shortcut}. GNOME n’accepte pas une touche seule comme Ctrl droit : il faut une combinaison avec une touche ordinaire (une lettre, une flèche, Espace). Pour le changer : Paramètres de GNOME → Applications → Scriibe → Raccourcis clavier, puis relance Scriibe.', { shortcut: keyName(s.gnome_shortcut) })}</p>
      <p>{s.gnome_translate_shortcut ? t('Pour dicter et traduire : {shortcut}. Pour le changer : Paramètres de GNOME → Applications → Scriibe → Raccourcis clavier (une fenêtre « Raccourcis globaux » s’ouvre), puis relance Scriibe.', { shortcut: keyName(s.gnome_translate_shortcut) }) : t('Pas encore de raccourci de traduction : relance Scriibe, GNOME t’en fera choisir un.')}</p>
      </div>
    {:else}
      <KeyPicker kinds={['dictation', 'translate']} />
      <div class="setting stack">
        <label><input type="checkbox" checked={v.handsFree} onchange={(e) => settings.change({ handsFree: e.currentTarget.checked })} />
          {t('Mains libres : un appui court lance la dictée, un second appui l’arrête')}</label>
        <p class="muted">{t('L’appui maintenu marche comme avant. Échap annule la dictée en cours. Ne s’applique pas à une combinaison de touches de modification seules (Maj gauche, Ctrl + Alt…).')}</p>
      </div>
    {/if}
    <div class="setting">
      <label>{t('Langue dictée :')}
        <select value={v.language} onchange={(e) => settings.change({ language: e.currentTarget.value as never })}>
          {#each languages as l (l.id)}<option value={l.id}>{l.native ? l.label : t(l.label)}</option>{/each}
        </select>
      </label>
    </div>
    <div class="setting">
      <label>{t('Traduire vers :')}
        <select value={v.translationLanguage} onchange={(e) => settings.change({ translationLanguage: e.currentTarget.value as never })}>
          {#each translations as l (l.id)}<option value={l.id}>{t(l.label)}</option>{/each}
        </select>
      </label>
    </div>
    <div class="settings-group">
      {#each [{ key: 'startSoundName', label: tx('Son au début') }, { key: 'endSoundName', label: tx('Son à la fin') }] as snd (snd.key)}
        {@const current = String(v[snd.key] ?? 'Aucun')}
        <div class="setting">
        <label>{t(snd.label)} :
          <select value={current} onchange={(e) => { void settings.change({ [snd.key]: e.currentTarget.value }); playSound(e.currentTarget.value); }}>
            <option value="Aucun">{t('Aucun')}</option>
            {#each s.sounds as n (n)}<option value={n}>{n}</option>{/each}
          </select>
        </label>
        <button onclick={() => playSound(current)} disabled={current === 'Aucun'} title={t('Écouter')}>▶</button>
        </div>
      {/each}
    </div>
    <div class="setting">
      <label>{t('Volume des sons :')}
        <input type="range" min="0.05" max="1" step="0.05" value={v.soundVolume} onchange={async (e) => { await settings.change({ soundVolume: Number(e.currentTarget.value) }); playSound(String(v.startSoundName)); }} />
        {Math.round(v.soundVolume * 100)} %
      </label>
    </div>
    <div class="setting">
      <label>{t('Micro :')}
        <select value={v.microphoneUID} onchange={(e) => settings.change({ microphoneUID: e.currentTarget.value })}>
          <option value="">{t('Celui du système')}</option>
          {#each s.microphone_list as m (m.uid)}<option value={m.uid}>{m.label}</option>{/each}
        </select>
      </label>
    </div>
    <div class="setting">
      <label><input type="checkbox" checked={v.pauseMedia} onchange={(e) => settings.change({ pauseMedia: e.currentTarget.checked })} />
        {t('Mettre en pause la musique ou la vidéo pendant la dictée')}</label>
    </div>
    <div class="setting">
      <label><input type="checkbox" checked={v.restoreClipboard} onchange={(e) => settings.change({ restoreClipboard: e.currentTarget.checked })} />
        {t('Remettre le presse-papiers d’avant après le collage')}</label>
    </div>
  </Card>
  {/if}

  {#if section === 'appearance'}
  <Card id="indicateur" title={t('Apparence de l’indicateur')} help="indicator" intro={osName === 'macos' ? t('L’icône de la barre des menus change toujours de couleur. La pastille à l’écran ajoute l’état de la dictée, le niveau du micro et les alertes, sans jamais prendre le focus.') : osName === 'linux' ? t('L’icône de la barre du haut change de couleur, sur les bureaux qui l’affichent. La pastille à l’écran ajoute l’état de la dictée, le niveau du micro et les alertes, sans jamais prendre le focus.') : t('L’icône près de l’horloge change toujours de couleur. La pastille à l’écran ajoute l’état de la dictée, le niveau du micro et les alertes, sans jamais prendre le focus.')}>
    <div class="row">
      <label><input type="checkbox" checked={v.overlayEnabled} onchange={(e) => settings.change({ overlayEnabled: e.currentTarget.checked })} />
        {t('Afficher la pastille à l’écran')}</label>
    </div>
    {#if modeBesideIconLabel(osName)}
    <div class="row">
      <label><input type="checkbox" checked={v.menuBarMode === true} onchange={(e) => settings.change({ menuBarMode: e.currentTarget.checked })} />
        {modeBesideIconLabel(osName)}</label>
    </div>
    {:else if osName === 'windows'}
    <p class="muted">{t('Le mode actif et l’état se lisent dans l’infobulle de l’icône : laisse la souris dessus.')}</p>
    {/if}
    <div class="row">
      <label>{t('Style :')}
        <select value={v.captureStyle} onchange={(e) => settings.change({ captureStyle: e.currentTarget.value as never })}>
          {#each styles as o (o.id)}<option value={o.id}>{t(o.label)}</option>{/each}
        </select>
      </label>
      <label>{t('Position :')}
        <select value={v.capturePosition} onchange={(e) => settings.change({ capturePosition: e.currentTarget.value as never })}>
          {#each positions as o (o.id)}<option value={o.id}>{t(o.label)}</option>{/each}
        </select>
      </label>
      <label>{t('Couleur :')}
        <select value={v.captureColor} onchange={(e) => settings.change({ captureColor: e.currentTarget.value as never })}>
          {#each colors as o (o.id)}<option value={o.id}>{t(o.label)}</option>{/each}
        </select>
      </label>
    </div>
    <div class="row">
      <label>{t('Couleur en commande :')}
        <select value={v.captureCommandColor ?? 'pink'} onchange={(e) => settings.change({ captureCommandColor: e.currentTarget.value as never })}>
          {#each colors as o (o.id)}<option value={o.id}>{t(o.label)}</option>{/each}
        </select>
      </label>
      <label>{t('Couleur en traduction :')}
        <select value={v.captureTranslationColor ?? 'orange'} onchange={(e) => settings.change({ captureTranslationColor: e.currentTarget.value as never })}>
          {#each colors as o (o.id)}<option value={o.id}>{t(o.label)}</option>{/each}
        </select>
      </label>
    </div>
    <p class="muted">{t('Pendant une dictée de commande (« ›_ ») ou une traduction (« A→ »), la pastille prend ces couleurs et montre ce signe. Une commande dictée avec la touche de traduction garde la couleur de commande et montre « ›_ A→ ».')}</p>
    <div class="row">
      <label>{t('Transparence :')}
        <input type="range" min="0.3" max="1" step="0.05" value={v.captureOpacity} onchange={(e) => settings.change({ captureOpacity: Number(e.currentTarget.value) })} />
        {Math.round(v.captureOpacity * 100)} %
      </label>
      <button onclick={() => api('overlay/preview', {})} disabled={!v.overlayEnabled}>{t('Aperçu')}</button>
    </div>
    <div class="row">
      <label>{t('Durée des messages :')}
        <input type="range" min="3" max="30" step="1" value={v.messageSeconds ?? 10} onchange={(e) => settings.change({ messageSeconds: Number(e.currentTarget.value) })} />
        {t('{n} s', { n: Math.round(v.messageSeconds ?? 10) })}
      </label>
    </div>
    <p class="muted">{t('Temps pendant lequel la pastille garde un message à lire (texte copié sans être collé, conseil, refus). Une erreur de commande ou de dictée reste affichée jusqu’à la croix. Un clic sur un message qui cite une carte ouvre cette carte dans Scriibe.')}</p>
  </Card>
  {/if}

  {#if section === 'identity'}
  <Card id="profil-personne" title={t('Prénom et genre')} help="profile" intro={t('Ce que Scriibe sait de la personne qui dicte : son prénom pour la salutation, son genre pour accorder les textes réécrits.')}>
    <div class="setting">
      <label>{t('Prénom dans la salutation :')}
        <input type="text" value={v.firstName ?? ''} placeholder={status.value?.first_name ?? ''} maxlength="40" onchange={(e) => settings.change({ firstName: e.currentTarget.value.trim() })} />
      </label>
      <p class="muted">{t('L’Accueil te salue par ce prénom. Laissé vide, Scriibe prend celui du compte de l’ordinateur.')}</p>
    </div>
    <div class="setting">
      <label>{t('Genre de la personne qui dicte :')}
        <select value={v.speakerGender ?? 'unspecified'} onchange={(e) => settings.change({ speakerGender: e.currentTarget.value as never })}>
          <option value="unspecified">{t('Non précisé')}</option>
          <option value="masculine">{t('Masculin')}</option>
          <option value="feminine">{t('Féminin')}</option>
        </select>
      </label>
      <p class="muted">{t('Sert aux modes qui réécrivent (Apaisé, Soutenu, modes professionnels) pour accorder ce qui te concerne : « je me sens délaissé » ou « délaissée ». Sans effet sur Simple et Littéral.')}</p>
    </div>
  </Card>
  {/if}

  {#if section === 'keys'}
  <Card id="cles" title={t('Comptes en ligne')} help="privacy" intro={t('Seulement pour les services en ligne : une clé est ton identifiant chez Deepgram ou OpenRouter. Avec Whisper et un modèle local, tout reste sur cet ordinateur et aucune clé n’est utile.')}>
    <p class="muted">{osName === 'macos' ? t('Les clés sont gardées dans le trousseau du Mac, jamais affichées ni écrites dans le journal.') : osName === 'linux' ? t('Sous Linux, les clés sont gardées dans le trousseau du bureau (Secret Service, par l’outil secret-tool du paquet libsecret-tools), jamais affichées ni écrites dans le journal. Sans trousseau, rien n’est enregistré : donne-les par des variables d’environnement (DEEPGRAM_API_KEY, OPENROUTER_API_KEY) avant de lancer Scriibe.') : t('Les clés sont gardées dans le Gestionnaire d’identifiants de Windows, jamais affichées ni écrites dans le journal.')}</p>
    {#each [{ id: 'deepgram', label: 'Deepgram' }, { id: 'openrouter', label: 'OpenRouter' }] as k (k.id)}
      {@const id = k.id as 'deepgram' | 'openrouter'}
      <div class="row">
        <b style="min-width: 7em">{k.label}</b>
        {#if s.keys[id]}<span class="ok">{t('✔ présente')}</span>{:else}<span class="muted">{t('absente')}</span>{/if}
        <input type="password" class="grow" placeholder={t('Colle la clé ici')} autocomplete="off" bind:value={keyInput[id]} />
        <button onclick={() => saveKey(id)} disabled={!keyInput[id]}>{t('Enregistrer')}</button>
      </div>
    {/each}
  </Card>
  {/if}

  {#if section === 'places'}
  <Card help="privacy" id="reglages-emplacements" title={t('Emplacements')}>
    <div class="muted">{t('Réglages : {path}', { path: s.paths.settings })}<br />{t('Modèles : {path}', { path: s.paths.models })}<br />{t('Journal : {path}', { path: s.paths.log })}</div>
  </Card>
  {/if}
{:else}
  <p class="muted">{t('Chargement…')}</p>
{/if}

<style>
  /* Une ligne de réglage comme dans Scribe : le libellé à gauche, la commande à droite, un filet entre deux lignes. */
  .setting { display: flex; align-items: center; gap: 10px; padding: 9px 0; border-top: 1px solid var(--line); }
  .setting label { flex: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .setting label:has(input[type='checkbox']) { justify-content: flex-start; }
  .setting.stack { flex-direction: column; align-items: stretch; gap: 4px; }
  .setting.stack p { margin: 0; }
  .settings-group { display: contents; }
  /* La procédure des touches de raccourci (GNOME) : un bloc sobre, fond teinté d'accent et filet complet, texte à l'encre pleine. */
  .procedure { margin: 4px 0 10px; padding: 8px 12px; border: 1px solid var(--accent); border-radius: 8px; background: var(--accent-soft); }
  .procedure p { margin: 0; }
  .procedure p + p { margin-top: 6px; }
  .summary { margin: 4px 0 8px; padding: 6px 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--bg); }
</style>
