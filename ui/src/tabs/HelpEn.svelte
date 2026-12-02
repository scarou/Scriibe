<script lang="ts">
  import PageHeader from '../components/PageHeader.svelte';
  // L'Aide en anglais : même structure que Help.svelte (sections, exemples, liens) — à tenir à jour avec elle (structure vérifiée par i18n.test.ts).
  // Les phrases dictées des exemples restent en français : la dictée, les signes dictés et les listes sont ceux du français.
  import { onMount } from 'svelte';
  import OverlayView, { type View } from '../overlay/OverlayView.svelte';
  import { helpSections } from '../lib/help';
  import HelpAbout from '../components/HelpAbout.svelte';
  import HelpSearchBox from '../components/HelpSearchBox.svelte';
  import { helpSearch } from '../lib/helpSearch.svelte';
  import { nav } from '../lib/nav.svelte';
  import { settings } from '../lib/settings.svelte';
  import { keyName } from '../lib/i18n.svelte';
  import { status } from '../lib/status.svelte';
  import type { TabId } from '../lib/tabs';

  let s = $derived(status.value);
  let v = $derived(settings.value);
  let open = $derived(nav.helpSection);
  /** Un clic sur une section : on repart du haut (sinon une section courte s'ouvre avec son titre hors de vue). */
  function pick(id: typeof nav.helpSection) {
    nav.helpSection = id;
    // En cours de recherche, toutes les rubriques trouvées sont affichées : on va à celle choisie.
    if (helpSearch.active) document.querySelector(`[data-help="${id}"]`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    else window.scrollTo(0, 0);
  }
  /** Une rubrique est posée dans la page si elle est ouverte, ou pendant une recherche (qui lit le texte de toutes) ; elle est cachée si elle ne contient pas le mot. */
  const show = (id: string) => helpSearch.active || open === id;
  const hideSec = (id: string) => helpSearch.active && !helpSearch.matches.includes(id);
  /** Les touches en vigueur (réglables dans Réglages → Dictée). */
  /** The system Scriibe runs on: the Help only talks about that one (keys, icon, permissions, keychain). */
  let os = $derived(status.os);
  let mac = $derived(os === 'macos');
  let linux = $derived(os === 'linux');
  let defaultDictate = $derived(mac ? 'right Option' : 'right Ctrl');
  let defaultTranslate = $derived(mac ? '⌘' : 'Shift');
  let copyKey = $derived(mac ? '⌘C' : 'Ctrl+C');
  let pasteKey = $derived(mac ? '⌘V' : 'Ctrl+V');
  let trayNear = $derived(mac ? 'in the menu bar' : 'near the clock');
  let trayIcon = $derived(mac ? 'The menu bar icon' : 'The icon near the clock');
  let editor = $derived(mac ? 'TextEdit' : linux ? 'a text editor' : 'Notepad');
  let pasteNote = $derived(
    mac
      ? 'Most often, the “Accessibility” permission (labelled “Device control and data access” on some macOS versions) is missing, in System Settings → Privacy & Security: turn on Scriibe’s switch, then quit Scriibe and restart it.'
      : linux
        ? 'In a terminal, paste with Ctrl+Shift+V.'
        : 'Pasting is blocked by Windows in a window started as administrator.',
  );
  let dictate = $derived(keyName(s?.dictation_label ?? (mac ? 'Option droite' : 'Ctrl droit')));
  let translate = $derived(keyName(s?.translate_label ?? (mac ? '⌘' : 'Maj')));
  let command = $derived(s ? (s.command_label ? keyName(s.command_label) : 'a command key (none is set: choose one in Dictate)') : keyName(mac ? 'Maj gauche' : linux ? 'Ctrl gauche' : 'Alt gauche'));
  let language = $derived(
    ({ en: 'English', es: 'Spanish', de: 'German', it: 'Italian', pt: 'Portuguese (Brazil)' } as Record<string, string>)[v?.translationLanguage ?? 'en'] ?? 'English',
  );
  const titles: Record<string, string> = {
    start: 'Getting started',
    dictate: 'Dictate',
    modes: 'Writing style',
    dictionary: 'Dictionary',
    commands: 'Voice commands',
    engines: 'Engines and models',
    privacy: 'On this computer or online',
    profile: 'Profile',
    indicator: 'Appearance',
    data: 'Data and system',
    measures: 'Measurements and trials',
    problems: 'Common problems',
    about: 'About',
  };

  onMount(() => void settings.load());

  /** A sentence about what leaves the computer or not, from the engines chosen. */
  let privacySummary = $derived.by(() => {
    if (!v) return '';
    const voice = v.transcriptionEngine === 'whisper' ? 'your voice stays on this computer' : 'the recording of each dictation goes to Deepgram';
    const local = v.cleanupEngine === 'llamaCpp' || v.cleanupEngine === 'lmStudio' || v.cleanupEngine === 'ollama';
    const text =
      v.cleanupEngine === 'none'
        ? 'no model cleans the text up (translation is then unavailable)'
        : local
          ? 'the text is cleaned up on this computer'
          : 'the text goes to OpenRouter to be cleaned up';
    const everythingLocal = v.transcriptionEngine === 'whisper' && local;
    return `With your current settings, ${voice}, and ${text}.${everythingLocal ? ' Your voice and text stay on this computer.' : ''}`;
  });

  /** The indicator in its three states, with the style, colour and transparency set. */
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
</script>

{#snippet go(label: string, tab: TabId, anchor?: string)}
  <button class="go" onclick={() => nav.go(tab, anchor)} title="Open: {label}">→ {label}</button>
{/snippet}

{#snippet example(said: string, pasted: string, note?: string)}
  <div class="example">
    <div class="line"><span class="who">You say</span><i>“{said}”</i></div>
    <div class="line"><span class="who strong">Scriibe pastes</span><b>{pasted}</b></div>
    {#if note}<div class="note">{note}</div>{/if}
  </div>
{/snippet}

{#snippet tip(text: string)}
  <div class="tip">💡 {text}</div>
{/snippet}

{#snippet question(q: string, answer: string)}
  <div class="q"><b>{q}</b><div>{answer}</div></div>
{/snippet}

<PageHeader title="Help">How to use Scriibe, and what each thing is for. The <b>→</b> buttons open the right setting; the <b>?</b> on each card opens the explanation that concerns it.</PageHeader>

<HelpSearchBox />

<div class="layout">
  <ul class="toc">
    {#each helpSections as sec (sec.id)}
      <li hidden={hideSec(sec.id)}><button class:active={open === sec.id} onclick={() => pick(sec.id)}>{titles[sec.id]}</button></li>
    {/each}
  </ul>

  <section class="card body" data-help-root>
    {#if show('start')}
    <div class="sec" data-help="start" hidden={hideSec('start')}>
      <h2>Getting started</h2>
      <p>Scriibe writes for you in any app: you hold a key, you speak, you release, and the text, clean and punctuated, is pasted where your cursor is.</p>
      <ol class="steps">
        <li><b>Install what is needed.</b> To do everything on this computer you need <b>whisper-server</b> and a Whisper model (the transcription), then, if you want cleanup without the Internet, <b>llama-server</b> and a model. The installation cards (Engines and models) tell you what is missing and, before any download, shows the name, the real size and the source: nothing is downloaded without your consent.{#if mac} On Mac, Scriibe’s update installs the two programs; to have them right away, install them with Homebrew (“brew install whisper-cpp” then “brew install llama.cpp”, in Terminal); the cards then offer the models.{/if}</li>
        <li><b>Choose your engines.</b> Whisper and llama.cpp do everything on this computer, without the Internet; Deepgram and OpenRouter use online services and need a key: they are a fallback when the computer is too slow. At first launch, the Home assistant measures your computer and suggests the setup that suits it.</li>
        <li><b>Dictate.</b> Click in a document, hold <b>{dictate}</b>, say a sentence, release: it is written.</li>
      </ol>
      <div class="links">
        {@render go('Install programs and models', 'engines', 'install-les-programmes')}
        {@render go('The engines', 'engines', 'moteurs')}
        {@render go('The key and the microphone', 'dictate', 'dictee')}
        {@render go('Home', 'dashboard')}
      </div>
      <p>The window has eleven pages, arranged in four groups in the left menu: <b>Use</b> (Home, History), <b>My dictation</b> (Dictate, Writing style, Dictionary, Voice commands), <b>Configure</b> (Engines and models, Profile, Appearance, Data and system) and <b>Advanced</b> (Measurements and trials); <b>Help</b> is at the bottom. Each card folds with a click on its title (the fold is remembered), and its “?” button opens the Help section that covers it. Appearance: light, dark or automatic (the system’s) theme, the interface language, and the “Animated logo” and “Animated Home wave” boxes (“Animations” card: the logo’s cursor blinks slowly, the Home wave ripples; unticked, or when the system reduces animations, they stay still). Home greets you by your first name: by default the one of the computer account (on Windows, the login name), which you can change in Profile, “First name and gender” card (leave it empty to use the account’s).</p>
      {@render tip('To check the microphone and see what Whisper hears, read a phrase of the dictation bench (Measurements and trials): it shows the microphone level before you go and dictate in a real app.')}
      <div class="links"><button class="go" onclick={() => nav.openAssistant()} title="Open the assistant on Home">→ Run the first-launch assistant again</button></div>
    </div>
    {/if}
    {#if show('dictate')}
    <div class="sec" data-help="dictate" hidden={hideSec('dictate')}>
      <h2>Dictate</h2>
      <p>Hold <b>{dictate}</b> all the time you speak; when you release, Scriibe transcribes, cleans up and pastes. Speak naturally: the “uh”s, false starts and repetitions are removed for you (except in Literal mode, or if the cleanup engine is “None”).</p>
      {@render example('euh, le rendez-vous est à dix heures, non pardon, à onze heures', 'Le rendez-vous est à 11 h.', 'A false start (“non pardon”, “enfin”) keeps only the corrected version.')}
      {@render example('est-ce que tu peux m’envoyer le devis avant vendredi midi', 'Est-ce que tu peux m’envoyer le devis avant vendredi midi ?', 'A question or a request stays a question: Scriibe writes it, it does not answer it (see “Common problems” if that happens).')}
      <h3>Translating while dictating</h3>
      <p>{#if translate}Add <b>{translate}</b> during the dictation{:else}On this system no translate key is set by default: choose one in Dictate (“Key held in addition to translate”), then hold it during the dictation{/if}: you speak in French, the text is pasted in <b>{language}</b>. The language is chosen in Dictate (“Translate into”), and so is the key (“Key held in addition to translate”).</p>
      {@render example('tu peux me rappeler demain matin', 'Can you call me back tomorrow morning?', 'Here in English.')}
      <p>Translation always goes through the cleanup engine, even in Literal mode: with OpenRouter, the text then goes online. Without an engine (“None”), {#if translate}{translate} does not translate{:else}translation does not work{/if}: the text stays in French. <i>Why:</i> it is the model that translates, in a single call together with the cleanup; without a model, nothing can do it.</p>
      {@render tip('The interface language and the dictation language are two different settings. The first changes Scriibe’s texts; the second (Dictate → “Dictation language”) says which language you speak: it is the one Whisper listens for, and the one of the Test bench and mode trial phrases. If you dictate in French with an English interface, leave it on “French”; to try the bench in English, choose “English”, then put “French” back afterwards, otherwise Whisper will transcribe your voice as English. If you dictate in Spanish, choose “Spanish”: Whisper listens for Spanish and the clean-up follows a Spanish instruction (“¿” and “¡” included); “Several languages” keeps the French instruction. The bench phrases stay in French.')}
      <h3>Hands-free</h3>
      <p>To dictate without holding the key: Dictate → “Hands-free” (ticked; it is off at first). A <b>short press</b> on <b>{dictate}</b> (under 0.4 s) starts listening and you can let go; a <b>second press</b> stops it, and Scriibe transcribes, cleans up and pastes as usual. <b>Esc</b> cancels the listening in progress: nothing is transcribed or pasted. Holding the key works as before, whether the mode is ticked or not.</p>
      <p>While listening hands-free, you can type or switch windows: the dictation is pasted where you are at the second press. To translate, hold the translate key during the first (short) press. The mode does not apply to a combination of modifier keys only (left Shift, Ctrl + Alt…), which already waits a moment before listening so as not to get in the way of shortcuts. <i>Why 0.4 s:</i> a held press under 0.3 s is already ignored as a brush of the key, so a short press costs no held dictation.</p>
      {@render tip('A hands-free dictation does not end by itself: remember the second press (or Esc) before walking away from the microphone.')}
      <h3>Choosing your keys</h3>
      <p>By default: <b>{defaultDictate}</b> to dictate, <b>{defaultTranslate}</b> in addition to translate. To change: Dictate → “Change…”, then <b>press directly</b> the key or combination you want (for example {mac ? 'left Option + F9' : 'left Ctrl + F9, or the Windows key'}) and release everything: Scriibe remembers it, and “Test my key” checks that it is recognised.</p>
      <ul>
        <li>{#if mac}Possible: Option, Command (⌘), Fn, Ctrl, Shift, function keys (F1 to F20), Home, End, Page Up and Page Down. Not possible: letters, digits, Space, Enter and the arrow keys. On most Macs, F1 to F12 need Fn in addition, unless “standard function keys” is turned on.{:else}Possible: Ctrl, left Alt, Shift, the Windows key, function keys, “&lt; &gt;” (left of W), Pause, Insert… Not possible: letters, digits, Space and Enter. The arrow keys (Windows only: elsewhere they undo the selection the command acts on) and AltGr (it is used to type “@” or “€” on an AZERTY keyboard) are possible for translating and commanding, not for starting the dictation: nothing is typed during a dictation. The command key can also be a combination of up to three keys (for example right Ctrl + AltGr: the dictation key is already held, so this amounts to AltGr).{/if}</li>
        {#if s?.key_choices?.length}<li><b>The full list on this computer:</b> {s.key_choices.map((c) => keyName(c.label)).join(', ')}. In “Change…”, a key that is not in this list is refused; so is a key already taken (dictation, translation), with the reason.</li>{/if}
        <li>{#if mac}<b>Modifier keys on their own</b>: Ctrl and Shift must be held for a fraction of a second (0.3 s) before listening starts; Option, ⌘ and Fn listen right away. <i>Why:</i> keyboard shortcuts (⌘C, Shift+letter) also press Ctrl and Shift, and must not open the microphone.{:else}<b>Modifier keys on their own</b> (left Shift, Windows, Ctrl + Alt…): you must hold them for a fraction of a second (0.3 s) before listening starts. <i>Why:</i> keyboard shortcuts (Ctrl+C, Shift+letter, Windows+E) press them too, and must not open the microphone.{/if}</li>
        {#if !mac}<li><b>Left Alt and Windows</b> would normally open the app menu or the Start menu on release, and the paste would lose the focus: Scriibe slips in a harmless key during the press to avoid it.</li>{/if}
        <li>An ordinary key in the combination (F9, “&lt; &gt;”) writes nothing in the app during the dictation.</li>
        <li>{#if mac}<b>The Fn key</b> is offered on Mac, but has not yet been tried as a dictation key: if “Change…” receives nothing when you press it, choose another key.{:else}<b>The Fn key</b> is not seen by {linux ? 'Linux' : 'Windows'} on most laptops: the keyboard handles it itself. If “Change…” receives nothing when you press it, that is the case; choose another key.{/if}</li>
      </ul>
      <h3>Good to know</h3>
      <ul>
        <li>Pressing <b>another key</b> during the press (for example {dictate} + a letter) cancels the dictation: it is a shortcut, not a dictation. <i>Why:</i> {copyKey} must not open the microphone for nothing.</li>
        <li>A dictation of <b>three words or fewer</b> is pasted without going through the model, in Simple mode (translation aside): it is faster, but an “uh” stays.</li>
        <li>What you had copied <b>comes back to the clipboard</b> after the paste (adjustable). <i>Why:</i> Scriibe uses the clipboard to paste, and must not take it from you. Only text is restored: an image or files copied before the dictation are lost.</li>
        <li><b>“Pause music or video”</b> (Dictate, off at first): a video or music that is playing stops when you hold the key and resumes when you release. Scriibe looks at which apps are producing sound. A player with its own window (VLC, Spotify…) receives the Play/Pause command directly; browsers receive it through the keyboard’s Play/Pause key. {#if mac}<b>With Chrome</b>, Chrome keeps its sound “open” for about ten seconds after a video is paused: so that an already stopped video is not restarted, Scriibe asks Chrome whether a page is really playing something, then pauses and resumes the video itself through the page (the keyboard key does not always stop YouTube). For this, once: in Chrome, View menu → Developer → “Allow JavaScript from Apple Events”, then accept macOS’s “Scriibe wants to control Google Chrome” prompt. Without it, a video paused less than ten seconds earlier may start again during the dictation. {/if}If that key starts a different app from the one that was playing, Scriibe cancels it. During a call (Teams, Meet, Zoom…), Scriibe touches nothing, and if you start something else during the dictation, it does not resume the old media. <i>Why:</i> interrupting a call or resuming the wrong player would be worse than letting it play.</li>
        <li>{#if linux}There is no icon on Linux yet: Scriibe’s page opens in the browser, and “Quit Scriibe” (in the page) stops the program.{:else}The <b>icon menu</b>, {trayNear}, opens the window, the data folder and the log, or quits Scriibe.{/if}</li>
        <li><b>A selection</b> is replaced by the dictation: if a word or a group of words is selected when you release the key, the dictated text takes its place <b>without a capital letter at the start nor a period, comma or semicolon at the end</b>, since it fits in the middle of a sentence (the “?”, the “!” and ellipses stay; names from your dictionary and acronyms keep their capital). <i>Why:</i> Whisper puts a capital and a period on every dictation, which does not fit in the middle of a sentence. {#if mac}Scriibe sends a ⌘C to find out whether a text is selected and puts your clipboard back right away.{:else}This only works on a Mac for now.{/if}</li>
      </ul>
      <div class="links">{@render go('Dictate', 'dictate', 'dictee')}</div>
    </div>
    {/if}
    {#if show('modes')}
    <div class="sec" data-help="modes" hidden={hideSec('modes')}>
      <h2>Writing style</h2>
      <p>The mode decides what your text becomes. All of them keep your information and your questions, and must never answer what you dictate (a safeguard watches over this); the modes that rephrase change the tone, and Letter addresses the recipient formally (“vous”).</p>
      {@render example('bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison', 'J’ai regardé le devis que tu m’as envoyé et franchement ça me va, sauf le prix de la livraison.', 'Simple: removes the “uh”s, punctuates, keeps your words.')}
      {@render example('bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison', 'J’ai examiné le devis que tu m’as adressé et, franchement, cela me convient, à l’exception du coût de la livraison.', 'Formal: rephrases in careful French.')}
      {@render example('est-ce que tu as pensé à réserver le restaurant pour l’anniversaire de maman', 'Tu as pensé à réserver le resto pour l’anniv de maman ?', 'A custom “SMS” mode, with three examples.')}
      <ul>
        <li><b>Literal</b>: no model, only the dictated signs, the dictionary and the typography.</li>
        <li><b>Simple</b> (default), <b>Formal</b>, and four professional modes: sophrology, IT and AI, official letters, sales.</li>
        <li><b>Calmed (NVC)</b>: for tense exchanges (WhatsApp, social media). It rewrites in nonviolent communication: the facts without judgement, your feeling and your need in the first person, then a clear request put as a question. It rewrites freely: read the text before sending it, and check that it invents nothing you did not say.</li>
      </ul>
      <h3>Fidelity to your dictation</h3>
      <p>After the model answers, a safeguard checks that it stayed faithful to your words; if not, your raw text is pasted and the message “Rewrite rejected” appears. Each mode has a fidelity level, and you can choose it for Simple (Writing style) and for your own modes:</p>
      <ul>
        <li><b>Literal</b>: at least 90% of your words kept. Only punctuation and small corrections pass.</li>
        <li><b>Light</b> (Simple’s default): at least 75% of your words kept on a dictation of eight words or more. Dictated command words (“parenthesis”, “colon”, “new line”) do not count.</li>
        <li><b>Rephrased</b>: the text must stay close to your dictation, but the words may change (Formal and professional modes). For Simple, this level only loosens the check: the instruction stays “keep my words”.</li>
        <li><b>Free</b>: the share of kept words is no longer checked (Calmed mode). The length, a question staying a question, the dictated signs and the absence of “Yes,” or “Here is” at the start are still checked.</li>
      </ul>
      <p>So that the modes that rewrite match what concerns you (“je me sens délaissé” or “délaissée”), set your gender in Dictate: “Masculine” or “Feminine”. By default (“Not specified”), the model is told nothing and guesses. Simple and Literal keep your words and ignore it.</p>
      <h3>Create your own mode</h3>
      <ol class="steps">
        <li>Writing style → “My modes”: a name, an instruction (“Write like a short, friendly text message”).</li>
        <li>Choose the fidelity to your dictation: Literal and Light keep your words with the instruction added; Rephrased and Free rewrite in the style, like the professional modes.</li>
        <li>Add two or three <b>examples</b>: a dictation the way you would say it, and the text you expect. They are what really gives the style.</li>
        <li>Choose it in the list, then dictate a text to check that questions stay questions and that false starts are corrected.</li>
      </ol>
      {@render tip('With a small model on an ordinary computer, an instruction alone changes the text little: measured on a Mac, an “SMS” mode without examples wrote like Simple, and with three examples it wrote “resto” and “anniv”. The examples count more than the instruction.')}
      <h3>Exporting a mode</h3>
      <p>To back up a custom mode or give it to someone: Writing style → “My modes” → “Export” on the mode’s line. Scriibe shows what is about to leave (the mode, its instruction, its fidelity level, its examples), lets you leave the examples out by unticking “Include the examples”, then opens the system’s “Save as” dialog so you choose the folder and the name. {#if linux}On Linux, where that dialog does not exist yet, the file is placed in the Documents folder (or else your home folder) and its location is shown. A file that already exists is never overwritten.{/if}</p>
      <p>The file has the extension <b>.scriibe.json</b>. It is readable text that you can open in an editor. <b>It is not encrypted</b> and the instruction or the examples may contain personal text (names, addresses, sentences you really dictated): read it before sending it. It never contains your access keys, your history or your other settings. The file name only repeats the mode’s name and the day, without the time.</p>
      <h3>Importing a mode</h3>
      <p>To bring back an exported mode (yours, or someone else’s): Writing style → “My modes” → “Import a mode…”, then choose the <b>.scriibe.json</b> file in the dialog that opens. On Linux, where that dialog does not exist yet, Scriibe asks you to type the file’s path.</p>
      <p>Scriibe checks the file before anything else: size (1 MB at most), format, version, number of modes (50 at most), length of the texts, valid fidelity level. A refused file is explained by a clear message and <b>changes nothing</b>. Otherwise, a preview lists the modes in the file, with their level and number of examples; you can untick some. <b>Nothing is changed until you click “Import”.</b></p>
      <p>An import <b>adds</b>: it never overwrites one of your modes unless you ask. If a mode already has the same name, the preview lets you choose, mode by mode: “add it under the name…” (the default, with a number: “SMS 2”, then “SMS 3”…) or “replace the existing mode” (its current instruction, level and examples are then replaced; the mode keeps its place, and stays selected if it was). Imported modes change no other setting, and never become the current mode by themselves.</p>
      {@render tip('The instruction of an imported mode is only text given to the model: it runs nothing. But if the file comes from someone else, read the instruction and the examples before using it.')}
      <h3>Choosing the modes in the icon menu</h3>
      <p>In Writing style, each mode has a “Show in the icon menu” box. At the start, all of them are ticked. Untick a mode to remove it from the icon menu, even if it is the current one: it then stays the mode in use, with no tick in the menu, until you choose another. The mode is neither deleted nor hidden elsewhere: you find it on this page and can choose it here. At least one mode always stays shown (the last box cannot be unticked). This choice is kept when you quit Scriibe.</p>
      <h3>Long dictations</h3>
      <p>The longer you speak, the longer the wait after you release the key: the transcription, then the cleanup by the model. On a computer without a graphics card, with a small model, a half-minute dictation can take more than ten seconds to be cleaned up.</p>
      <p>Three levers. <b>Literal mode</b> pastes what Whisper heard, without calling the model (the dictionary, the dictated signs and the typography still apply). The <b>“Skip cleanup beyond”</b> setting (Writing style, under “Skip cleanup when Whisper already returns clean text”) does the same, but only for takes longer than 20, 30, 45 or 60 seconds, and never for a translation; “Never” is the starting choice. Finally the engines (Engines and models): llama.cpp with Vulkan speeds up the cleanup, whisper.cpp with CUDA (beta) the transcription, when the graphics card allows it.</p>
      {@render tip('When a cleanup takes 8 seconds or more, the indicator tells you once per launch and shows where to adjust it.')}
      <div class="links">{@render go('The modes', 'style', 'modes-groupe-0')}</div>
    </div>
    {/if}
    {#if show('dictionary')}
    <div class="sec" data-help="dictionary" hidden={hideSec('dictionary')}>
      <h2>Dictionary</h2>
      <p>The dictionary teaches Scriibe your own words, and the signs are dictated out loud.</p>
      <h3>Dictated signs</h3>
      {@render example('le colis ouvrez la parenthèse le gros fermez la parenthèse est arrivé point à la ligne merci encore', 'Le colis (le gros) est arrivé.\nMerci encore.', 'The variants are recognised: “ouvre” or “ouvrez”, “ferme” or “fermez”, “retour à la ligne”, “nouveau paragraphe”… (when dictating in French).')}
      <p>“À la ligne” said on its own also breaks the line (“merci beaucoup, à la ligne, cordialement”), provided it is set apart by punctuation: at the start of the dictation, or between commas or full stops, which is what Whisper writes when you pause. Inside a sentence, it stays text: “aller à la ligne 5”, “arrivé à la ligne d’arrivée”. In front of the start of a list (“ma liste à la ligne tiret du lait”), “à la ligne” counts even without punctuation. Elsewhere, “retour à la ligne” is safer: it works even without a pause. <i>Why:</i> “à la ligne” is also an ordinary expression; without these rules, Scriibe would cut your sentences in the wrong place.</p>
      {@render tip('The signs depend on what Whisper hears. A smaller model or a weak microphone sometimes hears “ouvrait” instead of “ouvrez”: the conversion then does not trigger. Say the signs distinctly, or add an automatic correction for the variant heard.')}
      {@render example('El precio abre paréntesis sin IVA cierra paréntesis es bajo punto y aparte gracias', 'El precio (sin IVA) es bajo.\nGracias', 'In Spanish (dictation language “Spanish” or “Several languages”), the signs are said in Spanish: “abre” and “cierra” paréntesis, comillas, corchete, llave, interrogación, exclamación; “punto y aparte”, “punto y seguido”, “punto y coma”, “dos puntos”, “puntos suspensivos”; “nueva línea”, “nuevo párrafo”; “arroba”, “punto com”, “barra diagonal”, “guion bajo”.')}
      <p>The Spanish signs only work in “Spanish” or “Several languages” dictation; the list is in Dictionary, “Dictated signs” card. “guion” at the start of a line makes a bullet; between two words it is a hyphen (“franco guion alemán” → franco-alemán); “el guion de la película” stays text. <i>Why:</i> “punto”, “coma” or “barra” alone are never signs, because Whisper writes the punctuation itself.</p>
      <h3>Lists</h3>
      {@render example('les courses retour à la ligne tiret du lait retour à la ligne tiret du pain', 'Les courses\n- du lait\n- du pain', '“tiret” or “puce” at the start of a line gives a dash. For a numbered list: “point 1”, “point 2”… (in words, “point un,” with a pause) or “numéro suivant” to go on to the next number.')}
      <p>These words only count at the start of a line, that is at the start of the dictation or after a line break (“retour à la ligne”, “point à la ligne”, “nouveau paragraphe”): “il a mis un tiret entre les deux mots” stays an ordinary sentence. But a line that starts with “Point 3 du contrat” becomes “3. du contrat”: that is the price of dictating by voice. “Tirer”, “tirez”, “tiré” or “tirée”, which Whisper sometimes hears instead of “tiret”, also count, but only after a line break. Not in English dictation nor after a translation.</p>
      <h3>Words to write exactly</h3>
      <p>Names, brands, jargon (“Claude Code”, a client’s name): added here, they are given as <b>hints</b> to the transcription and to the model, and so are better recognised. For a certain spelling, also add an automatic correction: a hint helps, it guarantees nothing.</p>
      <h3>Automatic corrections</h3>
      <p>A word that is heard is replaced by the one you choose: useful for a word that is always misheard (“cloud code” → “Claude Code”), or for a sign of your own (“trois points d’exclamation” → !!!). The correction always applies, at every dictation.</p>
      <h3>Add a list at once</h3>
      <p>“Words to write exactly” card → “Add a list of names or terms…”: paste your list, one name or term per line (or separated by semicolons; on a single line, commas are enough). Bullets and leading numbers are removed. Scriibe counts what will be added and <b>ignores</b> duplicates (those within your list and those already in your dictionary, capitals and spaces ignored), entries longer than 100 characters and anything beyond 1,000 words. Nothing is added until you click “Add the list”. <i>Why:</i> the words are given to the cleanup model at every dictation, so a very long list would weigh it down.</p>
      <h3>Also fix the original word</h3>
      <p>Select a word in any app and say “add to dictionary”: the “Corrections” card opens with that word in “Heard”. The “Also fix the word in the original text” box (ticked to start with) replaces the word where you had selected it as soon as you confirm “Written”. Scriibe goes back to that app, reads the selection again and only pastes if it is <b>still the same text</b>: if you clicked elsewhere, typed, changed the selection or closed the app, nothing is pasted and the reason is shown (the indicator says it too). The replacement is a paste: a single {mac ? '⌘Z' : 'Ctrl+Z'} undoes it. The word stays in the dictionary in every case, and the request expires after 10 minutes. {#if linux}<b>Not available on Linux</b>: Scriibe cannot read the selection there yet.{/if}</p>
      <h3>Export and import the dictionary</h3>
      <p>To save your vocabulary, reuse it on another computer or give it to someone: Dictionary page → “Export and import the dictionary” card → “Export…”. Scriibe shows what will leave (your words and your corrections, which you can read over and untick by category), then opens the system’s “Save as” dialog. {#if linux}On Linux, where that dialog does not exist yet, the file is placed in the Documents folder (or your home folder if there is none). A file that already exists is never overwritten.{/if} The <b>.scriibe.json</b> file is not encrypted: read it over before sharing it.</p>
      <p>To bring a file in: “Import…”, then pick it in the dialog that opens (on Linux, type its path). Scriibe refuses anything that is not a Scriibe dictionary or that is too big, then shows a preview: what is new (ticked), what is already in your dictionary, and the corrections whose “heard” already exists with a different “written”. <b>An import adds and never replaces</b>: your words and corrections already in place stay as they are, and nothing changes until you click “Import”. Read over the corrections of a file that comes from someone else: a correction replaces one word with another in all your dictations.</p>
      <h3>Fix or tidy the dictionary</h3>
      <p>Every word and every correction can be edited in place (click in the row, change the text; a field you empty removes the entry); the × removes the row. The “Filter” fields search the list and the sort buttons put it in A to Z order. To work on many entries at once (filters, sorting, grouping), use the “Edit in a spreadsheet” card: “Export as CSV…” gives a file to open in Excel, Numbers or LibreOffice (columns Catégorie, Entendu, Écrit); once edited and saved as CSV, “Load the edited CSV…” shows what changes (removed, changed, added) and <b>replaces</b> your dictionary only after you agree.</p>
      <h3>E-mail addresses: tune your dictionary</h3>
      <p>Whisper mishears addresses: it often drops “arobase” and “gmail”, or writes your name differently (“john dot smith dot com”). The signs cannot guess that. Dictate with each word clearly separated (“jean at sign gmail dot com”), and for <b>your own address</b>, add a correction: “Heard” what Whisper writes (read it in the history), “Written” your full address. Likewise add several “Heard” entries for “@” (“at sign”, “at”, “arobase”…) and, if Whisper spells your name differently, a correction for your name: the dictionary is tuned over time, with your own listening mistakes.</p>
      <div class="links">{@render go('Open the dictionary', 'dictionary')}</div>
    </div>
    {/if}
    {#if show('commands')}
    <div class="sec" data-help="commands" hidden={hideSec('commands')}>
      <h2>Voice commands</h2>
      <p>When text is selected, a phrase said on its own (nothing else in the dictation) acts on it instead of being pasted. With no selection, or with other words around it, the phrase stays ordinary text. Neither the selected text nor the command is kept in the history.</p>
      <p><b>The command key.</b> Hold <b>{command}</b> in addition to the dictation key: what you say is then a command, <b>never pasted text</b>. It works even if the commands switch is off, and the commands below also work under this key. If what you say is not a command, Scriibe says so on the indicator and <b>pastes nothing</b>: “Unknown command”, “Command not recognised” (the phrase looks like a command: try saying it again), “Command too long” (more than 25 words) or “No selection”. A dictation made by mistake under this key therefore disappears without a trace, and nothing goes into the history. The command wins over translation. To change the key: Voice commands, “Key held in addition to dictate a command”.{#if linux} On GNOME (Wayland), it is a third GNOME shortcut, in the same place as the other two.{/if} <i>Why:</i> a separate key stops a phrase dictated normally from triggering an action by mistake.</p>
      <ul>
        <li><b>Add to dictionary</b>: “add to dictionary” opens the Dictionary page with the selected text (a word or an expression, on one line, 80 characters at most) in “Heard”; the “Also fix the word in the original text” box replaces it in the app where you had selected it too (see “Also fix the original word” in Dictionary).</li>
        <li><b>Characters around</b>: “in parentheses”, “in quotes” (« » in French, " " in English), “in brackets” or “in braces” wrap the selection; a single ⌘Z undoes it (on Mac, in Chrome and its derivatives, where the text is typed, it takes several). Without a readable selection (the app does not expose it, or it vanished after a ⌘Z), the command applies to the <b>last pasted dictation</b> if it is less than 2 minutes old and you are in the same app: Scriibe undoes it with one ⌘Z, then pastes the wrapped text. So do not undo yourself beforehand, and select by hand if you typed in between.</li>
        <li><b>Bold, italic, underline</b>: “make it bold”, “make it italic”, “make it underlined” press the app’s own shortcut (⌘B, ⌘I, ⌘U on Mac, adjustable). Scriibe does not write Markdown: it uses the app.</li>
        <li><b>My commands</b>: in the “Voice commands” page, “My commands” card, give a title, a phrase and an app shortcut (for example ⌘⇧X): saying the phrase presses that shortcut, with or without selected text as you choose. “Export my commands…” saves them to a <b>.scriibe.json</b> file (not encrypted); “Import commands…” shows a preview first and <b>adds without ever replacing</b>: a title already taken gets a number, a phrase already used by another command is left out, and a command with an unreadable shortcut is not imported. Read over a file that comes from someone else: a command presses a shortcut in the app.</li>
        <li><b>Web searches</b>: <b>under the command key only</b>, “new search Google”, “… YouTube”, “… Wikipedia” or “… DuckDuckGo” followed by what you are looking for opens the search in your browser (Wikipedia opens in French, English or Spanish depending on the language of the phrase you said; in Spanish: “nueva búsqueda en Google”…). Said without the key, the phrase stays ordinary pasted text. In the “Voice commands” page, “Built-in commands” card, you can change the phrases and add your own sites: an address starting with <b>https://</b> with <b>{'{q}'}</b> where the searched text goes; the site name must be fixed (no <b>{'{q}'}</b> before the first /). Scriibe sends nothing itself: the address opens in your default browser, and what you said only goes in encoded. Neither the searched text nor the site name is kept in the history or in the log. If the phrase is not understood, the indicator says “Unknown search site” or “Nothing to search for”. Your sites travel with the user (“Voice search sites” box) but are <b>unticked on import</b>: read over the host of each one, because an imported site opens when you say its phrase.</li>
        <li><b>Snippets</b>: <b>under the command key only</b>, a phrase you chose (for example “insert my email address”) pastes a text you wrote (several lines allowed, 5,000 characters at most). In the “Voice commands” page, “My snippets” card: a name, one or more phrases, the text. The phrase must be <b>all</b> you say (a single word is enough). The snippet is pasted <b>as it is</b>: no model, no dictionary, no typography; it <b>never</b> enters the history or the statistics, and the log only keeps its number and length. Your previous clipboard is <b>always put back</b> (even if “Restore the previous clipboard after pasting” is unticked) and the snippet is marked “do not keep” for the Windows clipboard history (Win+V) and for clipboard managers on the Mac. If pasting fails (for example the Accessibility permission is missing), the snippet stays in the clipboard and the indicator tells you so. Said without the key, the phrase stays ordinary pasted text. Your snippets travel with the user (“Voice snippets” box), but they are <b>unticked on export as well as on import</b>: a snippet can contain an address or an IBAN, and the file would hold it in clear; on import, the page shows the text of each one before you tick it.</li>
        <li><b>Applications</b>: <b>under the command key only</b>, a phrase you chose (for example “open the browser”) opens an application installed on this computer. In the “Voice commands” page, “My applications” card: you pick the application from the list of installed ones, then your phrase (a single word is enough; it must be <b>all</b> you say). <b>Only the applications in this list</b> can be opened, and nothing else: no command, no script, no option. Each time, Scriibe re-reads the list of installed applications and opens only that one; an application uninstalled since you picked it gives “Application not found”. The indicator says “Opening the application”; the log only keeps its number (never the name). This list <b>stays on this computer</b>: it is neither exported with the user nor restored from a backup made on another system. On Windows, these are the Start menu shortcuts (Store apps without a shortcut are not listed). Said without the key, the phrase stays pasted text.</li>
        <li><b>New email</b>: <b>under the command key only</b>, “new email” (or “new mail”) opens a blank message in your default mail app; “new email monday meeting” fills in the <b>subject</b> (a leading “subject” word is dropped). Nothing is sent, and there is <b>no recipient</b>: Scriibe does not read your contacts, so “new email to Marie” puts “to Marie” in the subject. The subject is at most 200 characters, on a single line; it never goes into the history or the log. Said without the key, the phrase stays pasted text.</li>
        <li><b>Rewrite the selection</b>: <b>under the command key only</b>, select some text, then say in a few words (25 at most) what you want done with it: “look for mistakes”, “make it friendlier”, “shorten it”, “translate into French”. A phrase that is neither a command nor close to one becomes the <b>instruction</b>: the rewritten text replaces the selection, and a single {mac ? '⌘Z' : 'Ctrl+Z'} brings the original back (it is pasted, never typed). The selection <b>only goes to a cleanup engine on this computer</b>: llama.cpp, or LM Studio and Ollama at the address 127.0.0.1, localhost or [::1]. For an online engine (OpenRouter) or one on another machine (an LM Studio elsewhere in the house), tick “Allow sending the selection to this engine” in Voice commands, “Rewriting the selection” card: this consent covers this engine, this model and this address, and <b>falls as soon as any of the three changes</b>. Without consent, nothing is sent or replaced, and the indicator points you to the setting. If you switch to another application before Scriibe has read the selection, nothing is read or sent. If you switch while the model is working, the text is not pasted into the new one: it is only copied (without entering the clipboard history), and the indicator says so. Stay in the same window until it is pasted: Scriibe checks the application, not the tab or the document. If the model answers instead of rewriting (“Here is…”, “No mistakes found”, or a web address, an email address or a number that was not in your selection), nothing is replaced: “Rewrite not possible”. “Nothing to change”: the model gave the text back as it was. The selection is at most 3,000 characters. Neither the selection, nor the instruction, nor the rewritten text goes into the history or the log (only the lengths, the engine and the duration), and your previous clipboard is put back, as for a snippet. Without a selection, the instruction gives “Unknown command”. <i>Limit:</i> in a code editor, copying with nothing selected takes the whole line; Scriibe then believes it is selected and replaces it.{#if linux} <b>Not available on Linux</b>: Scriibe cannot read the selection there yet (the indicator says so).{/if}</li>
        <li><b>Turn a command off</b>: in the “Voice commands” page, each command has its own “On” switch. Unticked, it is no longer recognised: <b>without the command key</b>, its phrase goes back to being pasted as text; <b>under the key</b>, the badge says “Command turned off” and nothing is done. Its phrases, shortcuts and the command itself stay there (you can still edit or delete it): tick it again to get it back. The switch for all commands stays above and keeps its role; each command’s switch is kept when it is off. They follow the user (changing user changes the set of commands) and travel with the user at export for the built-in commands; an older user without this setting has every command on.</li>
      </ul>
      {@render tip('The phrases are changed in the “Voice commands” page: at least two words, and a phrase cannot serve two commands. A switch turns all the commands off. For now they only work on Mac.')}
      <div class="links">{@render go('Open the voice commands', 'commands')}</div>
    </div>
    {/if}
    {#if show('engines')}
    <div class="sec" data-help="engines" hidden={hideSec('engines')}>
      <h2>Engines and models</h2>
      <h3>What happens between your voice and the text</h3>
      <p>When you release the key, your sentence goes through several steps, each done by someone (or something) different:</p>
      <ol class="steps">
        <li><b>The microphone</b> records what you say while you hold the key. Nothing else: it is a plain sound file.</li>
        <li><b>The transcription</b> (Whisper, or Deepgram online) listens to this sound and writes the words. It is like a subtitler: it hears, it does not interpret. It writes what it thinks it hears, with approximate punctuation, and it can get a proper name or a rare word wrong.</li>
        <li><b>The text corrections</b> apply fixed rules, with no model and no waiting: dictated signs (“point à la ligne”, “ouvrez la parenthèse”), lists, and your dictionary (“cloud code” → “Claude Code”).</li>
        <li><b>The cleanup</b> is done by a <b>language model</b> (llama.cpp on this computer, or OpenRouter online). It understands the meaning: it removes the “uh”s and false starts, fixes the punctuation, rephrases if the mode asks for it, and translates if you hold the translation key. It follows the instruction of the chosen mode, and a safeguard checks that it has not answered in your place or invented text.</li>
        <li><b>The French typography</b> puts the spaces before “?” or “:”, the « » and the apostrophes right, then Scriibe <b>pastes</b> the result where your cursor is.</li>
      </ol>
      {@render tip('So two different models work one after the other: the one that listens (Whisper) and the one that writes (the cleanup model). They do not do the same job, and you can choose one locally and the other online.')}
      {@render tip('Two words not to mix up: the “cleanup” (“mise au propre”) is the automatic tidying that follows every dictation (the step above, with the chosen mode); the “rephrasing” (“reformulation”) is the voice command on a selection, under the command key (“reformule en plus court”). They are two different functions.')}

      <h3>A program, a model: what is the choice for?</h3>
      <p>Each step has two parts. The <b>program</b> (<i>whisper-server</i>, <i>llama-server</i>) is the engine: small, it knows how to run a model. The <b>model</b> is a big file that holds everything the artificial intelligence has learned: it is what makes the quality. The same program can run very different models, hence the choice.</p>
      <p>Choosing a model means choosing a compromise between four things:</p>
      <ul>
        <li><b>Quality.</b> A big model hears better (Whisper “small” more than “base”) or writes better (a 3-billion-parameter model more than a 0.5-billion one). A small model makes more mistakes: a misheard word, a badly rephrased sentence, a false start (“no, sorry”) left uncorrected.</li>
        <li><b>Speed.</b> A big model does more calculations, so it takes longer. On a laptop without a real graphics card, Whisper “small” takes several times longer than “base”, and a 3-billion-parameter writing model takes about ten seconds per sentence. An online service answers in about two seconds, because it runs on powerful machines.</li>
        <li><b>Space and memory.</b> A model takes from a few hundred MB to several GB on disk, and as much in memory while it works. A 2 GB graphics card cannot hold a 2 GB model: Scriibe then switches to the processor by itself.</li>
        <li><b>Privacy and cost.</b> Locally, your voice and text stay on the computer, and it is free. Online (Deepgram, OpenRouter), it is fast, but your voice or your text goes to the service, and you need a key (often paid).</li>
      </ul>
      <p>If you have no precise idea, let the assistant choose: it measures your computer and suggests the combination that suits it, with the times that were really measured. You can <b>run it again whenever you want</b> (button above, or Engines and models) if you change computer, graphics card or mind. The assistant does not finish until a transcription engine and model are installed (unless an online engine has its key): it tells you what is missing. If your system is in Spanish, the dictation language is set to “Spanish”; if it is neither French, English nor Spanish, it is set to “multi”; on a powerful machine (graphics card, 12 GB of memory) it offers the Whisper “turbo” model.</p>

      <h3>What is the “Graphics card” field for?</h3>
      <p>It only matters for <b>cleanup with llama.cpp</b> (it does not appear for the other engines, and changes nothing for Whisper’s transcription). It tells <i>llama-server</i> which hardware should run the model. <b>Automatic</b> lets llama.cpp decide, and Scriibe falls back to the processor by itself if the model does not fit in the card’s memory. <b>CPU only</b> forces the processor. “List the cards” shows the ones <i>llama-server</i> can use. It helps on a laptop with two cards (one integrated, one dedicated) when the automatic choice goes wrong, or when the model is too big for the card.{#if mac} On a Mac, llama.cpp uses the Mac’s graphics card (Metal) by itself: Automatic is almost always enough.{:else if linux} On Linux, the program Scriibe offers is the processor version: the field only has an effect with a <i>llama-server</i> built for a card.{/if}</p>

      <h3>Which version of the programs?</h3>
      <p>The programs Scriibe installs itself are <b>managed</b>: each version of Scriibe pins the version of <i>whisper-server</i> and <i>llama-server</i> it was tried with, verified by the author’s signature. The Installation page shows that version (“b8123 (vulkan), managed by Scriibe”). A program installed another way (Homebrew, package manager) is a <b>system engine</b>: Scriibe only uses it when it has no managed engine, unless you tick “Use the system engines first” in Installation (advanced setting, for those who build llama.cpp themselves; takes effect the next time Scriibe starts).</p>
      <p><b>Going back to the previous version of a program.</b> Scriibe keeps the version that was serving before the last installation of a program (from an update, a button or the first start). If the new one gives you trouble, the “Installation status” card offers “Go back to the previous version” next to the program concerned. Before changing anything, Scriibe <i>tries</i> the previous version with your models, as it did for the new one: if it can no longer read them (a recent model may need a recent program), it is not put back, the page says why and nothing changes. If it passes the trial, it serves from the next dictation, never in the middle of one, and the version you left becomes the “previous” one: you can go back to it the same way. This only concerns a program managed by Scriibe; going back with Scriibe itself (Update tab) is another button.</p>
      <div class="links">
        {@render go('Choose the engines', 'engines', 'moteurs')}
        {@render go('Install a model', 'engines', 'install-modeles-recommandes')}
        {@render go('Compare with the dictation bench', 'measures', 'bench-banc-de-dictee-les-17-phrases-de-scribe')}
      </div>
    </div>
    {/if}
    {#if show('privacy')}
    <div class="sec" data-help="privacy" hidden={hideSec('privacy')}>
      <h2>On this computer or online</h2>
      <p>{privacySummary}</p>
      <ul>
        <li><b>Whisper</b> (transcription) and <b>llama.cpp</b> (cleanup) run on this computer: your voice and text stay on the computer.</li>
        <li><b>Deepgram</b> receives the recording of each dictation, once the key is released (nothing outside your dictations); <b>OpenRouter</b> receives the transcribed text to clean it up.</li>
        <li><b>Memory</b>: Whisper stops after 10 minutes without dictation and comes back when you press the key, while you speak; llama.cpp’s cleanup model is freed after 30 minutes by default (adjustable, for both: from 1 minute to 1 hour, or “Never”). <i>Why:</i> they take several GB of memory. After a release, the first dictation is slower: on a computer without a graphics card, count 15 to 45 s for the local model; preloading at launch avoids it for the first one.</li>
        <li>The words in “Words to write exactly” go along with the dictation: to Deepgram and OpenRouter if you use them.</li>
        <li>Translation always goes through the cleanup engine, even in Literal mode.</li>
        <li>Choose “None” as the cleanup to load no model at all: the text is transcribed as is (dictated signs, dictionary, typography). The modes and translation are then unavailable.</li>
        <li>The history, the dictionary, the settings and the bench runs stay on this computer, in the data folder (Data and system).</li>
        <li>History, “History privacy” card: uncheck “Keep the text of dictations” to keep only the statistics (date, app, words, duration, times), or “Keep the history” for a number of days: older dictations are deleted, only per-day totals remain, without text, for Home. A preview of the number of dictations affected is shown before any deletion. This does not change what Deepgram or OpenRouter receive during the dictation.</li>
        <li>The Deepgram and OpenRouter keys are never displayed or written to the log; {#if mac}they are stored in the Mac’s keychain.{:else if linux}on Linux, they are stored in the desktop keyring (Secret Service, libsecret-tools package); without a keyring nothing is saved and you give them through environment variables, before launching Scriibe.{:else}they are stored in the Windows Credential Manager.{/if}</li>
      </ul>
      <div class="links">{@render go('The engines', 'engines', 'moteurs')}{@render go('History privacy', 'history', 'conservation')}</div>
    </div>
    {/if}
    {#if show('profile')}
    <div class="sec" data-help="profile" hidden={hideSec('profile')}>
      <h2>Profile</h2>
      <h3>Several users</h3>
      <p>If several people dictate on the same computer (or if you want to keep two uses apart), each has their own <b>user</b>: their dictionary, custom modes, commands, history and statistics, and their personal settings (first name, gender, languages, chosen mode, history retention). The keys, microphone, sounds, engines, appearance and API keys stay those of the computer, shared by everyone. Everything is stored in the data folder, under “utilisateurs”. A person on their own has a single user (“Principal”) and sees almost nothing of this chapter.</p>
      <ul>
        <li><b>Managing users.</b> Profile, “Users” card: “Create a user” (empty, or copied from the active user: their personal settings and dictionary, never the history or the statistics), “Rename”, “Use” to switch to another, “Set aside”.</li>
        <li><b>Switching between them.</b> From the “Users” card or, as soon as there are two users, from the “User” submenu of the icon {trayNear}, which ticks the active user. There is no keyboard shortcut, so you never switch without noticing. Switching is refused during a dictation. The page reloads; Home greets you with the active user’s name (if your first name is empty) and shows their statistics. The start of the model’s instruction changes (words, mode, gender): the model is preloaded again and the first dictation after that may be a little slower.</li>
        <li><b>Setting aside.</b> (The button replaces “Delete”: nothing is erased.) After confirmation, the user’s folder is moved to “utilisateurs-supprimes”, in the data folder: Scriibe never erases it. To take it back, put its folder back in “utilisateurs” by hand, then relaunch Scriibe. The active user cannot be set aside: switch to another one first.</li>
        <li><b>Two windows, or the icon while the page is open.</b> If the user changes while the page is open, it notices within a few seconds and reloads. If you save just before, Scriibe refuses to write to the other user, reloads the page and tells you: nothing is mixed up, but what you had just done has to be redone.</li>
      </ul>
      <p>The full backup (Data and system) contains the active user and the computer’s settings: to back up everyone, make one for each user, switching from one to the other.</p>
      <div class="links">{@render go('Manage users', 'profile', 'utilisateurs')}</div>

      <h3>Exporting and importing a user</h3>
      <p>To take your setup to another computer, back it up or give it to someone: Profile, “Users” card, “Export…” on the user’s row (the active user or another: so you can export before setting a user aside). Scriibe shows what will leave, by category, with a box each and the list one click away, then opens the system’s “Save as” box{#if linux} (on Linux, where it does not exist yet, the file is placed in the Documents folder). An existing file is never overwritten{/if}. The <b>.scriibe.json</b> file is not encrypted: read it before sharing it.</p>
      <ul>
        <li><b>What leaves.</b> Personal settings (languages, gender, chosen mode, Simple’s fidelity, modes hidden from the menu, list bullet, voice commands and their phrases), words, corrections, custom modes (with or without their examples), the edited instructions of the built-in modes, custom commands and their phrases. The <b>first name and display name</b> are unticked by default.</li>
        <li><b>What never leaves.</b> API keys, history, statistics (and the settings that control how long they are kept), the trial bench and the computer’s settings (keys, microphone, sounds, engines, appearance). To save everything, there is the full backup.</li>
        <li><b>Importing.</b> “Import a user…”, then choose the file (on Linux, type its path). Scriibe refuses anything that is not a user file or is too big, then shows a preview: a name to give and a box per category. <b>An import always creates a new user</b>, which does not become active by itself, and touches none of the existing ones; a name already taken gets a number. Same limits and rules as the dictionary and command imports: new identifiers, numbered titles, unreadable shortcuts set aside. Read a file that comes from someone else: a correction replaces a word in all your dictations, an instruction is given to the model, a command presses a shortcut in the app.</li>
      </ul>

      <h3>Users and earlier versions of Scriibe</h3>
      <p>On the first launch that stores the data per user, Scriibe first makes a <b>backup</b> of your files in “sauvegarde-avant-utilisateurs-<i>date</i>” (in the data folder), then creates the user “Principal” with your first name, dictionary, history and statistics. Scriibe never erases this folder: delete it yourself once you are sure you will not go back. It keeps your history as it was, dictated texts included, even if you later set “Keep the text” to off; uninstalling sends it to the Trash with the rest.</p>
      <ul>
        <li><b>Going back to an earlier version of Scriibe.</b> It does not know about users: it reads the data folder without error, but your dictionary, modes and history will look empty. To get them back, quit Scriibe, then put the files of the backup folder (settings.json, dictionary.json, history.json, history-totals.json) back by hand at the root of the data folder. If you later relaunch the new version, it picks up the existing user instead of making a new one.</li>
        <li><b>Copying Scribe’s folder over it.</b> If you copy Scribe’s data folder into a folder already organised by user, Scriibe keeps your user as it is and merges nothing: the copied files are set aside in a new backup. To bring in Scribe’s data, copy its folder before the first launch of this version of Scriibe.</li>
        <li><b>If the storage change fails.</b> Scriibe keeps the old layout for that launch and tries again at the next one; the log gives the reason, and the “Users” card warns that users are not available.</li>
      </ul>
    </div>
    {/if}
    {#if show('indicator')}
    <div class="sec" data-help="indicator" hidden={hideSec('indicator')}>
      <h2>Appearance</h2>
      <p>During the dictation, a small pill at the bottom of the screen shows where Scriibe is, without you having to look elsewhere. It never takes the focus: what you type keeps going into your app. <i>Why:</i> without it, you would not know whether Scriibe hears you until you had spoken into the void.</p>
      <div class="samples">
        {#each [['Listening', 'listening'], ['Cleaning up', 'working'], ['Pasted', 'done']] as [name, state] (state)}
          <div class="sample">
            <div class="stagebox"><OverlayView view={sample(state as View['state'])} levels={curve} inline /></div>
            <span class="muted">{name}</span>
          </div>
        {/each}
      </div>
      <ul>
        <li><b>Listening</b>: “Listening…”, or a dot or a curve that follows your voice depending on the style. “I can’t hear anything…” or “I can barely hear you…” if the microphone is too weak.</li>
        <li><b>Cleaning up</b>: a turning arc (with “Cleaning up…” in the pill), while the text is transcribed and cleaned up. For a translation, the language is announced.</li>
        <li><b>Pasted</b>: a ✓ confirms that the text has arrived.</li>
        <li>{#if linux}There is no icon on Linux yet: the state can be read in the page’s sidebar.{:else}<b>{trayIcon}</b> always changes colour: <b>grey</b> at rest, <b>red</b> while listening, <b>orange</b> while processing, <b>green</b> once the text is pasted, <b>blue</b> for a message. It is useful when the pill is turned off.{/if}</li>
        <li><b>Error</b>: when a command is not recognised or cannot be done, or when the dictation fails (microphone, transcription), the pill stays on screen with what happened, until you click its ✕ or dictate again. For a command, a short low sound goes with it (unless you turned the sounds off). Clicking the ✕ is designed not to take the focus (your app keeps it); if, on your system, typing no longer goes into your app after a click, click in your app again.</li>
        <li><b>Command and translation</b>: during a command dictation the indicator takes its own colour (pink by default) and shows a “›_” mark; during a translation it turns orange by default with “A→”. You see at a glance which mode you started, without relying on colour alone. Both colours are chosen in Appearance (“Command colour”, “Translation colour”). The “dot” style, too small for a mark, only changes colour. Command wins over translation, as when dictating.</li>
        <li>Three styles (pill, plain dot, level meter), three positions, twelve colours and an adjustable transparency. The pill is on by default; it is turned off in the settings. The window appearance (light, dark or the system one) is set in the same place, Appearance.</li>
      </ul>
      <div class="links">{@render go('Adjust the indicator', 'appearance', 'indicateur')}</div>
    </div>
    {/if}
    {#if show('data')}
    <div class="sec" data-help="data" hidden={hideSec('data')}>
      <h2>Data and system</h2>
      <h3>Launching Scriibe when you log in</h3>
      <p>Data and system, “Launch at startup” card: tick the box and Scriibe starts by itself when you log in, <b>without a window</b>: the icon {trayNear} is there and the dictation key is ready. It is off by default; unticking removes the entry. {#if mac}The entry is shown in System Settings → General → Login Items (macOS may show a “background item added” notification, that is normal). If you move Scriibe.app, start it once by hand: the entry updates itself. If you turned it off in System Settings, the box is unticked; ticking it again turns it back on.{:else if linux}The entry is a file in ~/.config/autostart, shown in your desktop environment’s “Startup Applications”. If you move Scriibe, start it once by hand: the entry updates itself.{:else}The entry is shown in Task Manager, “Startup apps” tab; if you turn it off there, the box is unticked, and ticking it again turns it back on. If you move scriibe.exe, start it once by hand: the entry updates itself. No black window opens at startup.{/if}</p>

      <h3>Backing up and restoring your data</h3>
      <p>Data and system, “Back up and transfer” card, at the top (full backup): “Save a backup” writes a single file (.scriibe.json) with your settings and modes, your dictionary, your history and your statistics. Scriibe reads it back before saying “done”. The file is unencrypted and the history contains the texts you dictated: keep it wherever you like, but not inside Scriibe’s folder. API keys, downloaded models, trial benches and logs are not part of it. “Restore a backup” first shows what will be replaced, asks for your agreement, keeps a copy of the current state in the data folder (avant-import-…) and then restarts Scriibe. If the backup comes from another system, this computer’s keys, microphone, sounds and model paths are kept. Further down, the same card has one line per export and import of a part (user, dictionary, modes, voice commands): each button opens, on its own page, the export or import card you can also find there; history retention is a link to its card.</p>

      <h3>Uninstalling Scriibe</h3>
      <p>Data and system, “Uninstall Scriibe” card (or, for troubleshooting, the “scriibe desinstaller” command, which shows the exact list with “--liste” without touching anything). Scriibe first shows <b>the exact list</b> of what goes, with sizes, and of what stays; offers a <b>backup</b> (ticked); then asks for a last confirmation. If the backup fails or is cancelled, nothing is removed. Everything goes <b>to the Trash</b> ({mac ? 'the Mac’s' : linux ? 'your desktop’s' : 'Windows’'}), so it is recoverable until you empty it: your settings, your dictionary, your history, the downloaded engines, the window caches and the program itself. The “Keep my downloaded models” box leaves the models folder in place for a reinstall. Models stored elsewhere (LM Studio, for example) are never touched; a link to a model is removed without touching the model. API keys are erased {mac ? 'from the keychain (macOS may ask for access again, up to once per key; otherwise: Keychain Access, search “Scriibe”)' : linux ? 'from the desktop keyring (“secret-tool clear service Scriibe account openrouter” if needed); also remove DEEPGRAM_API_KEY and OPENROUTER_API_KEY from your shell profile if you had them there' : 'from Credential Manager (Windows Credentials, “Scriibe”)'}, and the startup entry is removed. {#if mac}Scriibe’s permissions are removed too (if needed: System Settings → Privacy & Security): after a reinstall, macOS asks for them again, Input Monitoring (the key), Accessibility (pasting) and Microphone, and Scriibe must be relaunched after each. If you remove Scriibe from one of these lists with the “−”, the “+” finds it again with ⌘ + Shift + G, typing ~/Applications. {/if}Finally Scriibe closes, a helper does the work and a last message says what was removed and what remains. The button is greyed out if the SCRIIBE_DATA variable is set (trials), and a compiled or shared program is not removed.</p>
    </div>
    {/if}
    {#if show('measures')}
    <div class="sec" data-help="measures" hidden={hideSec('measures')}>
      <h2>Measurements and trials</h2>
      <p>These tools are not for everyday use: they answer a precise question. Choose them according to what you want to know.</p>
      {@render question('Does Scriibe work well for me, for real?', 'The Test bench (Measurements and trials): you read 17 tricky phrases (hesitations, false starts, questions, dictated signs), and each one is checked automatically. It shows what Whisper heard, what would be pasted, the time of each step, and the microphone level.')}
      {@render question('The bench phrases are not in the right language.', 'They follow the dictation language (Dictate → “Dictation language”), not the interface language: Whisper transcribes in the language chosen, so you read phrases in that language. To read the 17 phrases in English, choose “English”, then put “French” back when you have finished. The typing test, on the other hand, follows the interface language.')}
      {@render question('What did a change modify?', 'Each bench run is kept with its settings (version, engines, models, microphone). Do a new run after changing a setting or installing an update, then “Compare two runs”: the changed words, and the checks gained or lost. That is how you judge Whisper “small” against “base”, or the cloud against local.')}
      {@render question('Which engine should I choose on my computer?', 'The Home assistant suggests a setup according to the cores, the memory and the graphics card, with the times measured on an ordinary laptop. A bench run then tells you whether it suits you. Careful: a single run of 17 phrases gives a trend, not a firm measurement; reading the phrases again also changes what Whisper hears.')}
      {@render question('How do I find the dictations the model touched up?', 'In the History, tick “Rewritten dictations”: only the dictations whose cleanup changed the text remain (the “Rewritten” badge marks them too), whatever the mode, Simple included. The filter combines with the period, the app and the searched words. Not counted: a dictation the guard rejected (your raw text was pasted), one that was skipped or too short for the model, or whose text did not change. If the text of dictations is not kept, there is nothing to compare: the dictation counts as soon as the model answered.')}
      {@render question('How long do I wait?', 'The History gives, for each dictation, the transcription time, the cleanup time and the total since the key was released. The Log keeps one line per step (never the text).')}
      {@render question('Which model cleaned up my dictation?', 'The History shows it under each dictation where the model worked: “Model used: …” (cleanup, translation, a reply the safeguard rejected, and also a model failure). Nothing is written for a short or skipped dictation, or one without cleanup, since no model was called. Dictations made before this feature do not have this information.')}
      {@render question('How much time did I save each day?', 'The title of each History card gives, after the number of dictations and words, the time saved that day (for example “12 dictations · 340 words · 14 min saved”). The calculation is the one of Home, dictation by dictation, at your typing speed.')}
      {@render question('How is the time saved shown on Home calculated?', `For each dictation, Scriibe compares the time spent speaking with the time it would have taken you to type the same text, at your typing speed (set to ${v?.typingWPM ?? 40} words per minute in “My typing speed”, for the whole history, purged days included: only the day’s totals remain).`)}
      {@render question('What is my real typing speed?', 'In Measurements and trials, “My typing speed”: you copy out a text of a few lines, the timer starts at your first letter, mistakes turn red, and the attempt stops when the text is identical (or with “Finish”). The result is net (words of the text × share of correct letters ÷ minutes). Not kept: an attempt under 90% correct letters, shorter than 12 s, longer than 10 min or above 200 words/min. “Use” carries the average of the attempts kept over to your typing speed; the time saved is then recalculated for the whole history.')}
      {@render question('What is the report for?', 'Measurements and trials → “Report to paste to me” → “Copy the report” puts the installation state, the last bench run and the last lines of the log on the clipboard: that is what to paste so that you can be helped with a problem.')}
      <div class="links">{@render go('Measurements and trials', 'measures', 'bench-banc-de-dictee-les-17-phrases-de-scribe')}{@render go('Report and log', 'measures', 'journal-rapport-a-me-coller')}</div>
    </div>
    {/if}
    {#if show('problems')}
    <div class="sec" data-help="problems" hidden={hideSec('problems')}>
      <h2>Common problems</h2>
      {@render question('Scriibe hears nothing.', `The microphone level shows in the Test bench (Measurements and trials). ${mac ? 'On Mac, check “Microphone” in System Settings → Privacy & Security: Scriibe’s switch must be on; then quit Scriibe and restart it.' : linux ? 'Check the input volume in the system’s sound settings.' : 'On Windows, check Settings → Privacy → Microphone: microphone access must be allowed.'} Also check the chosen microphone (Dictate → Microphone).`)}
      {@render question('Nothing is pasted, or a phrase is missing.', `Look at the log (Measurements and trials, at the bottom of the page): each dictation leaves a line there, “collage: … signes envoyés à …”. If the line says “copié seulement”, the text is on the clipboard: ${pasteKey} pastes it. ${pasteNote} If the line says the text was sent but nothing appears, the app did not read the clipboard: try in ${editor} to see whether the problem comes from the app, and copy the report.`)}
      {@render question('My key does nothing.', `Dictate → “Test my key”, then hold the key: if Scriibe does not switch to listening, another program may be capturing it (macro tool, keyboard software). Choose another key or a combination. ${mac ? 'On Mac, first check that Scriibe has the “Input Monitoring” permission (System Settings → Privacy & Security), then quit Scriibe and restart it: without it, the log says that macOS refuses the global key.' : linux ? '' : 'If the log mentions a refused keyboard hook, restart Scriibe.'}`)}
      {@render question('The indicator stays stuck waiting although I released the key.', 'Most of the time, pressing the dictation key again and releasing it is enough: the indicator unblocks. If it stays stuck anyway, open the journal (Measurements and trials, at the bottom of the page) to see the last step recorded, or quit Scriibe and start it again.')}
      {@render question('The beginning of my sentence is lost.', `With a Bluetooth headset, the system switches to “hands-free” mode when the microphone opens (1 to 3 s): wait until the pill shows “Listening…” before speaking, or better, choose a wired or USB microphone in Dictate → Microphone. A laptop microphone is often weak: the Test bench shows its level.`)}
      {@render question('The first phrase after a long pause is slow.', 'To give memory back, Whisper stops after 10 minutes without dictation and llama.cpp’s cleanup model after the set duration (“Keep the model loaded”). They come back when you press the key: Whisper in about a second, the local model in 15 to 45 s without a graphics card. Choose “as long as Scriibe is running” to keep it loaded.')}
      {@render question('A program or a model is missing.', `Engines and models (installation cards): whisper-server, a Whisper model (ggml-base.bin to begin with), and for local cleanup llama-server and a GGUF model. Each download shows its size and source before asking for your consent; an interrupted connection resumes where it stopped.${mac ? ' On Mac, Scriibe’s update installs them; to have them right away, use Homebrew: “brew install whisper-cpp” and “brew install llama.cpp”.' : ''}`)}
      {@render question('With llama.cpp, cleanup does not start.', 'It needs llama-server and a .gguf model file (Engines and models, installation cards, which tell you what is missing). If the engine log mentions memory, try “CPU only” in Engines and models → Graphics card: on a 2 GB card, the model does not always fit.')}
      {@render question('My question got an answer instead of being written.', 'The safeguard rejects most of these outputs: a mode that rephrases tries again in Simple, otherwise the text is pasted without cleanup. If one gets through with a custom mode, add a question example to that mode.')}
      {@render question('Whisper writes “Mardi” or “Vendredi” with a capital letter.', 'In French the days are written without a capital, but Whisper sometimes writes them the English way. It is only a matter of presentation: the meaning does not change. When a cleanup model is active, it fixes this; without it (Literal mode, cleanup “None”), the capital stays. To avoid it, add an automatic correction “mardi” → “mardi” in the Dictionary (one per day): it replaces any spelling with yours, capital included. Careful, it also puts the day in lower case at the start of a sentence.')}
      {@render question('A word is always misspelled.', 'Add it to “Words to write exactly”, or an automatic correction (what Whisper hears → what it should write). A bigger Whisper model hears better but takes longer: the Test bench lets you measure it on your phrases.')}
      {@render question('The music or video does not stop.', `Check that “Pause music or video” is ticked (Dictate). The log says what Scriibe sees: “rien ne joue” lists the audio apps and their level, “pause demandée” says who the command went to. During a call, nothing is paused, on purpose.`)}
      {@render question('The window is empty or does not open.', mac ? 'Click the icon in the menu bar → “Open Scriibe”. Closing the window does not quit Scriibe: to stop it, “Quit Scriibe”.' : linux ? 'Search for “Scriibe” in the application list, or click its icon at the top right → “Open Scriibe”. Closing the window does not quit Scriibe: to stop it, “Quit Scriibe”.' : 'Right-click the icon near the clock → “Open Scriibe”. If WebView2 is missing, the same interface opens in your browser. Closing the window does not quit Scriibe: to stop it, “Quit Scriibe”.')}
      {@render question('How do I update?', `Data and system: “Check for a new version” tells you whether a version newer than yours is published (version, date, source); no account or token is needed. ${mac ? '“Install and restart” asks for confirmation, downloads the new version, replaces the Scriibe.app application and restarts it, keeping the old one alongside.' : linux ? '“Install and restart” asks for confirmation, downloads the new version, replaces the scriibe program and restarts Scriibe, keeping the old one alongside (scriibe.old).' : '“Install and restart” asks for confirmation, downloads the new version, replaces scriibe.exe and restarts Scriibe, keeping the old one alongside (scriibe.exe.old).'} The automatic search (every 6 hours) is unticked at first. That page also explains what goes out on the Internet, which is nothing personal.`)}
      {@render question('How do I choose another version, or put back one older than 0.14.0?', `In Data and system → Update, “Choose a version” lists the published versions Scriibe can verify (signed by the author, since 0.14.0): newer, the same or older. For an older one, Scriibe asks what to do with your settings: keep the current ones, or use the ones you had when you left that version (suggested by default when that version cannot read your current settings). Your current settings are saved first; the history, the dictionary and the users are never touched; the version you leave is no longer offered on its own. A version older than 0.14.0 has no signature: Scriibe does not install it. To put one back anyway: back up your data, download the file for your system from https://github.com/scarou/Scriibe/releases (${mac ? 'Scriibe-…-macos.zip' : linux ? 'scriibe-linux-x64.zip' : 'scriibe-windows-x64.zip'}), close Scriibe, ${mac ? 'replace Scriibe.app in the Applications folder with the one from the zip' : linux ? 'replace scriibe with the one from the zip (chmod +x scriibe), keeping the old one alongside' : 'replace scriibe.exe with the one from the zip, keeping the old one alongside'}, then start Scriibe again. These old versions have neither “Go back”, nor start-up watching, nor file checking, and show recent settings without being able to change them.`)}
      {@render question('How do I go back to the previous version, or repair by hand?', `After an update, the old version is kept next to the new one. In Data and system → Update, “Go back to the previous version” puts it back (nothing is downloaded) and restarts Scriibe. If Scriibe no longer starts, close it and type in a terminal ${mac ? '/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir (Scriibe.app must be in Applications; elsewhere, replace the start with its path; it reopens through “open”, like a double-click)' : linux ? '~/scriibe/scriibe revenir (or the path where you put scriibe)' : 'C:\\scriibe\\scriibe.exe revenir (or the path of the folder where you put scriibe.exe; scriibe is not in the PATH)'}. If the program has vanished (power cut during an update) but the old one is still alongside: ${mac ? 'in Applications, rename Scriibe.app.old to Scriibe.app (remove “.old”), then open Scriibe. Scriibe.app.old is the old application, kept as it was; its name ends in .old, so macOS does not take it for an application and does not make a second Scriibe of it. Do not launch it and do not delete it.' : linux ? 'in Scriibe’s folder, mv scriibe.old scriibe, chmod +x scriibe, then launch it.' : 'in Scriibe’s folder, rename scriibe.exe.old to scriibe.exe, then launch it.'}`)}
      <div class="links">{@render go('Installation', 'engines', 'install-etat-de-linstallation')}{@render go('Report and log', 'measures', 'journal-rapport-a-me-coller')}{@render go('Update', 'data', 'update-version')}</div>
    </div>
    {/if}
    {#if show('about')}
    <div class="sec" data-help="about" hidden={hideSec('about')}>
      <HelpAbout />
    </div>
    {/if}
  </section>
</div>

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
  .go { font-size: 0.9rem; }
  .samples { display: flex; gap: 10px; flex-wrap: wrap; margin: 10px 0; }
  .sample { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .stagebox { min-width: 150px; min-height: 64px; display: flex; align-items: center; justify-content: center; border-radius: 10px; background: var(--stage); }
</style>
