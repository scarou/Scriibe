<script lang="ts">
  import PageHeader from '../components/PageHeader.svelte';
  import { onMount } from 'svelte';
  import OverlayView, { type View } from '../overlay/OverlayView.svelte';
  import HelpAbout from '../components/HelpAbout.svelte';
  import HelpInline from '../components/HelpInline.svelte';
  import HelpSearchBox from '../components/HelpSearchBox.svelte';
  import { parseBlocks, parseInline, resolve, type HelpContext, type HelpDoc } from '../lib/aide';
  import { loadHelp } from '../lib/aideLoad';
  import { helpSearch } from '../lib/helpSearch.svelte';
  import { i18n, keyName, t, tx } from '../lib/i18n.svelte';
  import type { HelpId } from '../lib/help';
  import { nav } from '../lib/nav.svelte';
  import { settings } from '../lib/settings.svelte';
  import { speechEngineList, transcriptionLocal } from '../lib/speech';
  import { status } from '../lib/status.svelte';

  /** L'Aide : le texte vient de `langues/<code>/aide.md` (Markdown, voir `lib/aide.ts`) ; cette page le range en rubriques, le cherche et l'adapte au système et aux réglages. */
  let doc = $state<HelpDoc | null>(null);
  $effect(() => {
    const code = i18n.lang;
    let live = true;
    void loadHelp(code).then((found) => {
      if (live && found) doc = found;
    });
    return () => {
      live = false;
    };
  });

  let s = $derived(status.value);
  let v = $derived(settings.value);
  let sections = $derived(doc?.sections ?? []);
  /** La rubrique ouverte ; si le texte n'a pas celle demandée, la première. */
  let open = $derived(sections.some((sec) => sec.id === nav.helpSection) ? nav.helpSection : (sections[0]?.id ?? nav.helpSection));
  /** Un clic sur une section : on repart du haut (sinon une section courte s'ouvre avec son titre hors de vue). */
  function pick(id: string) {
    nav.helpSection = id as HelpId;
    // En cours de recherche, toutes les rubriques trouvées sont affichées : on va à celle choisie.
    if (helpSearch.active) document.querySelector(`[data-help="${id}"]`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    else window.scrollTo(0, 0);
  }
  /** Une rubrique est posée dans la page si elle est ouverte, ou pendant une recherche (qui lit le texte de toutes) ; elle est cachée si elle ne contient pas le mot. */
  const show = (id: string) => helpSearch.active || open === id;
  const hideSec = (id: string) => helpSearch.active && !helpSearch.matches.includes(id);

  /** Le système sur lequel tourne Scriibe : l’Aide ne parle que de lui (touches, icône, autorisations, trousseau). */
  let os = $derived(status.os);
  let mac = $derived(os === 'macos');
  let linux = $derived(os === 'linux');
  const LANGUAGE_NAMES: Record<string, string> = {
    en: tx('anglais'),
    es: tx('espagnol'),
    de: tx('allemand'),
    it: tx('italien'),
    pt: tx('Portugais (Brésil)'),
  };
  /** Ce que le texte peut demander : conditions (`{{if mac}}`) et valeurs (`{{dictate}}`), tirées de l'état de la dictée et des réglages. */
  let contextKey = $derived.by(() => {
    const flags: string[] = [mac ? 'mac' : linux ? 'linux' : 'windows'];
    const dictate = keyName(s?.dictation_label ?? (mac ? 'Option droite' : 'Ctrl droit'));
    const translate = keyName(s?.translate_label ?? (mac ? '⌘' : 'Maj'));
    const command = s ? (s.command_label ? keyName(s.command_label) : '') : keyName(mac ? 'Maj gauche' : linux ? 'Ctrl gauche' : 'Alt gauche');
    const keys = s?.key_choices?.length ? s.key_choices.map((c) => keyName(c.label)).join(', ') : '';
    const chosen = LANGUAGE_NAMES[v?.translationLanguage ?? 'en'] ?? LANGUAGE_NAMES.en;
    let language = t(chosen);
    // Les noms de langue s'écrivent sans majuscule en français et en espagnol (« en anglais »), avec en anglais.
    if (i18n.lang !== 'en') language = language.charAt(0).toLowerCase() + language.slice(1);
    // Sous GNOME (Wayland), les touches sont des raccourcis réglés dans GNOME : l'Aide ne nomme alors aucune touche à tenir.
    if (linux && s?.gnome_shortcut) flags.push('gnome');
    if (translate) flags.push('translate');
    if (command) flags.push('command');
    if (keys) flags.push('keys');
    if (v) {
      const local = v.cleanupEngine === 'llamaCpp' || v.cleanupEngine === 'lmStudio' || v.cleanupEngine === 'unsloth' || v.cleanupEngine === 'ollama';
      // Les drapeaux de l'Aide gardent leurs noms (`whisper` : voix sur cet ordinateur, `deepgram` : en ligne) ; ils se lisent sur la liste des moteurs.
      const voiceStaysHere = transcriptionLocal(s ? speechEngineList(s, v.transcriptionEngine) : [], v.transcriptionEngine);
      flags.push('settings', voiceStaysHere ? 'whisper' : 'deepgram');
      flags.push(v.cleanupEngine === 'none' ? 'cleanup-none' : local ? 'cleanup-local' : 'cleanup-online');
      if (voiceStaysHere && local) flags.push('all-local');
    }
    return JSON.stringify({ flags, values: { dictate, translate, command, keys, language, typingWPM: String(v?.typingWPM ?? 40) } });
  });
  /** Le texte du fichier une fois adapté (cette valeur ne change que si le contexte change, pas à chaque relecture de l'état). */
  let page = $derived.by(() => {
    const raw = JSON.parse(contextKey) as { flags: string[]; values: Record<string, string> };
    const ctx: HelpContext = { flags: new Set(raw.flags), values: raw.values };
    const blocks: Record<string, ReturnType<typeof parseBlocks>> = {};
    for (const sec of sections) blocks[sec.id] = parseBlocks(resolve(sec.source, ctx));
    return { blocks, intro: parseInline(resolve(doc?.intro ?? '', ctx)) };
  });

  onMount(() => void settings.load());

  /** L'indicateur dans ses trois états, avec le style, la couleur et la transparence réglés. */
  function sample(state: View['state']): View {
    return {
      visible: true,
      state,
      message: null,
      translation: null,
      mic: 'ok',
      level: 0.6,
      appearance: { enabled: true, style: v?.captureStyle ?? 'pill', position: 'center', color: v?.captureColor ?? 'scribe', opacity: v?.captureOpacity ?? 1 },
    };
  }
  const curve = Array.from({ length: 40 }, (_, i) => Math.max(0.1, 0.35 + 0.3 * Math.sin(i / 3) + 0.2 * Math.sin(i / 1.3)));
  const STATES = ['listening', 'working', 'done'] as const;
</script>

{#if doc}
<PageHeader title={doc.title}><HelpInline nodes={page.intro} /></PageHeader>

<HelpSearchBox />

<div class="layout">
  <ul class="toc">
    {#each sections as sec (sec.id)}
      <li hidden={hideSec(sec.id)}><button class:active={open === sec.id} onclick={() => pick(sec.id)}>{sec.title}</button></li>
    {/each}
  </ul>

  <section class="card body" data-help-root>
    {#each sections as sec (sec.id)}
      {#if show(sec.id)}
        <div class="sec" data-help={sec.id} hidden={hideSec(sec.id)}>
          <h2>{sec.title}</h2>
          {#each page.blocks[sec.id] ?? [] as block, n (n)}
            {#if block.t === 'p'}<p><HelpInline nodes={block.c} /></p>
            {:else if block.t === 'h3'}<h3><HelpInline nodes={block.c} /></h3>
            {:else if block.t === 'ul'}<ul>{#each block.items as item, k (k)}<li><HelpInline nodes={item} /></li>{/each}</ul>
            {:else if block.t === 'ol'}<ol class="steps">{#each block.items as item, k (k)}<li><HelpInline nodes={item} /></li>{/each}</ol>
            {:else if block.t === 'tip'}<div class="tip">💡 <HelpInline nodes={block.c} /></div>
            {:else if block.t === 'q'}
              <div class="q"><b><HelpInline nodes={block.title} /></b>{#each block.body as para, k (k)}<div><HelpInline nodes={para} /></div>{/each}</div>
            {:else if block.t === 'example'}
              <div class="example">
                {#each block.lines as line, k (k)}
                  <div class="line"><span class="who" class:strong={k === 1}>{line.label}</span><span><HelpInline nodes={line.c} /></span></div>
                {/each}
                {#if block.note}<div class="note"><HelpInline nodes={block.note} /></div>{/if}
              </div>
            {:else if block.t === 'links'}<div class="links"><HelpInline nodes={block.links} /></div>
            {:else if block.t === 'samples'}
              <div class="samples">
                {#each STATES as state, k (state)}
                  <div class="sample">
                    <div class="stagebox"><OverlayView view={sample(state as View['state'])} levels={curve} inline /></div>
                    <span class="muted">{block.names[k] ?? ''}</span>
                  </div>
                {/each}
              </div>
            {:else if block.t === 'about'}<HelpAbout />
            {/if}
          {/each}
        </div>
      {/if}
    {/each}
  </section>
</div>
{/if}

<style>
  /* Sommaire fixe, seule la carte de texte défile ; jamais de retour à la ligne (sinon le sommaire passerait au-dessus et le sticky recouvrirait le texte). */
  .layout { display: flex; gap: 14px; align-items: flex-start; flex-wrap: nowrap; }
  .toc { list-style: none; margin: 0; padding: 0; width: clamp(140px, 24%, 220px); flex: none; display: flex; flex-direction: column; gap: 2px; position: sticky; top: calc(var(--page-head, 0px) + var(--help-search, 0px) + 8px); max-height: calc(100vh - var(--page-head, 0px) - var(--help-search, 0px) - 24px); overflow-y: auto; }
  .toc button { width: 100%; text-align: left; border: 0; background: transparent; padding: 8px 10px; border-radius: 8px; }
  .toc button:hover { background: var(--line); }
  .toc button.active { background: var(--accent); color: var(--accent-ink); }
  .body { flex: 1 1 0; min-width: 0; margin: 0; max-width: 1100px; }
  /* Fenêtre étroite : la barre principale (210 px) et le sommaire laisseraient moins de 300 px au texte ; le sommaire devient une bande fixe en haut. */
  @media (max-width: 860px) {
    .layout { flex-direction: column; align-items: stretch; gap: 8px; }
    .toc { flex-direction: row; width: auto; max-height: none; overflow-x: auto; overflow-y: hidden; top: calc(var(--page-head, 0px) + var(--help-search, 0px)); z-index: 5; padding: 6px 0; background: var(--bg); }
    .toc li { flex: none; }
    .toc button { width: auto; white-space: nowrap; }
    .body { flex: none; }
  }
  .body h3 { margin: 18px 0 6px; font-size: 1rem; }
  .body p, .body li { line-height: 1.5; }
  .body ul, .body ol { padding-left: 1.3rem; display: flex; flex-direction: column; gap: 8px; }
  .example { margin: 10px 0; padding: 10px 12px; border-radius: 10px; background: var(--bg); }
  .example .line { display: flex; gap: 10px; align-items: baseline; white-space: pre-line; }
  .example .who { flex: none; width: 96px; font-size: 0.78rem; font-weight: 600; color: var(--muted); }
  .example .who.strong { color: var(--accent); }
  .example .note { margin: 4px 0 0 106px; font-size: 0.85rem; color: var(--muted); }
  .tip { margin: 12px 0; padding: 10px 12px; border-radius: 10px; background: color-mix(in srgb, var(--accent) 12%, transparent); }
  .q { margin: 12px 0; }
  .q > div { margin-top: 2px; line-height: 1.5; }
  .links { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 14px; }
  .samples { display: flex; gap: 10px; flex-wrap: wrap; margin: 10px 0; }
  .sample { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .stagebox { min-width: 150px; min-height: 64px; display: flex; align-items: center; justify-content: center; border-radius: 10px; background: var(--stage); }
</style>
