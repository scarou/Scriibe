# Help

How to use Scriibe, and what each thing is for. The **→** buttons open the right setting; the **?** on each card opens the explanation that concerns it.

## Getting started {#start}

Scriibe writes for you in any app: you hold a key, you speak, you release, and the text, clean and punctuated, is pasted where your cursor is.

**First time?** Follow “Installing Scriibe step by step”, below, instead: every word is explained there.

1. **Install Scriibe, then let it set everything up.** At first launch, Home measures your computer and suggests what suits it: the transcription program, the cleanup program and their models, each with its size and its source. A single button, “Install everything”, is your agreement for the whole list: nothing is downloaded without it, and every file is checked on arrival.
2. **Allow, and try.** While things download, Home guides the system permissions{{if mac}} (microphone, input monitoring, accessibility){{/if}}{{if windows}} (the microphone){{/if}}{{if linux}} (the GNOME windows){{/if}}, then has you dictate a first sentence in its own window.
3. **Dictate.** Click in a document, hold **{{dictate}}**, say a sentence, release: it is written.

[→ Home](tab:dashboard) [→ Engines and models](tab:engines) [→ The key and the microphone](tab:dictate#dictee)

The window has eleven pages, arranged in four groups in the left menu: **Use** (Home, History), **My dictation** (Dictate, Writing style, Dictionary, Voice commands), **Configure** (Engines and models, Profile, Appearance, Data and system) and **Advanced** (Measurements and trials); the **Help** is at the bottom. At first, the menu shows only part of them (the “Essentials” view): “Show everything (advanced view)”, above “Help”, shows the rest. Each card folds with a click on its title (the fold is remembered) and its “?” button opens the section of the Help that concerns it. Appearance: light, dark or automatic theme (the system’s), interface language, and the “Animated logo” and “Animated wave on Home” boxes (“Animations” card: the logo’s cursor blinks slowly, the wave on Home ripples; unchecked, or if the system reduces animations, they stay still). Home greets you by your first name: by default the one of the computer account (on Windows, the login name), editable in Profile, “First name and gender” card (leave it empty to take the account’s).

> To check the microphone and see what Whisper hears, read a phrase from the dictation bench (Measurements and trials): it shows the microphone level before you go and dictate in a real app.

[→ Run the first-launch assistant again](action:assistant)

### Installing Scriibe step by step

This path is written for someone who has never installed this kind of program: no computer knowledge is needed. Do the steps in order, one at a time. Each step ends with “**It worked when…**”: if that is not the case, do not go on to the next one and look at the “Common problems” section. **If you are reading this inside Scriibe, steps 1 to 3 are already done**: start at step 4.

{{if windows}}**What you need**: a PC with Windows 10 or 11, an Internet connection and a microphone. Allow a quarter of an hour, mostly waiting for downloads. No account or administrator right is needed. The same path, with more details, is in the guide “Install Scriibe on Windows”, at https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_WINDOWS.en.md{{/if}}{{if mac}}**What you need**: a Mac with an Apple chip (M1 or later, see the Apple menu → “About This Mac”) running macOS 14 or later, an Internet connection and a microphone (the Mac’s is enough). Allow a quarter of an hour, mostly waiting for downloads. The same path, with more details, is in the guide “Install Scriibe on a Mac”, at https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_MACOS.en.md{{/if}}{{if linux}}**What you need**: a PC running Ubuntu 25.04 or later, with its original desktop (GNOME), an Internet connection and a microphone. Allow a quarter of an hour, mostly waiting for downloads. The same path, with more details and the known error messages, is in the guide “Install Scriibe on Linux”, at https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_LINUX.en.md{{/if}}

**Step 1 — Download the installer.** Scriibe is downloaded from a single address, its author’s: https://github.com/scarou/Scriibe. Do not get it anywhere else.

{{if windows}}1. Open your browser (Edge, Chrome…) and type this address: https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-windows-setup.exe
2. If the browser asks you to confirm the download (“Keep”, sometimes behind the three dots “…”), accept.

**It worked when** the file “Scriibe-windows-setup” is in your Downloads folder. Windows often hides the end of file names: the file may show as just “Scriibe-windows-setup” (type “Application”).{{/if}}{{if mac}}1. Open your browser (Safari, for example) and type this address: https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-macos.dmg (a public page, no account).
2. The file arrives in your Downloads folder.

**It worked when** the file “Scriibe-macos.dmg” is in your Downloads folder. A “.dmg” file is a disk image: a kind of virtual USB stick that holds the application.{{/if}}{{if linux}}1. Open your browser and type this address: https://github.com/scarou/Scriibe/releases/latest/download/installer-scriibe-linux.sh
2. If the browser asks what to do with the file, choose to save it.

**It worked when** the file “installer-scriibe-linux.sh” is in your Downloads folder. It is a small script: a list of commands you can read before running it.{{/if}}

**Step 2 — Install Scriibe.**

{{if windows}}1. Open File Explorer (the yellow folder icon in the taskbar), click “Downloads” on the left, then double-click “Scriibe-windows-setup”.
2. If a blue “Windows protected your PC” window appears, click “More info”, then “Run anyway”. Windows warns because Scriibe has no paid signature; this happens only once.
3. Click “Next” (there is no “Install” button): no password or administrator right is asked.
4. Leave the “Run Scriibe” box checked, then click “Finish”.

**It worked when** the installer’s last window closes and Scriibe opens.{{/if}}{{if mac}}1. Open the Finder (the blue and white face icon at the bottom of the screen), then click “Downloads” on the left.
2. Double-click the file “Scriibe-macos.dmg”: a window opens, with Scriibe and the “Applications” folder.
3. Drag Scriibe onto “Applications” (hold the click, move, release).

**It worked when** you see “Scriibe” when you open the “Applications” folder.{{/if}}{{if linux}}On Linux, the installation goes through the **terminal**: a window where you type commands. You have nothing to understand, only to copy the command and paste it. The script asks for no administrator right.

1. Recommended: right-click the file, “Open With Text Editor”, and read it. It is under 150 lines, commented in French.
2. Open a terminal with the keys Ctrl + Alt + T.
3. Copy this command, paste it into the terminal with Ctrl + Shift + V (not Ctrl + V), then press Enter: `bash ~/Downloads/installer-scriibe-linux.sh`. If the terminal says the folder does not exist, replace “Downloads” with “Téléchargements”.
4. Answer “o” when the script asks whether you want to continue. If it shows a `sudo apt install …` command (system programs that are missing), it stops: copy it, run it yourself, then start again.

**It worked when** the script says Scriibe is installed.{{/if}}

**Step 3 — Open Scriibe for the first time.**

{{if windows}}1. The installer opened Scriibe. Later: Windows key, type “Scriibe”, Enter.
2. No black window appears: this is intended.

**It worked when** the Scriibe window opens and a small round icon appears near the clock, bottom right (if it is hidden, click the small arrow ^ to the left of the clock). Closing the window does not quit Scriibe: to reopen it, right-click the icon, then “Open Scriibe”.{{/if}}{{if mac}}1. In “Applications”, double-click “Scriibe”. macOS says it cannot verify the developer: click “Done”. Scriibe does not open, this is expected: Scriibe is not signed by a paid Apple account, and macOS warns about every program in that case. If the file really came from the address in step 1, you can go on.
2. Apple menu → “System Settings” → “Privacy & Security”. Scroll down to the “Security” part: a line says Scriibe was blocked. Click “Open Anyway”.
3. If the Mac asks for your password (your session’s), type it, then confirm with “Open”.

**It worked when** the Scriibe window opens and a small icon appears at the top right of the screen, near the clock (this is the menu bar). There is no icon in the Dock: this is intended. This warning appears only once.{{/if}}{{if linux}}1. At the end, the script starts Scriibe. Later: “Activities” button at the top left, type “Scriibe”, Enter.
2. You no longer need the terminal: Scriibe has its launcher in the list of applications.

**It worked when** the Scriibe window opens; a small icon also appears in the top bar, except on some desktops where the window is enough.{{/if}}

**Step 4 — Install everything.** The first time, Scriibe opens on Home. The engines (the programs that do the work) and the models (the big files that learned to hear and to write) are not there yet: Scriibe puts them in place for you, after your agreement.

1. Read the list: for each item, its name, its size and its source. Check the interface language and the dictation language.
2. Click “Install everything” (the total size is in the button, once the list is shown; it depends on the chain chosen for your computer: about 270 MB without a graphics card, 3.8 GB on a Mac): this is your agreement for the whole list. For another setup, the “Choose differently” link opens the assistant’s chains.
3. The bars move, one per item. You can go on with the next step in the meantime. If an item fails, the line says why: click “Try again”.

**It worked when** every bar is full and every line shows “✔ installed”.

**Step 5 — Allow, then try.**

{{if windows}}1. If Windows asks for access to the microphone, click “Yes”. Otherwise, nothing to do: if the microphone is blocked, a “Permissions” line appears under the bars with an “Open Privacy → Microphone” button: click it and turn microphone access on, including for desktop apps.
2. When everything is installed, click “Go to the test”. Click in the text area, hold **{{dictate}}**, say “Hello, I am testing Scriibe.”, release.
3. When the text arrives in the area, click “Finish”.

**It worked when** “It worked!” appears in the window. Windows asks for no other permission.{{/if}}{{if mac}}1. Under the bars, the “Permissions” block lists three things: **Microphone** (hearing your voice), **Input monitoring** (knowing when you hold the dictation key) and **Accessibility** (pasting the text where you write). For each one, click “Open the setting”, then turn Scriibe’s switch on in the list: the ✔ lights up by itself next to it. If macOS shows a request itself, click “Allow”.
2. If the “Relaunch Scriibe” button appears, click it: macOS takes some permissions into account only at startup.
3. When everything is installed, click “Go to the test”. Click in the text area, hold **{{dictate}}**, say “Hello, I am testing Scriibe.”, release. When the text arrives, click “Finish”.

**It worked when** the three ✔ are lit and “It worked!” appears in the window.{{/if}}{{if linux}}1. Home explains the windows GNOME is about to open, once: one to choose the **keyboard shortcuts** (one to dictate, one to dictate and translate, one to dictate a command), the other to allow **keyboard control**, which lets Scriibe write in your apps. GNOME refuses a single key: choose a combination, for example Ctrl + ← to dictate, Ctrl + → to translate, Ctrl + ↓ for a command, then click “Add”, and accept keyboard control.
2. Check the microphone: Settings → Sound → Input, the bar should move when you speak. At the first dictation, GNOME asks for microphone access (a “Share” window): click “Share”; Scriibe waits for your answer before transcribing.
3. When everything is installed, click “Go to the test”. Click in the text area, hold the dictation shortcut you chose, say “Hello, I am testing Scriibe.”, release. When the text arrives, click “Finish”.

**It worked when** “It worked!” appears in the window.{{/if}}

> If a step is stuck: the “Common problems” section answers the known cases. Otherwise, Measurements and trials → “Report to paste to me” card → “Copy the report”, and paste it into an issue on Scriibe’s GitHub page (https://github.com/scarou/Scriibe/issues, free account required). The issue is public; the report does not contain the text of your dictations.

[→ Run the first-launch assistant again](action:assistant) [→ Installation status](tab:engines#install-etat-de-linstallation)

### For experienced users

Comfortable with commands? You can install the engines yourself{{if mac}} (Homebrew: “brew install whisper-cpp” then “brew install llama.cpp”, in the Terminal){{/if}}{{if linux}} (package manager or compiling whisper.cpp and llama.cpp){{/if}}{{if windows}} (whisper.cpp and llama.cpp compiled or downloaded by hand){{/if}}, then tick “Use the system engines first” in the “The programs” card (taken into account at the next launch). The online engines (Deepgram, OpenRouter) need a key, saved in Profile. Installing by hand (zip archive), compiling Scriibe, updating by hand and special cases{{if linux}} (KDE desktop, X11 session){{/if}} are in the guide for experienced users: https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_{{if windows}}WINDOWS{{/if}}{{if mac}}MACOS{{/if}}{{if linux}}LINUX{{/if}}_EXPERT.en.md

## Dictate {#dictate}

Hold **{{dictate}}** all the time you speak; when you release, Scriibe transcribes, cleans up and pastes. Speak naturally: the “uh”s, false starts and repetitions are removed for you (except in Literal mode, or if the cleanup engine is “None”).

::: example
You say :: *“euh, le rendez-vous est à dix heures, non pardon, à onze heures”*
Scriibe pastes :: **Le rendez-vous est à 11 h.**
A false start (“non pardon”, “enfin”) keeps only the corrected version.
:::

::: example
You say :: *“est-ce que tu peux m’envoyer le devis avant vendredi midi”*
Scriibe pastes :: **Est-ce que tu peux m’envoyer le devis avant vendredi midi ?**
A question or a request stays a question: Scriibe writes it, it does not answer it (see “Common problems” if that happens).
:::

### Translating while dictating

{{if translate}}Add **{{translate}}** during the dictation{{/if}}{{if !translate}}On this system no translate key is set by default: choose one in Dictate (“Key held in addition to translate”), then hold it during the dictation{{/if}}: you speak in French, the text is pasted in **{{language}}**. The language is chosen in Dictate (“Translate into”), and so is the key (“Key held in addition to translate”).

::: example
You say :: *“tu peux me rappeler demain matin”*
Scriibe pastes :: **Can you call me back tomorrow morning?**
Here in English.
:::

Translation always goes through the cleanup engine, even in Literal mode: with OpenRouter, the text then goes online. Without an engine (“None”), {{if translate}}{{translate}} does not translate{{/if}}{{if !translate}}translation does not work{{/if}}: the text stays in French. *Why:* it is the model that translates, in a single call together with the cleanup; without a model, nothing can do it.

> The interface language and the dictation language are two different settings. The first changes Scriibe’s texts; the second (Dictate → “Dictation language”) says which language you speak: it is the one Whisper listens for, and the one of the Test bench and mode trial phrases. If you dictate in French with an English interface, leave it on “French”; to try the bench in English, choose “English”, then put “French” back afterwards, otherwise Whisper will transcribe your voice as English. If you dictate in Spanish, choose “Spanish”: Whisper listens for Spanish and the clean-up follows a Spanish instruction (“¿” and “¡” included); “Several languages” keeps the French instruction. The bench phrases stay in French.

### Hands-free

{{if gnome}}On GNOME (Wayland), hands-free mode does not exist: dictation follows the shortcut set in GNOME.{{/if}}{{if !gnome}}To dictate without holding the key: Dictate → “Hands-free” (ticked; it is off at first). A **short press** on **{{dictate}}** (under 0.4 s) starts listening and you can let go; a **second press** stops it, and Scriibe transcribes, cleans up and pastes as usual. **Esc** cancels the listening in progress: nothing is transcribed or pasted. Holding the key works as before, whether the mode is ticked or not.

While listening hands-free, you can type or switch windows: the dictation is pasted where you are at the second press. To translate, hold the translate key during the first (short) press. The mode does not apply to a combination of modifier keys only (left Shift, Ctrl + Alt…), which already waits a moment before listening so as not to get in the way of shortcuts. *Why 0.4 s:* a held press under 0.3 s is already ignored as a brush of the key, so a short press costs no held dictation.

> A hands-free dictation does not end by itself: remember the second press (or Esc) before walking away from the microphone.{{/if}}

### Choosing your keys

{{if gnome}}On GNOME (Wayland), the keys are **shortcuts set in GNOME**, not held keys: **{{dictate}}** to dictate{{if translate}}, **{{translate}}** to dictate and translate{{/if}}{{if command}}, **{{command}}** to dictate a command{{/if}}. To change them: GNOME Settings → Apps → Scriibe → Keyboard Shortcuts, then restart Scriibe. GNOME refuses a single key: use a combination with an ordinary key (a letter, an arrow, Space).{{/if}}{{if !gnome}}By default: **{{if mac}}right Option{{/if}}{{if linux,windows}}right Ctrl{{/if}}** to dictate, **{{if mac}}⌘{{/if}}{{if linux,windows}}Shift{{/if}}** in addition to translate. To change: Dictate → “Change…”, then **press directly** the key or combination you want (for example {{if mac}}left Option + F9{{/if}}{{if linux,windows}}left Ctrl + F9, or the Windows key{{/if}}) and release everything: Scriibe remembers it, and “Test my key” checks that it is recognised.

- {{if mac}}Possible: Option, Command (⌘), Fn, Ctrl, Shift, function keys (F1 to F20), Home, End, Page Up and Page Down. Not possible: letters, digits, Space, Enter and the arrow keys. On most Macs, F1 to F12 need Fn in addition, unless “standard function keys” is turned on.{{/if}}{{if linux,windows}}Possible: Ctrl, left Alt, Shift, the Windows key, function keys, “< >” (left of W), Pause, Insert… Not possible: letters, digits, Space and Enter. The arrow keys (Windows only: elsewhere they undo the selection the command acts on) and AltGr (it is used to type “@” or “€” on an AZERTY keyboard) are possible for translating and commanding, not for starting the dictation: nothing is typed during a dictation. The command key can also be a combination of up to three keys (for example right Ctrl + AltGr: the dictation key is already held, so this amounts to AltGr).{{/if}}
- {{if keys}}**The full list on this computer:** {{keys}}. In “Change…”, a key that is not in this list is refused; so is a key already taken (dictation, translation), with the reason.{{/if}}
- {{if mac}}**Modifier keys on their own**: Ctrl and Shift must be held for a fraction of a second (0.3 s) before listening starts; Option, ⌘ and Fn listen right away. *Why:* keyboard shortcuts (⌘C, Shift+letter) also press Ctrl and Shift, and must not open the microphone.{{/if}}{{if linux,windows}}**Modifier keys on their own** (left Shift, Windows, Ctrl + Alt…): you must hold them for a fraction of a second (0.3 s) before listening starts. *Why:* keyboard shortcuts (Ctrl+C, Shift+letter, Windows+E) press them too, and must not open the microphone.{{/if}}
- {{if linux,windows}}**Left Alt and Windows** would normally open the app menu or the Start menu on release, and the paste would lose the focus: Scriibe slips in a harmless key during the press to avoid it.{{/if}}
- An ordinary key in the combination (F9, “< >”) writes nothing in the app during the dictation.
- {{if mac}}**The Fn key** is offered on Mac, but has not yet been tried as a dictation key: if “Change…” receives nothing when you press it, choose another key.{{/if}}{{if linux,windows}}**The Fn key** is not seen by {{if linux}}Linux{{/if}}{{if windows}}Windows{{/if}} on most laptops: the keyboard handles it itself. If “Change…” receives nothing when you press it, that is the case; choose another key.{{/if}}{{/if}}

### Good to know

- Pressing **another key** during the press (for example {{dictate}} + a letter) cancels the dictation: it is a shortcut, not a dictation. *Why:* {{if mac}}⌘C{{/if}}{{if linux,windows}}Ctrl+C{{/if}} must not open the microphone for nothing.
- A dictation of **three words or fewer** is pasted without going through the model, in Simple mode (translation aside): it is faster, but an “uh” stays.
- What you had copied **comes back to the clipboard** after the paste (adjustable). *Why:* Scriibe uses the clipboard to paste, and must not take it from you. Only text is restored: an image or files copied before the dictation are lost.
- **“Pause music or video”** (Dictate, off at first): a video or music that is playing stops when you hold the key and resumes when you release. Scriibe looks at which apps are producing sound. A player with its own window (VLC, Spotify…) receives the Play/Pause command directly; browsers receive it through the keyboard’s Play/Pause key. {{if mac}}**With Chrome**, Chrome keeps its sound “open” for about ten seconds after a video is paused: so that an already stopped video is not restarted, Scriibe asks Chrome whether a page is really playing something, then pauses and resumes the video itself through the page (the keyboard key does not always stop YouTube). For this, once: in Chrome, View menu → Developer → “Allow JavaScript from Apple Events”, then accept macOS’s “Scriibe wants to control Google Chrome” prompt. Without it, a video paused less than ten seconds earlier may start again during the dictation. {{/if}}If that key starts a different app from the one that was playing, Scriibe cancels it. During a call (Teams, Meet, Zoom…), Scriibe touches nothing, and if you start something else during the dictation, it does not resume the old media. *Why:* interrupting a call or resuming the wrong player would be worse than letting it play.
- The **icon menu**, {{if mac}}in the menu bar{{/if}}{{if windows}}near the clock{{/if}}{{if linux}}in the top bar{{/if}}, opens the window, the data folder and the log, or quits Scriibe.{{if linux}} Some desktops do not show the icon: the window is enough, with “Quit Scriibe” in the page.{{/if}}
- **A selection** is replaced by the dictation: if a word or a group of words is selected when you release the key, the dictated text takes its place **without a capital letter at the start nor a period, comma or semicolon at the end**, since it fits in the middle of a sentence (the “?”, the “!” and ellipses stay; names from your dictionary and acronyms keep their capital). *Why:* Whisper puts a capital and a period on every dictation, which does not fit in the middle of a sentence. {{if mac}}Scriibe sends a ⌘C to find out whether a text is selected and puts your clipboard back right away.{{/if}}{{if linux,windows}}Scriibe sends a Ctrl+C to find out whether a text is selected and puts your clipboard back right away.{{/if}}
- **A question without a question word** (“You’re coming tomorrow”) can only be told apart by the intonation, which Whisper does not hear: it may put a period instead of the “?”, or the other way round. Say “question mark” at the end to be sure of the “?”.

[→ Dictate](tab:dictate#dictee)

## Writing style {#modes}

The mode decides what your text becomes. All of them keep your information and your questions, and must never answer what you dictate (a safeguard watches over this); the modes that rephrase change the tone, and Letter addresses the recipient formally (“vous”).

::: example
You say :: *“bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison”*
Scriibe pastes :: **J’ai regardé le devis que tu m’as envoyé et franchement ça me va, sauf le prix de la livraison.**
Simple: removes the “uh”s, punctuates, keeps your words.
:::

::: example
You say :: *“bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison”*
Scriibe pastes :: **J’ai examiné le devis que tu m’as adressé et, franchement, cela me convient, à l’exception du coût de la livraison.**
Formal: rephrases in careful French.
:::

::: example
You say :: *“est-ce que tu as pensé à réserver le restaurant pour l’anniversaire de maman”*
Scriibe pastes :: **Tu as pensé à réserver le resto pour l’anniv de maman ?**
A custom “SMS” mode, with three examples.
:::

- **Literal**: no model, only the dictated signs, the dictionary and the typography.
- **Simple** (default), **Formal**, and four professional modes: sophrology, IT and AI, official letters, sales.
- **Calmed (NVC)**: for tense exchanges (WhatsApp, social media). It rewrites in nonviolent communication: the facts without judgement, your feeling and your need in the first person, then a clear request put as a question. It rewrites freely: read the text before sending it, and check that it invents nothing you did not say.

### Fidelity to your dictation

After the model answers, a safeguard checks that it stayed faithful to your words; if not, your raw text is pasted and the message “Rewrite rejected” appears. Each mode has a fidelity level, and you can choose it for Simple (Writing style) and for your own modes:

- **Literal**: at least 90% of your words kept. Only punctuation and small corrections pass.
- **Light** (Simple’s default): at least 75% of your words kept on a dictation of eight words or more. Dictated command words (“parenthesis”, “colon”, “new line”) do not count.
- **Rephrased**: the text must stay close to your dictation, but the words may change (Formal and professional modes). For Simple, this level only loosens the check: the instruction stays “keep my words”.
- **Free**: the share of kept words is no longer checked (Calmed mode). The length, a question staying a question, the dictated signs and the absence of “Yes,” or “Here is” at the start are still checked.

So that the modes that rewrite match what concerns you (“je me sens délaissé” or “délaissée”), set your gender in Dictate: “Masculine” or “Feminine”. By default (“Not specified”), the model is told nothing and guesses. Simple and Literal keep your words and ignore it.

### Create your own mode

1. Writing style → “My modes”: a name, an instruction (“Write like a short, friendly text message”).
2. Choose the fidelity to your dictation: Literal and Light keep your words with the instruction added; Rephrased and Free rewrite in the style, like the professional modes.
3. Add two or three **examples**: a dictation the way you would say it, and the text you expect. They are what really gives the style.
4. Choose it in the list, then dictate a text to check that questions stay questions and that false starts are corrected.

> With a small model on an ordinary computer, an instruction alone changes the text little: measured on a Mac, an “SMS” mode without examples wrote like Simple, and with three examples it wrote “resto” and “anniv”. The examples count more than the instruction.

### Exporting a mode

To back up a custom mode or give it to someone: Writing style → “My modes” → “Export” on the mode’s line. Scriibe shows what is about to leave (the mode, its instruction, its fidelity level, its examples), lets you leave the examples out by unticking “Include the examples”, then opens the system’s “Save as” dialog so you choose the folder and the name. {{if linux}}On Linux, it is the desktop’s own dialog. If your desktop does not offer one, the file is placed in the Documents folder (or else your home folder), its location is shown and a file that already exists is never overwritten.{{/if}}

The file has the extension **.scriibe.json**. It is readable text that you can open in an editor. **It is not encrypted** and the instruction or the examples may contain personal text (names, addresses, sentences you really dictated): read it before sending it. It never contains your access keys, your history or your other settings. The file name only repeats the mode’s name and the day, without the time.

### Importing a mode

To bring back an exported mode (yours, or someone else’s): Writing style → “My modes” → “Import a mode…”, then choose the **.scriibe.json** file in the dialog that opens. On Linux, where that dialog does not exist yet, Scriibe asks you to type the file’s path.

Scriibe checks the file before anything else: size (1 MB at most), format, version, number of modes (50 at most), length of the texts, valid fidelity level. A refused file is explained by a clear message and **changes nothing**. Otherwise, a preview lists the modes in the file, with their level and number of examples; you can untick some. **Nothing is changed until you click “Import”.**

An import **adds**: it never overwrites one of your modes unless you ask. If a mode already has the same name, the preview lets you choose, mode by mode: “add it under the name…” (the default, with a number: “SMS 2”, then “SMS 3”…) or “replace the existing mode” (its current instruction, level and examples are then replaced; the mode keeps its place, and stays selected if it was). Imported modes change no other setting, and never become the current mode by themselves.

> The instruction of an imported mode is only text given to the model: it runs nothing. But if the file comes from someone else, read the instruction and the examples before using it.

### Choosing the modes in the icon menu

In Writing style, each mode has a “Show in the icon menu” box. At the start, all of them are ticked. Untick a mode to remove it from the icon menu, even if it is the current one: it then stays the mode in use, with no tick in the menu, until you choose another. The mode is neither deleted nor hidden elsewhere: you find it on this page and can choose it here. At least one mode always stays shown (the last box cannot be unticked). This choice is kept when you quit Scriibe.

### Long dictations

The longer you speak, the longer the wait after you release the key: the transcription, then the cleanup by the model. On a computer without a graphics card, with a small model, a half-minute dictation can take more than ten seconds to be cleaned up.

Three levers. **Literal mode** pastes what Whisper heard, without calling the model (the dictionary, the dictated signs and the typography still apply). The **“Skip cleanup beyond”** setting (Writing style, under “Skip cleanup when Whisper already returns clean text”) does the same, but only for takes longer than 20, 30, 45 or 60 seconds, and never for a translation; “Never” is the starting choice. Finally the engines (Engines and models): llama.cpp with Vulkan speeds up the cleanup, whisper.cpp with CUDA (beta) the transcription, when the graphics card allows it.

> When a cleanup takes 8 seconds or more, the indicator tells you once per launch and shows where to adjust it.

[→ The modes](tab:style#modes-groupe-0)

## Dictionary {#dictionary}

The dictionary teaches Scriibe your own words, and the signs are dictated out loud.

### Dictated signs

::: example
You say :: *“le colis ouvrez la parenthèse le gros fermez la parenthèse est arrivé point à la ligne merci encore”*
Scriibe pastes :: **Le colis (le gros) est arrivé.\nMerci encore.**
The variants are recognised: “ouvre” or “ouvrez”, “ferme” or “fermez”, “retour à la ligne”, “nouveau paragraphe”… (when dictating in French).
:::

“À la ligne” said on its own also breaks the line (“merci beaucoup, à la ligne, cordialement”), provided it is set apart by punctuation: at the start of the dictation, or between commas or full stops, which is what Whisper writes when you pause. Inside a sentence, it stays text: “aller à la ligne 5”, “arrivé à la ligne d’arrivée”. In front of the start of a list (“ma liste à la ligne tiret du lait”), “à la ligne” counts even without punctuation. Elsewhere, “retour à la ligne” is safer: it works even without a pause. *Why:* “à la ligne” is also an ordinary expression; without these rules, Scriibe would cut your sentences in the wrong place.

> The signs depend on what Whisper hears. A smaller model or a weak microphone sometimes hears “ouvrait” instead of “ouvrez”: the conversion then does not trigger. Say the signs distinctly, or add an automatic correction for the variant heard.

::: example
You say :: *“El precio abre paréntesis sin IVA cierra paréntesis es bajo punto y aparte gracias”*
Scriibe pastes :: **El precio (sin IVA) es bajo.\nGracias**
In Spanish (dictation language “Spanish” or “Several languages”), the signs are said in Spanish: “abre” and “cierra” paréntesis, comillas, corchete, llave, interrogación, exclamación; “punto y aparte”, “punto y seguido”, “punto y coma”, “dos puntos”, “puntos suspensivos”; “nueva línea”, “nuevo párrafo”; “arroba”, “punto com”, “barra diagonal”, “guion bajo”.
:::

The Spanish signs only work in “Spanish” or “Several languages” dictation; the list is in Dictionary, “Dictated signs” card. “guion” at the start of a line makes a bullet; between two words it is a hyphen (“franco guion alemán” → franco-alemán); “el guion de la película” stays text. *Why:* “punto”, “coma” or “barra” alone are never signs, because Whisper writes the punctuation itself.

### Lists

::: example
You say :: *“les courses retour à la ligne tiret du lait retour à la ligne tiret du pain”*
Scriibe pastes :: **Les courses\n- du lait\n- du pain**
“tiret” or “puce” at the start of a line gives a dash. For a numbered list: “point 1”, “point 2”… (in words, “point un,” with a pause) or “numéro suivant” to go on to the next number.
:::

These words only count at the start of a line, that is at the start of the dictation or after a line break (“retour à la ligne”, “point à la ligne”, “nouveau paragraphe”): “il a mis un tiret entre les deux mots” stays an ordinary sentence. But a line that starts with “Point 3 du contrat” becomes “3. du contrat”: that is the price of dictating by voice. “Tirer”, “tirez”, “tiré” or “tirée”, which Whisper sometimes hears instead of “tiret”, also count, but only after a line break. Not in English dictation nor after a translation.

### Words to write exactly

Names, brands, jargon (“Claude Code”, a client’s name): added here, they are given as **hints** to the transcription and to the model, and so are better recognised. For a certain spelling, also add an automatic correction: a hint helps, it guarantees nothing. Whisper sometimes copies the list itself into a short or breath-only take: a text made **only** of words from your list (at least two different ones, in any order, separated by commas) is taken for that echo and is not pasted; a single word from your list is always kept.

### Automatic corrections

A word that is heard is replaced by the one you choose: useful for a word that is always misheard (“cloud code” → “Claude Code”), or for a sign of your own (“trois points d’exclamation” → !!!). The correction always applies, at every dictation.

### Add a list at once

“Words to write exactly” card → “Add a list of names or terms…”: paste your list, one name or term per line (or separated by semicolons; on a single line, commas are enough). Bullets and leading numbers are removed. Scriibe counts what will be added and **ignores** duplicates (those within your list and those already in your dictionary, capitals and spaces ignored), entries longer than 100 characters and anything beyond 1,000 words. Nothing is added until you click “Add the list”. *Why:* the words are given to the cleanup model at every dictation, so a very long list would weigh it down.

### Also fix the original word

Select a word in any app and say “add to dictionary”: the “Corrections” card opens with that word in “Heard”. The “Also fix the word in the original text” box (ticked to start with) replaces the word where you had selected it as soon as you confirm “Written”. Scriibe goes back to that app, reads the selection again and only pastes if it is **still the same text**: if you clicked elsewhere, typed, changed the selection or closed the app, nothing is pasted and the reason is shown (the indicator says it too). The replacement is a paste: a single {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} undoes it. The word stays in the dictionary in every case, and the request expires after 10 minutes.
### Export and import the dictionary

To save your vocabulary, reuse it on another computer or give it to someone: Dictionary page → “Export and import the dictionary” card → “Export…”. Scriibe shows what will leave (your words and your corrections, which you can read over and untick by category), then opens the system’s “Save as” dialog. {{if linux}}On Linux, it is the desktop’s own dialog. If your desktop does not offer one, the file is placed in the Documents folder (or your home folder if there is none), never overwriting a file that already exists.{{/if}} The **.scriibe.json** file is not encrypted: read it over before sharing it.

To bring a file in: “Import…”, then pick it in the dialog that opens (on Linux, type its path). Scriibe refuses anything that is not a Scriibe dictionary or that is too big, then shows a preview: what is new (ticked), what is already in your dictionary, and the corrections whose “heard” already exists with a different “written”. **An import adds and never replaces**: your words and corrections already in place stay as they are, and nothing changes until you click “Import”. Read over the corrections of a file that comes from someone else: a correction replaces one word with another in all your dictations.

### Fix or tidy the dictionary

Every word and every correction can be edited in place (click in the row, change the text; a field you empty removes the entry); the × removes the row. The “Filter” fields search the list and the sort buttons put it in A to Z order. To work on many entries at once (filters, sorting, grouping), use the “Edit in a spreadsheet” card: “Export as CSV…” gives a file to open in Excel, Numbers or LibreOffice (columns Catégorie, Entendu, Écrit); once edited and saved as CSV, “Load the edited CSV…” shows what changes (removed, changed, added) and **replaces** your dictionary only after you agree.

### E-mail addresses: tune your dictionary

Whisper mishears addresses: it often drops “arobase” and “gmail”, or writes your name differently (“john dot smith dot com”). The signs cannot guess that. Dictate with each word clearly separated (“jean at sign gmail dot com”), and for **your own address**, add a correction: “Heard” what Whisper writes (read it in the history), “Written” your full address. Likewise add several “Heard” entries for “@” (“at sign”, “at”, “arobase”…) and, if Whisper spells your name differently, a correction for your name: the dictionary is tuned over time, with your own listening mistakes.

[→ Open the dictionary](tab:dictionary)

## Voice commands {#commands}

When text is selected, a phrase said on its own (nothing else in the dictation) acts on it instead of being pasted. With no selection, or with other words around it, the phrase stays ordinary text. Each recognised command leaves an entry in the History, marked “Voice command”: the command recognised, succeeded or failed. Never the selected text nor the result of the command. **The phrase heard is kept only if you tick “Keep the text of voice commands”** (“History privacy” card, unticked by default); when ticked, it is kept for a search or a new email with a subject too, so with what you searched for or the subject. When ticked, refused or unrecognised commands (“Unknown command”, “Command not recognised”…) also leave an entry with what Whisper heard, to understand why a command did not work; when unticked, they leave nothing. The entry follows the retention period and counts in no statistics.

**The command key.** Hold **{{if command}}{{command}}{{/if}}{{if !command}}a command key (none is set: choose one in Dictate){{/if}}** in addition to the dictation key: what you say is then a command, **never pasted text**. It works even if the commands switch is off, and the commands below also work under this key. If what you say is not a command, Scriibe says so on the indicator and **pastes nothing**: “Unknown command”, “Command not recognised” (the phrase looks like a command: try saying it again), “Command too long” (more than 25 words) or “No selection”. A dictation made by mistake under this key is therefore never pasted, and nothing of it is kept, unless you have ticked “Keep the text of voice commands” (“History privacy” card). If you also hold the translation key, only a search (“new search Google bread recipe”) benefits: the searched words are translated into the chosen translation language (English by default), never the site name; if the translation fails or is refused, nothing opens and the indicator says so. Any other command runs without translation, but the indicator keeps “A→” as long as you hold the translation key. To change the key: Voice commands, “Key held in addition to dictate a command”.{{if gnome}} On GNOME (Wayland), it is a third GNOME shortcut, in the same place as the other two.{{/if}} *Why:* a separate key stops a phrase dictated normally from triggering an action by mistake.

- **Add to dictionary**: “add to dictionary” opens the Dictionary page with the selected text (a word or an expression, on one line, 80 characters at most) in “Heard”; the “Also fix the word in the original text” box replaces it in the app where you had selected it too (see “Also fix the original word” in Dictionary).
- **Characters around**: “in parentheses”, “in quotes” (« » in French, " " in English), “in brackets” or “in braces” wrap the selection; a single ⌘Z undoes it (on Mac, in Chrome and its derivatives, where the text is typed, it takes several). Without a readable selection (the app does not expose it, or it vanished after a ⌘Z), the command applies to the **last pasted dictation** if it is less than 2 minutes old and you are in the same app: Scriibe undoes it with one ⌘Z, then pastes the wrapped text. So do not undo yourself beforehand, and select by hand if you typed in between.
- **Bold, italic, underline**: “make it bold”, “make it italic”, “make it underlined” press the app’s own shortcut (⌘B, ⌘I, ⌘U on Mac, adjustable). Scriibe does not write Markdown: it uses the app.
- **My commands**: in the “Voice commands” page, “My commands” card, give a title, a phrase and an app shortcut (for example ⌘⇧X): saying the phrase presses that shortcut, with or without selected text as you choose. “Export my commands…” saves them to a **.scriibe.json** file (not encrypted); “Import commands…” shows a preview first and **adds without ever replacing**: a title already taken gets a number, a phrase already used by another command is left out, and a command with an unreadable shortcut is not imported. Read over a file that comes from someone else: a command presses a shortcut in the app.
- **Web searches**: **under the command key only**, “new search Google”, “… YouTube”, “… Wikipedia” or “… DuckDuckGo” followed by what you are looking for opens the search in your browser (Wikipedia opens in French, English or Spanish depending on the language of the phrase you said; in Spanish: “nueva búsqueda en Google”…). Said without the key, the phrase stays ordinary pasted text. **Translated search**: hold the dictation key, the translation key (“Key held in addition to translate”) and the command key (“Key held in addition to dictate a command”) together, then say for example “nouvelle recherche Google recette de pain”: Google opens with “bread recipe” if the translation language is English. Only the searched words are translated, never the site name. They are sent to the cleanup engine you chose, even if it is online. Wikipedia opens in the translation language (English or Spanish; English also for German, Italian and Portuguese). With no cleanup engine, or if the translation fails, nothing opens and the indicator says so; to choose an engine: Engines and models. In the “Voice commands” page, “Built-in commands” card, you can change the phrases and add your own sites: an address starting with **https://** with **{q}** where the searched text goes; the site name must be fixed (no **{q}** before the first /). Scriibe sends nothing itself: the address opens in your default browser, and what you said only goes in encoded. Neither the searched text nor the site name is kept in the history or in the log. If the phrase is not understood, the indicator says “Unknown search site” or “Nothing to search for”. Your sites travel with the user (“Voice search sites” box) but are **unticked on import**: read over the host of each one, because an imported site opens when you say its phrase. {{if gnome}}For a translated search on GNOME Wayland: hold the command shortcut, then, without releasing anything, add the key specific to the translation shortcut (for example Ctrl + ↓ then →).{{/if}}
- **Snippets**: **under the command key only**, a phrase you chose (for example “insert my email address”) pastes a text you wrote (several lines allowed, 5,000 characters at most). In the “Voice commands” page, “My snippets” card: a name, one or more phrases, the text. The phrase must be **all** you say (a single word is enough). The snippet is pasted **as it is**: no model, no dictionary, no typography; it **never** enters the history or the statistics, and the log only keeps its number and length. Your previous clipboard is **always put back** (even if “Restore the previous clipboard after pasting” is unticked) and the snippet is marked “do not keep” for the Windows clipboard history (Win+V) and for clipboard managers on the Mac. If pasting fails (for example the Accessibility permission is missing), the snippet stays in the clipboard and the indicator tells you so. Said without the key, the phrase stays ordinary pasted text. Your snippets travel with the user (“Voice snippets” box), but they are **unticked on export as well as on import**: a snippet can contain an address or an IBAN, and the file would hold it in clear; on import, the page shows the text of each one before you tick it.
- **Applications**: **under the command key only**, a phrase you chose (for example “open the browser”) opens an application installed on this computer. In the “Voice commands” page, “My applications” card: you pick the application from the list of installed ones, and that is all: Scriibe **computes** the phrases by combining **common opening words** (“open”, “launch”, “load”…, editable) with the application’s **names to say** (its name by default; you can add more: “the word processor”). “open” + “Safari” gives “open Safari”, and changing the list of opening words applies to every application. At the top of the card, “Common opening words”: “Add” a word, “×” to remove one, “Restore the suggested words” to go back to the starting list. In “New application”, pick the application then “Add the application”: its name is suggested for you, with example phrases. On each application’s card, “Names to say” lists its names (at least one), “Phrases obtained” shows what you can say, and “Phrases” keeps your own. An application already in the list, or a name already used by another, is refused: the message says by what. You can also write your own phrases (a single word is enough; it must be **all** you say). A phrase already taken (another application, a command, a dictated sign) is dropped and the card says by what. **Only the applications in this list** can be opened, and nothing else: no command, no script, no option. Each time, Scriibe re-reads the list of installed applications and opens only that one; an application uninstalled since you picked it gives “Application not found”. The indicator says “Opening the application”; the log only keeps its number (never the name). This list **stays on this computer**: it is neither exported with the user nor restored from a backup made on another system. On Windows, these are the Start menu shortcuts (Store apps without a shortcut are not listed). Said without the key, the phrase stays pasted text.
- **New email**: **under the command key only**, “new email” (or “new mail”) opens a blank message in your default mail app; “new email monday meeting” fills in the **subject** (a leading “subject” word is dropped). Nothing is sent, and there is **no recipient**: Scriibe does not read your contacts, so “new email to Marie” puts “to Marie” in the subject. The subject is at most 200 characters, on a single line; it never goes into the history or the log. Said without the key, the phrase stays pasted text.
- **Rephrase**: **under the command key only**, select some text, then say “rephrase”: the ideas are put back in order, in complete and clear sentences, without hesitations or repetitions, and **without changing the informal or formal “you”, the person (I, we) or the tone**. The phrase must be the **whole** dictation: “rephrase it shorter” stays a free instruction (see the next item). Same channel, limits and consent as the free instruction (engine on this computer or consent given, 3,000 characters at most, one {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} restores the original). A check after the model compares “I”, “we”, “you” (and their forms: “my”, “your”…) before and after: if one appears or disappears, nothing is replaced and the indicator says “Rephrase not done: the informal or formal “you”, or the person, was changing”. The check is deliberately strict: it may refuse a good rephrase, never let through one that slips a different “you” into a message. *Limits:* tone is not checked by the program (only asked of the model), and the check does not see the informal/formal “you” of English (it has only one). You can change the phrase in “Voice commands”. Neither the selection nor the produced text enters the history or the log.
- **Rewrite the selection**: **under the command key only**, select some text, then say in a few words (25 at most) what you want done with it: “look for mistakes”, “make it friendlier”, “shorten it”, “translate into French”. A phrase that is neither a command nor close to one becomes the **instruction**: the rewritten text replaces the selection, and a single {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} brings the original back (it is pasted, never typed). The selection **only goes to a cleanup engine on this computer**: llama.cpp, or LM Studio and Ollama at the address 127.0.0.1, localhost or [::1]. For an online engine (OpenRouter) or one on another machine (an LM Studio elsewhere in the house), tick “Allow sending the selection to this engine” in Voice commands, “Rewriting the selection” card: this consent covers this engine, this model and this address, and **falls as soon as any of the three changes**. Without consent, nothing is sent or replaced, and the indicator points you to the setting. If you switch to another application before Scriibe has read the selection, nothing is read or sent. If you switch while the model is working, the text is not pasted into the new one: it is only copied (without entering the clipboard history), and the indicator says so. Stay in the same window until it is pasted: Scriibe checks the application, not the tab or the document. If the model answers instead of rewriting (“Here is…”, “No mistakes found”, or a web address, an email address or a number that was not in your selection), nothing is replaced: “Rewrite not possible”. “Nothing to change”: the model gave the text back as it was. The selection is at most 3,000 characters. Neither the selection, nor the instruction, nor the rewritten text goes into the history or the log (only the lengths, the engine and the duration), and your previous clipboard is put back, as for a snippet. Without a selection, the instruction gives “Unknown command”. *Limit:* in a code editor, copying with nothing selected takes the whole line; Scriibe then believes it is selected and replaces it.- **Turn a command off**: in the “Voice commands” page, each command has its own “On” switch. Unticked, it is no longer recognised: **without the command key**, its phrase goes back to being pasted as text; **under the key**, the badge says “Command turned off” and nothing is done. Its phrases, shortcuts and the command itself stay there (you can still edit or delete it): tick it again to get it back. The switch for all commands stays above and keeps its role; each command’s switch is kept when it is off. They follow the user (changing user changes the set of commands) and travel with the user at export for the built-in commands; an older user without this setting has every command on.

> The phrases are changed in the “Voice commands” page: at least two words, and a phrase cannot serve two commands. A switch turns all the commands off. On Mac, Windows and Linux they act on the selected text; if an application does not let Scriibe read its selection, the indicator says “Selection unreadable” and nothing is changed.

[→ Open the voice commands](tab:commands)

## Engines and models {#engines}

### What happens between your voice and the text

When you release the key, your sentence goes through several steps, each done by someone (or something) different:

1. **The microphone** records what you say while you hold the key. Nothing else: it is a plain sound file.
2. **The transcription** (Whisper, or Deepgram online) listens to this sound and writes the words. It is like a subtitler: it hears, it does not interpret. It writes what it thinks it hears, with approximate punctuation, and it can get a proper name or a rare word wrong.
3. **The text corrections** apply fixed rules, with no model and no waiting: dictated signs (“point à la ligne”, “ouvrez la parenthèse”), lists, and your dictionary (“cloud code” → “Claude Code”).
4. **The cleanup** is done by a **language model** (llama.cpp on this computer, or OpenRouter online). It understands the meaning: it removes the “uh”s and false starts, fixes the punctuation, rephrases if the mode asks for it, and translates if you hold the translation key. It follows the instruction of the chosen mode, and a safeguard checks that it has not answered in your place or invented text.
5. **The French typography** puts the spaces before “?” or “:”, the « » and the apostrophes right, then Scriibe **pastes** the result where your cursor is.

> So two different models work one after the other: the one that listens (Whisper) and the one that writes (the cleanup model). They do not do the same job, and you can choose one locally and the other online.

> Two words not to mix up: the “cleanup” (“mise au propre”) is the automatic tidying that follows every dictation (the step above, with the chosen mode); the “rephrasing” (“reformulation”) is the voice command on a selection, under the command key (“reformule en plus court”). They are two different functions.

### A program, a model: what is the choice for?

Each step has two parts. The **program** (*whisper-server*, *llama-server*) is the engine: small, it knows how to run a model. The **model** is a big file that holds everything the artificial intelligence has learned: it is what makes the quality. The same program can run very different models, hence the choice.

Choosing a model means choosing a compromise between four things:

- **Quality.** A big model hears better (Whisper “small” more than “base”) or writes better (a 3-billion-parameter model more than a 0.5-billion one). A small model makes more mistakes: a misheard word, a badly rephrased sentence, a false start (“no, sorry”) left uncorrected.
- **Speed.** A big model does more calculations, so it takes longer. On a 4-core laptop without a real graphics card, quantized Whisper “small” takes about 9 s to transcribe a 10 to 25 s dictation (measured), against about 3 s for “base”; a dictation of 10 s or less is faster (about 3 s measured with non-quantized “small”, not yet measured with the quantized version). A 3-billion-parameter writing model adds about ten seconds per sentence. An online service answers in about two seconds, because it runs on powerful machines.
- **Space and memory.** A model takes from a few hundred MB to several GB on disk, and as much in memory while it works. A 2 GB graphics card cannot hold a 2 GB model: Scriibe then switches to the processor by itself.
- **Privacy and cost.** Locally, your voice and text stay on the computer, and it is free. Online (Deepgram, OpenRouter), it is fast, but your voice or your text goes to the service, and you need a key (often paid).

If you have no precise idea, let the assistant choose: it measures your computer and suggests the combination that suits it, with the times that were really measured. You can **run it again whenever you want** (button above, or Engines and models) if you change computer, graphics card or mind. The assistant does not finish until a transcription engine and model are installed (unless an online engine has its key): it tells you what is missing. If your system is in Spanish, the dictation language is set to “Spanish”; if it is neither French, English nor Spanish, it is set to “multi”; on a powerful machine (graphics card, 12 GB of memory) it offers the Whisper “turbo” model.

### Choosing the transcription: on this computer or online

The “Transcription and cleanup” card (Engines and models) has a “Transcription:” field. It lists the transcription engines Scriibe knows. Each one tells you where your voice goes:

- **“Whisper (on this computer)”** (“Local”): your voice stays on the computer, with no Internet and no key. The program and a model must be installed, and it is slower on a computer that is not powerful.
- **“Deepgram (cloud)”** (“Cloud”): the sound of each dictation goes to Deepgram, an online service. It is fast, but you need a key (Profile) and Internet, and it is often paid. The screen reminds you: “Your voice goes to Deepgram, an online service.”

An engine that cannot serve is greyed out with “— unavailable”, and the reason is shown below it (a missing key, for example). The one you already chose stays selectable so that you can see it. In “Strict offline”, the online engine is greyed out: the dictation would be refused. Changing engine deletes nothing and does not touch the cleanup, which is set separately: you can transcribe locally and clean up online, or the other way round. The choice applies from the next dictation.

### What is the “Graphics card” field for?

It only matters for **cleanup with llama.cpp** (it does not appear for the other engines, and changes nothing for Whisper’s transcription). It tells *llama-server* which hardware should run the model. **Automatic** lets llama.cpp decide, and Scriibe falls back to the processor by itself if the model does not fit in the card’s memory. **CPU only** forces the processor. “List the cards” shows the ones *llama-server* can use. It helps on a laptop with two cards (one integrated, one dedicated) when the automatic choice goes wrong, or when the model is too big for the card.{{if mac}} On a Mac, llama.cpp uses the Mac’s graphics card (Metal) by itself: Automatic is almost always enough.{{/if}}{{if linux}} On Linux, the program Scriibe offers is the processor version: the field only has an effect with a *llama-server* built for a card.{{/if}}

### Which version of the programs?

The programs Scriibe installs itself are **managed**: each version of Scriibe pins the version of *whisper-server* and *llama-server* it was tried with, verified by the author’s signature. The “Installation status” card (Engines and models) shows that version (“b8123 (vulkan), managed by Scriibe”). A program installed another way (Homebrew, package manager) is a **system engine**: Scriibe only uses it when it has no managed engine, unless you tick “Use the system engines first” in the “Programs” card (advanced setting, for those who build llama.cpp themselves; takes effect the next time Scriibe starts).

**Going back to the previous version of a program.** Scriibe keeps the version that was serving before the last installation of a program (from an update, a button or the first start). If the new one gives you trouble, the “Installation status” card offers “Go back to the previous version” next to the program concerned. Before changing anything, Scriibe *tries* the previous version with your models, as it did for the new one: if it can no longer read them (a recent model may need a recent program), it is not put back, the page says why and nothing changes. If it passes the trial, it serves from the next dictation, never in the middle of one, and the version you left becomes the “previous” one: you can go back to it the same way. This only concerns a program managed by Scriibe; going back with Scriibe itself (“Scriibe version” card in Data and system) is another button.

**Engine versions (Installation).** The “Engine versions” card lists the versions of whisper.cpp and llama.cpp that this version of Scriibe has tried. “Install” puts one beside the one in service, never over it (its size and source are shown first). “Test” compares the installed version with the one in service on your computer: for llama.cpp, the sample phrases of the modes trial; for whisper.cpp, three phrases you read into the microphone (the recording stays in memory and is never written or sent). You see the time, the text and the memory used by each version, with no verdict: it is for you to judge. “Put in service” tries the version with your models before it serves; “Go back to the default version” restores Scriibe’s own. A system engine (Homebrew, PATH) does not appear here: Scriibe does not verify it. At the bottom of the card, “Look for new versions” asks GitHub when you click (never by itself, and not at all in strict offline mode) what has come out for llama.cpp, whisper.cpp and Unsloth; nothing is downloaded. “Install” on a row takes the version straight from its author, without waiting for a Scriibe release: it is not in the signed manifest, only the SHA-256 checksum published by GitHub is verified, and it stays marked “not checked by Scriibe”. Its row leaves the list once it is no longer on the computer. It is installed alongside the one in service; test it before putting it into service. whisper.cpp publishes nothing for the Mac. After a Scriibe update, the default version comes back. Among the llama.cpp versions is an Unsloth build (“b13171 (Unsloth)”): Scriibe has checked its SHA-256 sum and its source (GitHub, `unslothai/llama.cpp`), but it contains code that the llama.cpp team has not reviewed; it is never the default one, it is up to you to choose it. Unsloth’s whisper.cpp is not offered: it is published without its libraries and depends on one specific build of their llama.cpp, so Scriibe could not verify a complete file.

**Uninstalling a version.** On a row that is “installed” or “previous, kept”, the “Uninstall” button deletes that version. First Scriibe tells you the version and the space freed, and that the deletion is **permanent**: no bin, no archive, you would have to download it again to get it back. Two versions are **protected**: the one “in service” (it has no button) and the one that a Scriibe update set aside for its own “Go back” (the button is greyed out, with the reason). The button also refuses during a dictation, a test or an installation; try again when it is over. If a file is held open, the version is not deleted and the page says so. If you uninstall the “previous” version, “Go back” and the automatic return after a failure will no longer be possible: if the engine in service fails, Scriibe will no longer return to the old version by itself.

**Not dictating during a test.** While a test or a version trial is running, a banner appears at the top of every page: “Do not dictate during the test, it interrupts it.” (or, for the trial before putting a version in service: “Do not dictate during the version trial, it disturbs it.”). A dictation stops the test after the current phrase (the result is then partial); during the trial, it loads a second engine and can make it fail. Dictation is not blocked: it is up to you to wait. The banner disappears by itself at the end, and comes back if you reload the page while it runs. For whisper.cpp, it does not appear while you read the three phrases with “Record my voice”: only once “Run the test” is clicked.

**A refused program.** If Scriibe says a program “has been modified since it was installed”, it does not run it, for safety. The “Reinstall” button, on the error bubble and on the “Installation status” card, downloads the verified version again and puts it back in service; nothing is downloaded without that click. In “Strict offline” mode, untick the box while you reinstall.

### Locked cards

A card whose previous step is missing keeps its title but shows only one sentence, “You first need…”, and **one** button that leads to that step: for example “You first need to install the programs” for the engine versions, “No model yet” for the installed models, “You first need a clean-up engine in use” for the clean-up test bench, “You first need to be able to dictate” for the dictation bench, or “Rewriting needs a clean-up model” for rewriting. The lock is never remembered: it lifts by itself as soon as the step is done.

### The “Programs” card

**What it is for.** It installs the two programs that run the models on this computer: *whisper-server* for transcription, *llama-server* for cleanup. A model alone does nothing: it needs its program.

**When to use it.** When the “Installation status” card, just above, shows a ✘ next to *whisper-server* or *llama-server* (usually the setup assistant installs them for you). If you only dictate online (Deepgram and OpenRouter), you do not need them.

1. Click “See the size and source” under the missing program.
2. Read the file name, its size and the address it comes from, then click “Download”.
3. Confirm in the window that opens: nothing is downloaded before you agree.
4. Wait for the bar to reach the end: “✔ installed” appears, and the ✘ in “Installation status” turns into ✔.

{{if mac}}On a Mac, these programs are Scriibe’s own, verified by the author’s signature, and each Scriibe update renews them; Homebrew is another way to install them. {{/if}}{{if windows}}With a graphics card, two faster versions are offered: “llama-server (Vulkan graphics card)” for cleanup and “whisper-server (NVIDIA card, CUDA — beta)” for transcription. Each one replaces the processor version; to go back, download the processor version again. {{/if}}Leave “Use the system engines first” unticked unless you install these programs yourself.

The card only shows the programs of your system ({{if mac}}Mac{{/if}}{{if windows}}Windows{{/if}}{{if linux}}Linux{{/if}}): the ones Scriibe runs, nothing else. Already have LM Studio? No other program needed: choose its folder in the “Models folder” card so that llama-server reads its models, or choose the LM Studio engine for cleanup (Engines, at the top of the page).

### The “Models folder” card

**What it is for.** Scriibe keeps its models in its own folder, and its downloads always go there. This card points it to **one more** folder, LM Studio’s for example: its models are read in place, without copying, and appear in “Installed models” and in the model choice. Scriibe never writes, moves or deletes anything there, and never closes a program that uses it.

**When to use it.** When you already have models somewhere else (LM Studio, an external disk): you avoid keeping two copies of several GB.

1. Click “LM Studio folder” (the button only appears if LM Studio is found), or “Choose a folder…” and pick the folder that holds the models.
2. Read the line under the path: how many models are found and how many suit Scriibe, or why the folder cannot be read.
3. Choose the model in the Engines part at the top of the page: tried models, then suited ones, come first.
4. To go back to Scriibe’s folder only, click “None (Scriibe’s folder only)”.

The choice is kept after a restart. If the folder disappears (disk unplugged, folder renamed), Scriibe carries on with its own models and keeps the setting: everything comes back when the folder does. A cleanup model over 6 GB is “not suited”: too slow for a dictation. Only GGUF and Whisper (ggml) models are read; other formats (MLX, ONNX) are skipped. {{if mac}}If macOS refuses access (Documents, Desktop, iCloud Drive, external disk), allow Scriibe in System Settings → Privacy & Security → Files and Folders.{{/if}}

### The “Installed models” card

**What it is for.** It lists the models stored in Scriibe’s folder: their name, their role (transcription or cleanup), their size, and “in use” for the ones serving right now. An “interrupted download” is an incomplete file: you can delete it.

**When to use it.** To see what you already have before downloading another one, or to free up space: a model weighs from a few hundred MB to several GB.

1. Find the model you no longer need (the size is next to the name).
2. Click “Delete”, read the name and the location, then confirm.
3. If it was the model “in use”, choose another one in the Engines part at the top of the page, or install one.

Models in the chosen folder (“Models folder” card) are listed too, marked “in the chosen folder (read-only)”: no “Delete” button, Scriibe never deletes them.

### The “Recommended models” card

**What it is for.** Models tried with Scriibe, to get started without searching: three Whisper models for transcription (“large-v3-turbo” recommended) and a single cleanup model, Gemma 4 E4B, the only one that went through the bench with a good result. The bigger a model, the better it hears or writes, and the slower it is; above 6 GB, a cleanup model is too slow for a dictation.

**When to use it.** At first start if the assistant did not do it, or when you want a more accurate or a faster model than yours. Without a clear idea, the Home assistant chooses for you.

1. Read the line under each model: what it is worth and its approximate size.
2. Click “See the size and source”, read, then “Download” and confirm.
3. Once “✔ installed”, check in the Engines part at the top of the page that it is the one chosen.
4. To judge the change, do a dictation bench run (Measurements and trials) before and after.

Already have this model in LM Studio? Do not download it a second time: choose LM Studio’s folder in the “Models folder” card.

### The “Add a model from Hugging Face” card

**What it is for.** Hugging Face is the big site where models are published. The card searches it for a model that is not in the recommended list, for example a recently released one.

**When to use it.** When you know which model you want to try. For a first setup, prefer the recommended models: they have been tried with Scriibe.

1. Choose the model type: “Cleanup (GGUF)” or “Transcription (Whisper)”.
2. Type words to search for (“qwen3 instruct”, “gemma”), the name of a repository (“owner/name”) or its address, then click “Search”. Results can be sorted by “most downloaded”, “trending” or “most recent”.
3. Click a repository: its files are shown with their real size.
4. For cleanup, take a file whose name contains “Q4_K_M”: a good compromise between size and quality. The bigger the file, the slower it is.
5. Click “Download”, read the name, the size and the source, then confirm.
6. Once “✔ installed”, choose the model in the Engines part at the top of the page.

> A model found this way has not been tried with Scriibe: it may be slow, too big for your memory, or follow the instructions poorly. Compare it first with the cleanup test bench (Measurements and trials). The search goes on the Internet, only when you click.

[→ Choose the engines](tab:engines#moteurs) [→ Install a model](tab:engines#install-modeles-recommandes) [→ Compare with the dictation bench](tab:measures#bench-banc-de-dictee-les-17-phrases-de-scribe)

## On this computer or online {#privacy}

{{if settings}}With your current settings, {{if whisper}}your voice stays on this computer{{/if}}{{if deepgram}}the recording of each dictation goes to Deepgram{{/if}}, and {{if cleanup-none}}no model cleans the text up (translation is then unavailable){{/if}}{{if cleanup-local}}the text is cleaned up on this computer{{/if}}{{if cleanup-online}}the text goes to OpenRouter to be cleaned up{{/if}}.{{if all-local}} Your voice and text stay on this computer.{{/if}}{{/if}}

- **Whisper** (transcription) and **llama.cpp** (cleanup) run on this computer: your voice and text stay on the computer.
- **Deepgram** receives the recording of each dictation, once the key is released (nothing outside your dictations); **OpenRouter** receives the transcribed text to clean it up.
- **Memory**: Whisper stops after 10 minutes without dictation and comes back when you press the key, while you speak; llama.cpp’s cleanup model is freed after 30 minutes by default (adjustable, for both: from 1 minute to 1 hour, or “Never”). *Why:* they take several GB of memory. After a release, the first dictation is slower: on a computer without a graphics card, count 15 to 45 s for the local model; preloading at launch avoids it for the first one.
- The words in “Words to write exactly” go along with the dictation: to Deepgram and OpenRouter if you use them.
- Translation always goes through the cleanup engine, even in Literal mode.
- Choose “None” as the cleanup to load no model at all: the text is transcribed as is (dictated signs, dictionary, typography). The modes and translation are then unavailable.
- The history, the dictionary, the settings and the bench runs stay on this computer, in the data folder (Data and system).
- History, “History privacy” card: uncheck “Keep the text of dictations” to keep only the statistics (date, app, words, duration, times); “Keep the text of voice commands” (unchecked by default) sets separately the phrase heard for commands; or “Keep the history” for a number of days: older dictations are deleted, only per-day totals remain, without text, for Home. A preview of the number of dictations affected is shown before any deletion. This does not change what Deepgram or OpenRouter receive during the dictation.
- The Deepgram and OpenRouter keys are never displayed or written to the log; {{if mac}}they are stored in the Mac’s keychain.{{/if}}{{if linux}}on Linux, they are stored in the desktop keyring (Secret Service, libsecret-tools package); without a keyring nothing is saved and you give them through environment variables, before launching Scriibe.{{/if}}{{if windows}}they are stored in the Windows Credential Manager.{{/if}}
- **Advanced engines**: they go through another app (LM Studio, Unsloth Desktop, Ollama) that you install and set up yourself; llama.cpp, built into Scriibe, is enough to start. In the “Cleanup” selector they are grouped under “Advanced · model apps”.
- **Unsloth Desktop** (cleanup engine on this computer): Scriibe only talks to it at this computer’s address (`localhost`, `127.0.0.1` or `::1`), even outside Strict offline, because its key never goes anywhere else. The key is created in Unsloth Desktop and pasted in Engines and models; it is kept in the system’s secure store, never in a file or in the log. You load the model of your choice in Unsloth Desktop, or pick one in “Models offered by Scriibe” (Engines and models, Unsloth Desktop block): Unsloth Desktop downloads it from Hugging Face (`unsloth` repository), then loads it, with the progress shown. The list is closed and ships with Scriibe: files of 6 GB at most, from a family already tried on the cleanup bench, in French, English and Spanish. Today: Gemma 4 E4B (QAT), the recommended one (best on the bench for quoted titles and agreements); Gemma 4 E2B (QAT), for a computer with 8 GB; Qwen3.5 2B, the lightest, which corrects less (quoted titles, agreements). If a model is already loaded, Scriibe warns you that Unsloth Desktop will unload it before going on; to cancel, use Unsloth Desktop. Scriibe never unloads or deletes anything by itself, and the button is greyed out in strict offline (Unsloth may go on the Internet). If Unsloth is closed, the dictation is pasted without cleanup, with a message.

### Strict offline

The “Strict offline” checkbox (Engines and models) guarantees that **nothing leaves this computer**, even on a click.

- **Refused**: Deepgram and OpenRouter (the dictation is refused with a message, never silently falling back to another engine), LM Studio or Ollama at an address that is not `localhost`, `127.0.0.1` or `::1`, the automatic version check and the automatic setup of the engines at launch.
- **Also refused, even on a click**: downloading a model or a program (Installation tab), searching on Hugging Face, looking for or installing a Scriibe update (Update tab). The buttons are greyed out, with a sentence saying what to untick. A download in progress stops when you tick the box (the partial file stays).
- **To install or update**: untick “Strict offline”, do the installation, then tick it again.
- **Not concerned**: the voice commands that open a search (Google, Amazon, YouTube, Wikipedia) or a new mail. Scriibe sends nothing: it opens your browser or your mail app, at your request.
- If Deepgram is your transcription engine, choose Whisper first: the checkbox does not change the engine by itself.

[→ The engines](tab:engines#moteurs) [→ History privacy](tab:history#conservation)

## Profile {#profile}

### Several users

If several people dictate on the same computer (or if you want to keep two uses apart), each has their own **user**: their dictionary, custom modes, commands, history and statistics, and their personal settings (first name, gender, languages, chosen mode, history retention). The keys, microphone, sounds, engines, appearance and API keys stay those of the computer, shared by everyone. Everything is stored in the data folder, under “utilisateurs”. A person on their own has a single user (“Principal”) and sees almost nothing of this chapter.

- **Managing users.** Profile, “Users” card: “Create a user” (empty, or copied from the active user: their personal settings and dictionary, never the history or the statistics), “Rename”, “Use” to switch to another, “Set aside”.
- **Switching between them.** From the “Users” card or, as soon as there are two users, from the “User” submenu of the icon {{if mac}}in the menu bar{{/if}}{{if linux,windows}}near the clock{{/if}}, which ticks the active user. There is no keyboard shortcut, so you never switch without noticing. Switching is refused during a dictation. The page reloads; Home greets you with the active user’s name (if your first name is empty) and shows their statistics. The start of the model’s instruction changes (words, mode, gender): the model is preloaded again and the first dictation after that may be a little slower.
- **Setting aside.** (The button replaces “Delete”: nothing is erased.) After confirmation, the user’s folder is moved to “utilisateurs-supprimes”, in the data folder: Scriibe never erases it. To take it back, put its folder back in “utilisateurs” by hand, then relaunch Scriibe. The active user cannot be set aside: switch to another one first.
- **Two windows, or the icon while the page is open.** If the user changes while the page is open, it notices within a few seconds and reloads. If you save just before, Scriibe refuses to write to the other user, reloads the page and tells you: nothing is mixed up, but what you had just done has to be redone.

The full backup (Data and system) contains the active user and the computer’s settings: to back up everyone, make one for each user, switching from one to the other.

[→ Manage users](tab:profile#utilisateurs)

### Exporting and importing a user

To take your setup to another computer, back it up or give it to someone: Profile, “Users” card, “Export…” on the user’s row (the active user or another: so you can export before setting a user aside). Scriibe shows what will leave, by category, with a box each and the list one click away, then opens the system’s “Save as” box{{if linux}} (on Linux, if the desktop does not offer one, the file is placed in the Documents folder, never overwriting an existing file){{/if}}. The **.scriibe.json** file is not encrypted: read it before sharing it.

- **What leaves.** Personal settings (languages, gender, chosen mode, Simple’s fidelity, modes hidden from the menu, list bullet, voice commands and their phrases), words, corrections, custom modes (with or without their examples), the edited instructions of the built-in modes, custom commands and their phrases. The **first name and display name** are unticked by default.
- **What never leaves.** API keys, history, statistics (and the settings that control how long they are kept), the trial bench and the computer’s settings (keys, microphone, sounds, engines, appearance). To save everything, there is the full backup.
- **Importing.** “Import a user…”, then choose the file (on Linux, type its path). Scriibe refuses anything that is not a user file or is too big, then shows a preview: a name to give and a box per category. **An import always creates a new user**, which does not become active by itself, and touches none of the existing ones; a name already taken gets a number. Same limits and rules as the dictionary and command imports: new identifiers, numbered titles, unreadable shortcuts set aside. Read a file that comes from someone else: a correction replaces a word in all your dictations, an instruction is given to the model, a command presses a shortcut in the app.

### Users and earlier versions of Scriibe

On the first launch that stores the data per user, Scriibe first makes a **backup** of your files in “sauvegarde-avant-utilisateurs-*date*” (in the data folder), then creates the user “Principal” with your first name, dictionary, history and statistics. Scriibe never erases this folder: delete it yourself once you are sure you will not go back. It keeps your history as it was, dictated texts included, even if you later set “Keep the text” to off; uninstalling sends it to the Trash with the rest.

- **Going back to an earlier version of Scriibe.** It does not know about users: it reads the data folder without error, but your dictionary, modes and history will look empty. To get them back, quit Scriibe, then put the files of the backup folder (settings.json, dictionary.json, history.json, history-totals.json) back by hand at the root of the data folder. If you later relaunch the new version, it picks up the existing user instead of making a new one.
- **Copying Scribe’s folder over it.** If you copy Scribe’s data folder into a folder already organised by user, Scriibe keeps your user as it is and merges nothing: the copied files are set aside in a new backup. To bring in Scribe’s data, copy its folder before the first launch of this version of Scriibe.
- **If the storage change fails.** Scriibe keeps the old layout for that launch and tries again at the next one; the log gives the reason, and the “Users” card warns that users are not available.

## Appearance {#indicator}

During the dictation, a small pill at the bottom of the screen shows where Scriibe is, without you having to look elsewhere. It never takes the focus: what you type keeps going into your app. *Why:* without it, you would not know whether Scriibe hears you until you had spoken into the void.

::: samples
Listening
Cleaning up
Pasted
:::

- **Listening**: “Listening…”, or a dot or a curve that follows your voice depending on the style. “I can’t hear anything…” or “I can barely hear you…” if the microphone is too weak.
- **Cleaning up**: a turning arc (with “Cleaning up…” in the pill), while the text is transcribed and cleaned up. For a translation, the language is announced.
- **Pasted**: a ✓ confirms that the text has arrived.
- **{{if mac}}The menu bar icon{{/if}}{{if windows}}The icon near the clock{{/if}}{{if linux}}The top bar icon{{/if}}** always changes colour: **grey** at rest, **red** while listening, **orange** while processing, **green** once the text is pasted, **blue** for a message. It is useful when the pill is turned off.{{if linux}} If your desktop does not show the icon, the state can be read in the page’s sidebar.{{/if}}
- {{if mac,linux}}**The mode next to the icon**: in Appearance, card “Indicator appearance”, the box “Write the active mode next to the {{if mac}}menu bar{{/if}}{{if linux}}top bar{{/if}} icon” (unchecked at first) writes the short name of the mode (Simple, Formal, Literal…) next to the icon, and changes it as soon as you change mode. A custom mode name that is too long is cut with “…”. A setting of the computer, like the rest of the appearance. *Why:* you see the mode without opening the menu.{{/if}}{{if windows}}**The mode in the tooltip**: hover the icon near the clock, the tooltip gives the state and the active mode (“… · Mode: Simple”). Windows shows no text next to the icon: there is no box to tick.{{/if}}
- **Error**: when a command is not recognised or cannot be done, or when the dictation fails (microphone, transcription), the pill stays on screen with what happened, until you click its ✕ or dictate again. For a command, a short low sound goes with it (unless you turned the sounds off). Clicking the ✕ is designed not to take the focus (your app keeps it); if, on your system, typing no longer goes into your app after a click, click in your app again.
- **Message**: text copied but not pasted, a tip or a refusal shows on the pill for 10 seconds by default; the duration is set in Appearance, card “Indicator appearance”, “Message duration” (3 to 30 seconds). Short confirmations (“Nothing heard”, “Opening the application”) keep their brief duration. *Why:* 4 seconds was not enough to read a sentence that names a menu path. When a message (or an error) names a card, **click the pill**: the Scriibe window opens on that card, unfolded. Clicking does not take your app's focus, like the ✕.
- **Command and translation**: during a command dictation the indicator takes its own colour (pink by default) and shows a “›_” mark; during a translation it turns orange by default with “A→”. You see at a glance which mode you started, without relying on colour alone. Both colours are chosen in Appearance (“Command colour”, “Translation colour”). The “dot” style, too small for a mark, only changes colour. With both keys held (translated search), the indicator keeps the command colour and shows “›_ A→”.
- Three styles (pill, plain dot, level meter), three positions, twelve colours and an adjustable transparency. The pill is on by default; it is turned off in the settings. The window appearance (light, dark or the system one) is set in the same place, Appearance.

### View: Essentials or Advanced

At first, Scriibe shows only the **Essentials**: what you need to dictate, adjust your text and install. Everything marked “Advanced” (engine versions, the addresses of LM Studio, Ollama and Unsloth, mode import, several users, Measurements and trials…) is hidden, but nothing is removed. A button at the bottom of the menu, above “Help”, switches: “Show everything (advanced view)” or “Back to the essentials”; the “View” card in Appearance does the same. A link that points to a hidden card (in the Help, a message, a lock) shows it with a “Advanced setting” banner and a “Show everything” button. A setting you already use (a LM Studio engine in service, a mode of yours, a second user…) stays visible. If you were already using Scriibe before this version, you see everything, as before.

### Add a language

Scriibe speaks three languages (French, English, Spanish), but you can add others without installing anything: a language is a folder of files that you drop into Scriibe’s folder. *Why:* one more language needs no update and no build, only a folder that Scriibe checks before accepting it.

- In Appearance, “Languages” card: “Open the languages folder” opens the right folder. Create a subfolder there named after the language code (`it`, `pt`, `de`…) with at least `langue.json` and `interface.json` (`{}` is enough); `dictee.json` (spoken signs and voice commands), `consignes.json` (the clean-up instruction) and `aide.md` are optional.
- **Restart Scriibe**: added languages are only read at launch. The card then says whether the pack was accepted or discarded, and why.
- Without `dictee.json` or without commands, there is **no voice command** in that language; without `consignes.json`, the clean-up receives the **French** instruction and the model writes in French; untranslated text is shown in English.
- If the folder disappears or becomes invalid, the command phrases you had customised for that language are lost and the dictation language falls back to French.

::: example
You say :: *“ciao virgola come stai punto interrogativo”*
Scriibe pastes :: **Ciao, come stai?**
With an Italian pack that defines “virgola” and “punto interrogativo”, the spoken signs are written like in French.
:::

The full guide (files, checking with `scriibe langue verifier`, pitfalls) is in the repository’s `docs/LANGUES.en.md`.

[→ Adjust the indicator](tab:appearance#indicateur)

## Data and system {#data}

### Launching Scriibe when you log in

Data and system, “Launch at startup” card: tick the box and Scriibe starts by itself when you log in, **without a window**: the icon {{if mac}}in the menu bar{{/if}}{{if linux,windows}}near the clock{{/if}} is there and the dictation key is ready. It is off by default; unticking removes the entry. {{if mac}}The entry is shown in System Settings → General → Login Items (macOS may show a “background item added” notification, that is normal). If you move Scriibe.app, start it once by hand: the entry updates itself. If you turned it off in System Settings, the box is unticked; ticking it again turns it back on.{{/if}}{{if linux}}The entry is a file in ~/.config/autostart, shown in your desktop environment’s “Startup Applications”. If you move Scriibe, start it once by hand: the entry updates itself.{{/if}}{{if windows}}The entry is shown in Task Manager, “Startup apps” tab; if you turn it off there, the box is unticked, and ticking it again turns it back on. If you move scriibe.exe, start it once by hand: the entry updates itself. No black window opens at startup.{{/if}}

### Backing up and restoring your data

Data and system, “Back up and transfer” card, at the top (full backup): “Save a backup” writes a single file (.scriibe.json) with your settings and modes, your dictionary, your history and your statistics. Scriibe reads it back before saying “done”. The file is unencrypted and the history contains the texts you dictated: keep it wherever you like, but not inside Scriibe’s folder. API keys, downloaded models, trial benches and logs are not part of it. “Restore a backup” first shows what will be replaced, asks for your agreement, keeps a copy of the current state in the data folder (avant-import-…) and then restarts Scriibe. If the backup comes from another system, this computer’s keys, microphone, sounds and model paths are kept. Further down, the same card has one line per export and import of a part (user, dictionary, modes, voice commands): each button opens, on its own page, the export or import card you can also find there; history retention is a link to its card.

### Uninstalling Scriibe

Data and system, “Uninstall Scriibe” card (or, for troubleshooting, the “scriibe desinstaller” command, which shows the exact list with “--liste” without touching anything). Scriibe first shows **the exact list** of what goes, with sizes, and of what stays; offers a **backup** (ticked); then asks for a last confirmation. If the backup fails or is cancelled, nothing is removed. Everything goes **to the Trash** ({{if mac}}the Mac’s{{/if}}{{if linux}}your desktop’s{{/if}}{{if windows}}Windows’{{/if}}), so it is recoverable until you empty it: your settings, your dictionary, your history, the downloaded engines, the window caches and the program itself. The “Keep my downloaded models” box leaves the models folder in place for a reinstall. Models stored elsewhere (LM Studio, for example) are never touched; a link to a model is removed without touching the model. API keys are erased {{if mac}}from the keychain (macOS may ask for access again, up to once per key; otherwise: Keychain Access, search “Scriibe”){{/if}}{{if linux}}from the desktop keyring (“secret-tool clear service Scriibe account openrouter” if needed); also remove DEEPGRAM_API_KEY and OPENROUTER_API_KEY from your shell profile if you had them there{{/if}}{{if windows}}from Credential Manager (Windows Credentials, “Scriibe”){{/if}}, and the startup entry is removed. {{if mac}}Scriibe’s permissions are removed too (if needed: System Settings → Privacy & Security): after a reinstall, macOS asks for them again, Input Monitoring (the key), Accessibility (pasting) and Microphone, and Scriibe must be relaunched after each. If you remove Scriibe from one of these lists with the “−”, the “+” finds it again with ⌘ + Shift + G, typing ~/Applications. {{/if}}Finally Scriibe closes, a helper does the work and a last message says what was removed and what remains. The button is greyed out if the SCRIIBE_DATA variable is set (trials), and a compiled or shared program is not removed.{{if windows}} If you installed Scriibe with the installer, you can also use Settings → Apps → Installed apps → Scriibe → Uninstall: it asks whether to delete your data too (“No” by default).{{/if}}{{if linux}} If you installed Scriibe with the script, “bash installer-scriibe-linux.sh --desinstaller” also removes it (read the script before running it): it asks whether to delete your data too (“no” by default).{{/if}}

## Measurements and trials {#measures}

These tools are not for everyday use: they answer a precise question. Choose them according to what you want to know.

#### Does Scriibe work well for me, for real?

The Test bench (Measurements and trials): you read 17 tricky phrases (hesitations, false starts, questions, dictated signs), and each one is checked automatically. It shows what Whisper heard, what would be pasted, the time of each step, and the microphone level.

#### The bench phrases are not in the right language.

They follow the dictation language (Dictate → “Dictation language”), not the interface language: Whisper transcribes in the language chosen, so you read phrases in that language. To read the 17 phrases in English, choose “English”, then put “French” back when you have finished. The typing test, on the other hand, follows the interface language.

#### What did a change modify?

Each bench run is kept with its settings (version, engines, models, microphone). Do a new run after changing a setting or installing an update, then “Compare two runs”: the changed words, and the checks gained or lost. That is how you judge Whisper “small” against “base”, or the cloud against local.

#### Which engine should I choose on my computer?

The Home assistant suggests a setup according to the cores, the memory and the graphics card, with the times measured on an ordinary laptop. A bench run then tells you whether it suits you. Careful: a single run of 17 phrases gives a trend, not a firm measurement; reading the phrases again also changes what Whisper hears.

#### Which cleanup model should I choose?

Measurements and trials, “Cleanup test bench” card. No need to speak: only the cleanup is tried, on a written sentence.

1. Write a sentence the way you would say it, with its “um”s and corrections (“Restore the example” puts back the starting one).
2. With “+ Add a model”, choose each model to compare: the engine, then the model.
3. Click “Run the trials”: each model gives its text and its time, side by side, with the current mode.
4. “Use this model” selects it for your dictations.

An online model (OpenRouter) sends the sentence to the service, as for a dictation.

#### How do I find the dictations the model touched up?

In the History, tick “Rewritten dictations”: only the dictations whose cleanup changed the text remain (the “Rewritten” badge marks them too), whatever the mode, Simple included. The filter combines with the period, the app and the searched words. Not counted: a dictation the guard rejected (your raw text was pasted), one that was skipped or too short for the model, or whose text did not change. If the text of dictations is not kept, there is nothing to compare: the dictation counts as soon as the model answered. In the same way, the “Voice commands” box keeps only the commands (their “Voice command” badge takes the colour of “Command colour”, in Appearance of the indicator).

#### How long do I wait?

The History gives, for each dictation, the transcription time, the cleanup time and the total since the key was released. The Log keeps one line per step (never the text).

For an overview: Measurements and trials, “Dictation timings” card. At the top, the averages of your latest dictations, step by step: transcription, cleanup, total with model, and total when the cleanup was skipped (text already clean or long dictation). Below, one line per dictation: number of words, speaking time, time of each step and the decision taken. After changing a model or a setting, do a few ordinary dictations and compare the averages.

#### What do the Home cards show?

At the top, four figures: the words dictated since the beginning, today’s (compared with yesterday at the same time), your average speed and the time saved. Below, “Words dictated per day” shows the last 14 days as bars, with 🔥 the number of days in a row you dictated; “Where I dictate” gives the share of your words in each app; “Latest dictations” recalls the last five, and “See all” opens the History.

The handle between “Words dictated per day” and “Where I dictate” sets their width: drag it, or use the left and right arrows; a double-click restores the original width. Scriibe remembers it from one launch to the next, like the width of the two Dictionary cards. When the window is narrow, the two cards go one under the other.

#### Which model cleaned up my dictation?

The History shows it under each dictation where the model worked: “Model used: …” (cleanup, translation, a reply the safeguard rejected, and also a model failure). Nothing is written for a short or skipped dictation, or one without cleanup, since no model was called. Dictations made before this feature do not have this information.

#### How much time did I save each day?

The title of each History card gives, after the number of dictations and words, the time saved that day (for example “12 dictations · 340 words · 14 min saved”). The calculation is the one of Home, dictation by dictation, at your typing speed.

#### How is the time saved shown on Home calculated?

For each dictation, Scriibe compares the time spent speaking with the time it would have taken you to type the same text, at your typing speed (set to {{typingWPM}} words per minute in “My typing speed”, for the whole history, purged days included: only the day’s totals remain).

#### What is my real typing speed?

In Measurements and trials, “My typing speed”: you copy out a text of a few lines, the timer starts at your first letter, mistakes turn red, and the attempt stops when the text is identical (or with “Finish”). The result is net (words of the text × share of correct letters ÷ minutes). Not kept: an attempt under 90% correct letters, shorter than 12 s, longer than 10 min or above 200 words/min. “Use” carries the average of the attempts kept over to your typing speed; the time saved is then recalculated for the whole history.

#### What is the report for?

Measurements and trials → “Report to paste to me” → “Copy the report” puts the installation state, the last bench run and the last lines of the log on the clipboard: that is what to paste so that you can be helped with a problem.

[→ Measurements and trials](tab:measures#bench-banc-de-dictee-les-17-phrases-de-scribe) [→ Report and log](tab:measures#journal-rapport-a-me-coller)

## Common problems {#problems}

#### Scriibe hears nothing.

The microphone level shows in the Test bench (Measurements and trials). {{if mac}}On Mac, check “Microphone” in System Settings → Privacy & Security: Scriibe’s switch must be on; then quit Scriibe and restart it.{{/if}}{{if linux}}Check the input volume in the system’s sound settings.{{/if}}{{if windows}}On Windows, check Settings → Privacy → Microphone: microphone access must be allowed. Your antivirus may also ask for your approval before the microphone opens: allow Scriibe in its window, then try again.{{/if}} Also check the chosen microphone (Dictate → Microphone).

#### Nothing is pasted, or a phrase is missing.

Look at the log (Measurements and trials, at the bottom of the page): each dictation leaves a line there, “collage: … signes envoyés à …”. If the line says “copié seulement”, the text is on the clipboard: {{if mac}}⌘V{{/if}}{{if linux,windows}}Ctrl+V{{/if}} pastes it. {{if mac}}Most often, the “Accessibility” permission (labelled “Device control and data access” on some macOS versions) is missing, in System Settings → Privacy & Security: turn on Scriibe’s switch, then quit Scriibe and restart it.{{/if}}{{if linux}}In a terminal, paste with Ctrl+Shift+V.{{/if}}{{if windows}}Pasting is blocked by Windows in a window started as administrator.{{/if}} If the line says the text was sent but nothing appears, the app did not read the clipboard: try in {{if mac}}TextEdit{{/if}}{{if linux}}a text editor{{/if}}{{if windows}}Notepad{{/if}} to see whether the problem comes from the app, and copy the report.

#### My key does nothing.

Dictate → “Test my key”, then hold the key: if Scriibe does not switch to listening, another program may be capturing it (macro tool, keyboard software). Choose another key or a combination. {{if mac}}On Mac, first check that Scriibe has the “Input Monitoring” permission (System Settings → Privacy & Security), then quit Scriibe and restart it: without it, the log says that macOS refuses the global key.{{/if}}{{if windows}}If the log mentions a refused keyboard hook, restart Scriibe.{{/if}}

#### The indicator stays stuck waiting although I released the key.

Most of the time, pressing the dictation key again and releasing it is enough: the indicator unblocks. If it stays stuck anyway, open the journal (Measurements and trials, at the bottom of the page) to see the last step recorded, or quit Scriibe and start it again.

#### The beginning of my sentence is lost.

With a Bluetooth headset, the system switches to “hands-free” mode when the microphone opens (1 to 3 s): wait until the pill shows “Listening…” before speaking, or better, choose a wired or USB microphone in Dictate → Microphone. A laptop microphone is often weak: the Test bench shows its level.

#### The first phrase after a long pause is slow.

To give memory back, Whisper stops after 10 minutes without dictation and llama.cpp’s cleanup model after the set duration (“Keep the model loaded”). They come back when you press the key: Whisper in about a second, the local model in 15 to 45 s without a graphics card. Choose “as long as Scriibe is running” to keep it loaded.

#### A program or a model is missing.

Engines and models (installation cards): whisper-server, a Whisper model (to begin with, ggml-small-q8_0.bin on a PC without a graphics card, ggml-base.bin lighter and faster but with more mistakes; a model already installed is kept, nothing is replaced), and for local cleanup llama-server and a GGUF model. Each download shows its size and source before asking for your consent; an interrupted connection resumes where it stopped. The simplest: the “Install everything” button on Home, which puts everything missing in place after a single agreement (“Run the first-launch assistant again”, in Getting started, reopens it).

#### A message mentions Visual C++.

On Windows, the engines use a free Microsoft component, Visual C++, which may be missing or too old: dictation then fails when the engine starts. Engines and models → “Installation status” reports it and gives Microsoft’s link: download the file, open it (Windows asks for administrator rights), restart the PC, then start Scriibe again.

#### With llama.cpp, cleanup does not start.

It needs llama-server and a .gguf model file (Engines and models, installation cards, which tell you what is missing). If the engine log mentions memory, try “CPU only” in Engines and models → Graphics card: on a 2 GB card, the model does not always fit.

#### My question got an answer instead of being written.

The safeguard rejects most of these outputs: a mode that rephrases tries again in Simple, otherwise the text is pasted without cleanup. If one gets through with a custom mode, add a question example to that mode.

#### Whisper writes “Mardi” or “Vendredi” with a capital letter.

In French the days are written without a capital, but Whisper sometimes writes them the English way. It is only a matter of presentation: the meaning does not change. When a cleanup model is active, it fixes this; without it (Literal mode, cleanup “None”), the capital stays. To avoid it, add an automatic correction “mardi” → “mardi” in the Dictionary (one per day): it replaces any spelling with yours, capital included. Careful, it also puts the day in lower case at the start of a sentence.

#### A word is always misspelled.

Add it to “Words to write exactly”, or an automatic correction (what Whisper hears → what it should write). A bigger Whisper model hears better but takes longer: the Test bench lets you measure it on your phrases.

#### The music or video does not stop.

Check that “Pause music or video” is ticked (Dictate). The log says what Scriibe sees: “rien ne joue” lists the audio apps and their level, “pause demandée” says who the command went to. During a call, nothing is paused, on purpose.

#### The window is empty or does not open.

{{if mac}}Click the icon in the menu bar → “Open Scriibe”. Closing the window does not quit Scriibe: to stop it, “Quit Scriibe”.{{/if}}{{if linux}}Search for “Scriibe” in the application list, or click its icon at the top right → “Open Scriibe”. Closing the window does not quit Scriibe: to stop it, “Quit Scriibe”.{{/if}}{{if windows}}Right-click the icon near the clock → “Open Scriibe”. If WebView2 is missing, the same interface opens in your browser. Closing the window does not quit Scriibe: to stop it, “Quit Scriibe”.{{/if}}

#### How do I update?

Data and system: “Check for a new version” tells you whether a version newer than yours is published (version, date, source); no account or token is needed. {{if mac}}“Install and restart” asks for confirmation, downloads the new version, replaces the Scriibe.app application and restarts it, keeping the old one alongside.{{/if}}{{if linux}}“Install and restart” asks for confirmation, downloads the new version, replaces the scriibe program and restarts Scriibe, keeping the old one alongside (scriibe.old).{{/if}}{{if windows}}“Install and restart” asks for confirmation, downloads the new version, replaces scriibe.exe and restarts Scriibe, keeping the old one alongside (scriibe.exe.old).{{/if}} The automatic search (every 6 hours) is unticked at first. Its “How does it work?” part explains updating step by step and what goes out on the Internet, which is nothing personal.

#### How do I choose another version, or put back one older than 0.14.0?

In Data and system → Scriibe version, “Choose a version” lists the published versions Scriibe can verify (signed by the author, since 0.14.0): newer, the same or older. For an older one, Scriibe asks what to do with your settings: keep the current ones, or use the ones you had when you left that version (suggested by default when that version cannot read your current settings). Your current settings are saved first; the history, the dictionary and the users are never touched; the version you leave is no longer offered on its own. A version older than 0.14.0 has no signature: Scriibe does not install it. To put one back anyway: back up your data, download the file for your system from https://github.com/scarou/Scriibe/releases ({{if mac}}Scriibe-…-macos.zip{{/if}}{{if linux}}scriibe-linux-x64.zip{{/if}}{{if windows}}scriibe-windows-x64.zip{{/if}}), close Scriibe, {{if mac}}replace Scriibe.app with the one from the zip, where it is installed (the Applications folder, or the one in your home folder, ~/Applications){{/if}}{{if linux}}replace scriibe with the one from the zip (chmod +x scriibe), keeping the old one alongside{{/if}}{{if windows}}replace scriibe.exe with the one from the zip, keeping the old one alongside{{/if}}, then start Scriibe again. These old versions have neither “Go back”, nor start-up watching, nor file checking, and show recent settings without being able to change them; what a newer version added to the history may be lost if they rewrite it: the backup keeps it.

#### How do I go back to the previous version, or repair by hand?

After an update, the old version is kept next to the new one. In Data and system → Scriibe version, “Go back to the previous version” puts it back (nothing is downloaded) and restarts Scriibe. If Scriibe no longer starts, close it and type in a terminal {{if mac}}/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir (Scriibe.app must be in Applications; elsewhere, replace the start with its path; it reopens through “open”, like a double-click){{/if}}{{if linux}}~/scriibe/scriibe revenir (or the path where you put scriibe){{/if}}{{if windows}}C:\scriibe\scriibe.exe revenir (or the path of the folder where you put scriibe.exe; scriibe is not in the PATH){{/if}}. If the program has vanished (power cut during an update) but the old one is still alongside: {{if mac}}in Applications, rename Scriibe.app.old to Scriibe.app (remove “.old”), then open Scriibe. Scriibe.app.old is the old application, kept as it was; its name ends in .old, so macOS does not take it for an application and does not make a second Scriibe of it. Do not launch it and do not delete it.{{/if}}{{if linux}}in Scriibe’s folder, mv scriibe.old scriibe, chmod +x scriibe, then launch it.{{/if}}{{if windows}}in Scriibe’s folder, rename scriibe.exe.old to scriibe.exe, then launch it.{{/if}}

[→ Installation](tab:engines#install-etat-de-linstallation) [→ Report and log](tab:measures#journal-rapport-a-me-coller) [→ Update](tab:data#update-version) [→ How does it work?](tab:data#update-guide)

## About {#about}

::: about
:::
