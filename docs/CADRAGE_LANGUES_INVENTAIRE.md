# Inventaire de ce qui dépend d'une langue — Scriibe (lecture seule, 02/12/2026)

Chemins relatifs à la racine du dépôt. Aucun `.env` ni clé lu. Numéros de ligne valables au commit `5c2102d` (0.18.1).
Classement : **DONNÉE** = pourrait passer tel quel dans un fichier de langue ; **PARAMÈTRE** = comportement existant que la langue règle ;
**CODE** = logique propre à une langue, ne devient pas une donnée sans nouveau code.
Format d'une ligne : `fichier:ligne · quoi · forme actuelle · volume · CLASSE · tests/fixtures`.

---------------------------------------------------------------------------------------------------------------------------------
## 0. Les quatre axes de langue (et un cinquième implicite)

| Axe | Type Rust | Valeurs | Stocké où | Lieu |
|---|---|---|---|---|
| Langue de dictée | `DictationLanguage` | `fr` `en` `es` `multi` (serde lowercase) | `settings.json`, clé `language` | `crates/core/src/settings.rs:59` (+ `raw()` :68) ; TS `ui/src/lib/api.ts:131` |
| Cible de traduction | `TranslationLanguage` | `en` `es` `de` `it` `pt` | `settings.json`, clé `translationLanguage` | `crates/core/src/translation.rs:7` ; TS `api.ts:172` |
| Langue d'interface (choix) | `UiLanguage` | `auto` `fr` `en` | `settings.json` clé `uiLanguage` (settings.rs:443, liste de clés :613, lecture :801) **et** copie dans `ui-state.json` | settings.rs:199 ; TS `ui/src/lib/i18n.ts:5-6`, `uiState.ts:14,20` |
| Langue d'interface (résolue) | `UiLang` | `Fr` `En` | non stockée, calculée | settings.rs:221 ; `UiLanguage::resolve(system)` :209 |
| Catalogue de phrases de commandes | `commands::Lang` | `Fr` `En` `Es` | `settings.json` `voiceCommands.{fr,en,es}` (phrases perso) | `crates/core/src/commands.rs:131` |
| Langue d'un signe | `spoken_signs::Langs` | `Fr` `En` `Es` `EsBare` `Both` | code | `spoken_signs.rs:37` |
| Signes actifs | `spoken_signs::Active{fr,en,es}` | NEUTRAL FR EN ES BOTH | code | `spoken_signs.rs:51-90` |
| Langue des consignes de mise au propre | `cleaner::PromptLanguage` | `Fr` `Es` (fr, en ET multi → `Fr`) | dérivé de `DictationLanguage` | `cleaner.rs:463-476` |

Pas d'enum nommé `Language` ou `Locale`. Aucune des langues de dictée n'a de pack « anglais » pour les consignes : **dictée `en` et `multi` reçoivent la consigne FRANÇAISE** (choix d'origine de Scribe, empreinte `4ed86f0c1c154918`).

### Indépendance des axes
- **Interface ⟂ dictée ⟂ traduction : trois réglages indépendants** (Réglages : `uiLanguage`, `language`, `translationLanguage`). Aucun couplage, sauf :
  - l'assistant de premier lancement choisit la langue de DICTÉE d'après la langue du système (voir §6) ; il ne touche pas `uiLanguage`.
  - `commands/validate-phrase` reçoit `lang: i18n.lang` (langue d'INTERFACE) pour choisir le catalogue où ranger la phrase (`mod.rs:1803`) — seul pont interface→catalogue de commandes.
  - Le test de frappe suit la langue d'INTERFACE (`TypingTest.svelte:15`), le banc de dictée suit la langue de DICTÉE (`bench.rs:75`).
  - Dictionnaire (page) : signes montrés = ceux de l'interface + les `es` si dictée es/multi (`Dictionary.svelte:25-27`).
  - Commandes intégrées (page) : colonnes montrées = langue d'interface + `es` si dictée es/multi (`BuiltinCommands.svelte:28`).

### Comment la langue d'interface est choisie et stockée
1. Réglage `uiLanguage` ∈ {auto, fr, en} dans `Settings.svelte:136` (select) → `settings.change({uiLanguage})` → `settings.json` (Rust).
2. Copie dans `ui-state.json` (dossier de données ; `crates/platform/src/ui_state.rs:103-104`, filtre `fr|en|auto`), lue AVANT l'affichage (`i18n.svelte.ts:5-6`, `uiState.ts`) pour éviter un flash de français. `settings.svelte.ts:13,20` réaligne `i18n.use(...)` à chaque chargement.
3. `resolveLanguage` (`i18n.ts:9-17`) : choix fr/en, sinon 1re langue de `navigator.languages` qui soit fr ou en, sinon `en`. Côté Rust (menu de l'icône, infobulles) : `UiLanguage::resolve(system_language())` — `platform/src/locale.rs` (Windows `GetUserDefaultLocaleName`, macOS `defaults read -g AppleLocale`, Linux `LC_ALL/LC_MESSAGES/LANG`), « fr* » → Fr sinon En (settings.rs:209-216). Deux implémentations séparées (TS et Rust) de la même règle.
4. Pas de 3e langue possible sans élargir : `type Lang = 'fr'|'en'` (i18n.ts:5), `UiLanguageChoice` (uiState.ts:14), `UiLang`/`UiLanguage` (settings.rs), le filtre `fr|en|auto` d'`ui_state.rs:103`, `i18n.locale` (`en-GB`/`fr-FR`, i18n.svelte.ts:30), `format.ts` (5 sites), `App.svelte:52,137` (`document.lang`, Aide).

### Comment le serveur local sert l'interface (pour charger un fichier de langue sans recompiler)
- `crates/cli/src/web/assets.rs:5-8` : `#[derive(RustEmbed)] #[folder = "../../ui/dist"] #[allow_missing = true] struct Ui;` — tout `ui/dist` est embarqué dans l'exécutable à la compilation. `get(path)` (:35-47) refuse `..` et segments vides, renvoie le contenu + type MIME (`content_type` :18-30 : html js css json svg png ico woff2 wav) ; `index.html` absent → page « Interface absente ». Routage : `crates/cli/src/web/mod.rs:807` `(Get, asset) if !asset.starts_with("api/")` → `assets::get`. Adresse secrète `/<jeton>/`, `base: './'` dans `ui/vite.config.ts`.
- Aujourd'hui les deux dictionnaires d'interface (`locales/en.ts` 1221 l., `locales/en-server.ts` 533 l.) sont **importés statiquement** (`i18n.ts:1-2`) donc compilés dans le bundle JS puis dans le binaire : changer une traduction = `npm run build` + `cargo build`.
- Pistes SANS recompiler : (a) `rust-embed` en mode debug lit le disque (comportement par défaut sans la fonction `debug-embed`) mais pas en release ; (b) le serveur sait déjà servir des JSON (`content_type`) et des routes `api/...` à la volée (ex. `api/signs`, `api/phrases`, `api/commands`) : ajouter une route `api/lang/<code>` qui lit un fichier du dossier de données (même rangement que `ui-state.json`, `dictionary`, `profile_file`) est le chemin naturel ; la page ferait `fetch` au lieu d'`import`. Le serveur Rust reste la seule source pour : signes, phrases de commandes, banc, essais (tout ce qui est « dictée »), donc un pack côté Rust doit être lu par Rust.
- Contrainte : `i18n.test.ts` (vitest, `import.meta.glob` des sources) échoue si une clé française utilisée par `t('…')` n'a pas de traduction, si une traduction est orpheline, si les `{valeurs}` diffèrent ; il lit les .ts/.svelte, pas des fichiers externes → un pack externe demande un nouveau contrôle (build ou test).

---------------------------------------------------------------------------------------------------------------------------------
## 1. INTERFACE (page Svelte + menu de l'icône)

Mécanisme : **le texte français est la clé** (`t('texte français', {vars})`, `tx('…')` pour constante) ; `translate(text, lang)` = `en[text] ?? enServer[text] ?? fromTemplate(text) ?? text` (`ui/src/lib/i18n.ts:55-58`) ; le français n'a pas de fichier (le source EST le pack fr).

- `ui/src/lib/i18n.ts:1-70` · moteur : types `Lang`/`UiLanguage`, `resolveLanguage`, `fill` (`{nom}`), `tx`, `templateOf`/`fromTemplate` (retrouve les valeurs dans un message Rust à partir d'un modèle `{valeur}`, traduit aussi les valeurs connues), `placeholders` · fonctions · 70 l. · **CODE** (générique, indépendant de la langue ; `Lang='fr'|'en'` en dur) · `i18n.test.ts`
- `ui/src/lib/i18n.svelte.ts:1-54` · état réactif `I18n{choice, lang, locale}`, `keyName`, `joinKeys`, `t` · classe · 54 l. · **PARAMÈTRE** (`locale` : `en-GB`/`fr-FR` ligne 30) · `i18n.test.ts`, `textes.test.ts`
- `ui/src/lib/locales/en.ts` · traduction des textes de la PAGE · `Record<fr, en>` · ≈1036 entrées (1221 l.) · **DONNÉE** · `i18n.test.ts:82` (aucune clé orpheline, aucune manquante), `:75` mêmes `{valeurs}`, `:92-105` tutoiement (aucun « vous/votre/vos » dans les clés fr ni dans l'Aide fr)
- `ui/src/lib/locales/en-server.ts` · traduction des textes ENVOYÉS PAR RUST (modes, messages de pastille, erreurs, catalogue de téléchargements, noms de touches, banc, utilisateurs, export/import) · `Record<fr, en>` · ≈409 entrées (533 l.) ; sections : modes (108-130), téléchargements (132), Hugging Face (172), assistant (177), micro (200), langues de traduction (204 : `anglais→English`…), pastille (211), commandes sur sélection (223), touches (250), refus de touches (280), pastille sous la touche (300), reformulation (319), extraits (334), sites (341), banc (348-390), contrôles banc/essai (391), utilisateurs (423), export/import (448), correction du mot d'origine (522) · **DONNÉE** mais **couplée à la lettre au texte français écrit dans le Rust** (voir §7) · `i18n.test.ts:42-53,75` (modèles `{valeur}`)
- `ui/src/lib/format.ts:6,11,17,24,29,59` + `display.svelte.ts:5-9` · séparateur décimal (`,`/`.`), milliers (` `/`,`), `Mo`/`MB`, `Go`/`GB`, « à »/« at » dans `when()` · 5 `lang === 'en'` · **PARAMÈTRE** (décimal, milliers, unités, mot « à ») · `format.test.ts`
- `ui/src/tabs/History.svelte:46,50`, `Dashboard.svelte:23,113`, `Dictionary.svelte:40,44` · `toLocaleDateString(i18n.locale)`, `localeCompare(…, i18n.lang)` · 6 appels · **PARAMÈTRE** (dérive de `locale`)
- `ui/src/lib/typing.ts:41` · `new Intl.Segmenter('fr', …)` · en dur · **PARAMÈTRE** (devrait suivre la langue) · `typing.test.ts`
- `ui/src/App.svelte:52` `document.documentElement.lang = i18n.lang` ; `:137` `i18n.lang === 'en' ? <HelpEn/> : <Help/>` · **CODE** (aiguillage binaire) · `i18n.test.ts:55` (structures des deux Aides)
- `ui/src/lib/tabs.ts` · `label:`/`description:` des onglets, traduits par `t(tab.label)` · lus par regex dans `i18n.test.ts:13` · **DONNÉE** (dans du code)
- `ui/src/tabs/Settings.svelte:29-38` · listes `languages` (fr, en, es, multi) et `translations` (en, es, de, it, pt) avec `tx('Français')`… · 4 + 5 entrées · **DONNÉE** (liste des langues proposées) · —
- `ui/src/tabs/Settings.svelte:136` · select « Langue de l'interface » · —
- `ui/src/tabs/Bench.svelte:137` · table `{fr:'Français', en:'Anglais', es:'Espagnol', multi:'Plusieurs langues'}` (doublon de Settings) · **DONNÉE**
- Volume d'appels `t('…')` : ≈ 780 (Settings 93, Dictionary 94, Update 91, Modes 66, History 51, UserImport 41, Bench 39, UserExport 35, Install 32, BackupTransfer 27, System 25, Dashboard 21, Users 20, KeyPicker 20, Assistant 19, …).
- `ui/src/lib/typing-texts.json` / `typing-texts-en.json` · 3 textes de frappe chacun (fr = extraits de `TypingTest.swift` par `tools/extraire_frappe.py`) ; `typing.ts:1-2,12,15` ; `TypingTest.svelte:15` (`i18n.lang==='en'?…`) · **DONNÉE** · `typing.test.ts`
- Menu de l'icône et infobulles (Rust, deux langues écrites en dur dans des `if english`) :
  - `crates/cli/src/tray_source.rs:17-31` (`update_text`), `:33-182` `menu_view_in` : 2 jeux complets de libellés (open_page, copy_last, mode, user, open_data, open_log, quit, 3 indications « Maintiens X pour dicter », « traduire en {langue} », « Traduction indisponible… », « Mode : … » ×3) · ≈25 chaînes × 2 langues · **DONNÉE** (mais en `if/else` dans une fonction) · tests `tray_source.rs:240-372` (≈14 tests)
  - `crates/cli/src/commands.rs:243-273` · 3 infobulles d'icône par système (Windows, macOS, Linux) en fr/en · 6 chaînes · **DONNÉE**
  - `crates/platform/src/keys.rs:725-753` `english_label` : 27 noms de touches fr→en (match) ; labels de touches français dans `keys.rs` (≈28 l. accentuées) · **DONNÉE** (+ `en-server.ts:250-300`) · tests `keys.rs:1022-1033`
  - `crates/platform/src/indicator.rs:97` `describe_in(state, english)` et `tray_menu.rs:44-53` `state_tooltip(…, english)` · états de la pastille en 2 langues · ≈13 chaînes · **DONNÉE** · tests internes
  - `ModeEntry.summary` du menu : `mode.summary()` (français SEUL, même en anglais ; `tray_source.rs:75`) ; seul `label_en()` est traduit · incohérence existante
  - `RewriteMode::label()` (modes.rs:140) / `label_en()` (:155) / `summary()` (:169) : noms et résumés des 9 modes en match fr ; `label_en` en match en ; résumés traduits seulement dans en-server.ts (:119-130) · 9 + 9 + 9 · **DONNÉE** · `modes.rs` tests, `tray_source.rs` tests
  - `TranslationLanguage::label/name/name_en/prompt_name` (translation.rs:20-58) : noms des 5 langues de traduction en 4 formes (« Anglais », « anglais », « English », « portugais du Brésil ») · 5×4 · **DONNÉE** · en-server.ts:204 (`anglais→English`)
- Overlay (pastille) : `ui/src/overlay/OverlayView.svelte` 4 `t()` ; textes de la pastille ENVOYÉS par Rust (`IndicatorState::Message`) en français, traduits par en-server.ts.

---------------------------------------------------------------------------------------------------------------------------------
## 2. AIDE

- `ui/src/tabs/Help.svelte` · 478 l., 13 rubriques `data-help` (start, dictate, modes, dictionary, commands, engines, privacy, profile, indicator, data, measures, problems, about ; lignes 119, 139, 176, 222, 253, 274, 313, 331, 362, 386, 399, 417, 439) · HTML Svelte en français, SANS `t()` (0 appel) · **DONNÉE** (prose) mais en balisage Svelte (liens `nav.go`, `HelpButton`, composants) → **PARAMÈTRE/CODE** pour l'extraction en fichier
- `ui/src/tabs/HelpEn.svelte` · 495 l., même structure · fichier jumeau écrit à la main · **DONNÉE** (idem)
- `ui/src/lib/help.ts:1-20` · `helpSections` (13 `{id,title}` en français) ; titres traduits par `t()` ailleurs · **DONNÉE**
- `ui/src/lib/helpsearch.ts` (43 l.) · `fold` (NFD, œ→oe, æ→ae, apostrophes, insécables) + `findMatches` · agnostique de langue sauf le repliement latin · **CODE** (léger) · `helpsearch.test.ts`
- `ui/src/lib/helpSearch.svelte.ts`, `components/HelpSearchBox.svelte:63` (relit `i18n.lang`) · recherche plein texte dans le DOM de l'Aide affichée · **CODE**
- `ui/src/lib/about.ts` (8 l.) + `components/HelpAbout.svelte` (10 `t()`) · rubrique « À propos » · **DONNÉE**
- `ui/src/components/HelpButton.svelte` (1 `t()`) ; boutons `help="…"` dans les `Card` (renvoi vers les rubriques) · —
- Contrainte : `i18n.test.ts:55-73` compare la structure (sections, nombre de titres/liens/paragraphes) de Help.svelte et HelpEn.svelte ; `:103` Aide fr au tutoiement. L'Aide es/de… serait un 3e fichier jumeau + 3e test de structure.
- Documents hors `crates/` et `ui/src` mais de même nature (pack « aide ») : `README.md`/`README.en.md` (62/78 l.), 6 guides `docs/INSTALLATION_{WINDOWS,MACOS,LINUX}[_EXPERT].md` + 6 jumeaux `.en.md` (61 à 165 l.). Règle (docs/I18N.md) : toute modif d'un guide fr se reporte dans son `.en.md`.

---------------------------------------------------------------------------------------------------------------------------------
## 3. DICTÉE (ce qui s'applique au texte de la transcription)

### 3.1 Aiguillage par langue de dictée (tous les `match`/`if` sur `DictationLanguage`)
- `crates/core/src/spoken_signs.rs:64-77` `Active::of(language)` · fr→FR, en→EN, es→ES, multi→BOTH · match 4 bras · **PARAMÈTRE**
- `crates/core/src/spoken_signs.rs:79-85` `Active::allows(Langs)` · Both = `!es || fr || en` ; Fr/En/Es selon drapeau · **CODE** (règle de combinaison)
- `crates/core/src/spoken_signs.rs:86-88` `es_only()` · dictée espagnole seule : pas de « à la ligne » dit seul (:643-650) · **CODE**
- `crates/core/src/commands.rs:613-620` `catalogues(language)` · fr→[Fr], en→[En], es→[Es], multi→[Fr,En,Es] · **PARAMÈTRE**
- `crates/core/src/commands.rs:601-610` `effective_phrases(def, custom, lang)` · phrase perso si présente, sinon défaut par langue · match 3 bras · **CODE** (3 champs fixes `phrases_fr/en/es`)
- `crates/core/src/commands.rs:120-127` `VoicePhrases::for_language` · 3 champs fixes `fr/en/es` · **CODE** (structure `BTreeMap` par langue figée à 3)
- `crates/core/src/commands.rs:366-378` `pair(id, lang)` · `entourer.*` : guillemets fr `« ` ` »`, en `" "`, es `« »` collés ; parenthèses/crochets/accolades identiques · match 3 bras · **DONNÉE** (paires de guillemets par langue) · `espagnol.json` (recognize_command), tests `commands.rs`
- `crates/core/src/commands.rs:727-775` `pivot_words(lang)` · mots d'une commande « mal dite » (gras, italique, parenthèse, dictionnaire…) · 12 fr + 14 en + 12 es · **DONNÉE** · tests `commands_404…`
- `crates/core/src/settings.rs:871-873` `lists_on()` · listes dictées actives sauf `en` et `es` (donc ACTIVES en `multi`) · `!matches!(…)` · **PARAMÈTRE** (drapeau « listes ») · `fixtures/settings.json`, `settings_scriibe.rs`
- `crates/core/src/cleaner.rs:470-476` `PromptLanguage::of` · es→Es, sinon Fr · **PARAMÈTRE**
- `crates/pipeline/src/controller.rs:1485` `Active::of(settings.language)`, `:1486` `lists_on()`, `:1508` `Active::NEUTRAL` après traduction · **PARAMÈTRE**
- `crates/pipeline/src/controller.rs:1579-1581` · `french_typography` seulement si `language == Fr` et pas de traduction · `if` · **PARAMÈTRE** (drapeau « typographie fr ») ; même test en `cli/src/web/bench_view.rs:87`, `web/trial.rs:66,111`, `web/mod.rs:1369`
- `crates/engines/src/services.rs:424` · `restore_dictated_words` (word_guard) sauf si `Es` (D9) · **PARAMÈTRE** (drapeau « contrôle mot à mot »)
- `crates/engines/src/services.rs:52-55,400,419,434,463` · langue passée à Deepgram (`fr|en|es|multi`), à `PromptLanguage::of`, `accepts_in`, `accepts_for_mode_in`, `accepts_translation_from(…, settings.language, …)` · **PARAMÈTRE**
- `crates/engines/src/whisper.rs:496` · champ `language` du multipart = `raw()`, sauf `multi`→`auto` · **PARAMÈTRE** (code ISO) · tests whisper.rs
- `crates/core/src/bench.rs:75-81` `phrases_for` / `crates/core/src/clean_test.rs` `samples_for`, `samples_for_mode`, `checks_for_sample_in` · en→anglais, tout le reste (**dont `es`**) → français · `if == En` · **CODE** (aiguillage binaire, et trou : pas de banc espagnol)
- `crates/cli/src/assistant.rs:155-162` `first_launch_language(system)` : fr|en|""|c|posix→None ; es→Es ; autre→Multi · match · **PARAMÈTRE/CODE** · tests `assistant.rs:270-297`
- Autres lectures du réglage sans choix de contenu : `controller.rs:168,769` (préchauffage Whisper), `profile_file.rs:658` (`"language"` d'un fichier de profil), `platform/src/storage.rs` tests.

### 3.2 Signes dictés — `crates/core/src/spoken_signs.rs` (975 l.)
- `:93-537` `ALL: &[Sign]` · 89 signes `{said, pattern(regex), written, kind, isolated, langs}` · répartition `langs` : Fr 16, En 23, Es 32, EsBare 1, Both 17 · **DONNÉE** (said/pattern/written/kind/isolated/langs sont des littéraux ; `pattern` est une regex en `r"…"`) · `fixtures/spoken_signs.json` (100 cas), `crates/core/tests/spoken_signs_scriibe.rs`, `fixtures/espagnol.json` (27 cas `spoken_signs_apply_lang`), `tests/espagnol.rs`
  - Zones (lignes absolues) : 93-176 signes français historiques (parenthèse, guillemets, crochet, accolade, virgule, point, retour/nouveau paragraphe…) ; `:150`/`:159` variantes « point la ligne », « passe la ligne » ; `:176` « à la ligne (dit seul) » (`isolated`, `pattern` vide) ; `:178-226` A. ponctuation ; `:227-305` B. symboles (arobase, slash, tiret bas, hashtag…) ; `:306-350` C. anglais (open/close parenthesis, quote, …) ; `:351-537` espagnol (« punto y aparte » avant « punto », « guion bajo » avant « guion », guillemets collés `:399`, `EsBare` `:497-498`, « punto es » `:513`).
  - **Quirk** : `Langs::Both` (17) = signes aux motifs FRANÇAIS (« ouvrez la parenthèse », « guillemets », « crochet »…) actifs en dictée fr, en ET multi, inactifs en es seule ; ce n'est pas « mots communs aux deux langues ».
- `:10-21` `Kind` {Opening, Closing, Line, Glued, Spaced, Suffix} · 6 variantes · **CODE** (mécanique d'espacement, indépendante de la langue)
- `:556-573` `NUMBER_WORDS` : 13 nombres français (un…douze) → entier · **DONNÉE** (« point deux » → « 2. ») · fixtures spoken_signs
- `:605-634` `LONE_LINE`, `LONE_LINE_BEFORE_LIST`, `list_start()` · regex de « à la ligne » dit seul (littéraux `[àa] la ligne`, `tiret|puce|numéro suivant|point N`) · **CODE** (modèles de regex avec trous ; les mots peuvent venir d'un pack, la grammaire non)
- `:709-730` `BULLET_ITEM` (`tiret|puce`), `MISHEARD_BULLET` (`tirer|tirez|tirée|tiré|pus|+`), `NUMBERED_ITEM` (`point N` / `point un,`), `NEXT_ITEM` (`numéro suivant`), `ANY_LIST_WORD`, `NUMBERED_LINE` · 6 regex · **CODE** (listes françaises ; mots = DONNÉE, structure = CODE)
- `:736-785` `list_items` · fonction de listes à puces/numérotées françaises · **CODE**
- `:791-815` `GUION_ITEM`, `GUION_NOUN_FOLLOWERS` (11 mots : de, del, para, que, es, era, fue, está, esta, estaba, y), `spanish_list_items` · liste espagnole « guion » · **CODE** + 11 **DONNÉE**
- `:838-849` `DESCRIBING_WORDS` (82 mots fr + anglais « i, you, the… ») · mots qui montrent qu'on parle du signe (« je ferme la parenthèse ») · **DONNÉE**
- `:851-856` `DESCRIBING_WORDS_ES` (24) · **DONNÉE**
- `:858-867` `Words{describing, keeps}`, `WORDS_FR`/`WORDS_ES`/`WORDS_ES_BARE` · `keeps` = regex de mots qui gardent la virgule de Whisper : fr 12 (mais, puis, et, donc, car…), es 18 (pero, y, e, o…) · **DONNÉE** (mais en regex) ; le choix du jeu par `sign.langs` est dans `apply_for` `:624-630` · **CODE**
- `:871-931` `replace_with` (moteur d'espacement/ponctuation autour des signes) ; `:933-945` `describes` ; `:947-975` `tidy` (majuscule en début de ligne) · **CODE** (la majuscule initiale suppose un alphabet à casse)
- `:677-684` `DROPPED_AT` · retrouve « jean.gmail.com » → « jean@gmail.com » (gmail, googlemail, hotmail, icloud ; com, fr, net) · **DONNÉE** (liste de domaines) dans une regex
- `:819-835` `kind_of(written)` · reconnaît ponctuation/ouvrants `([{«“` et fermants `.,;:!?…)]}»”` pour les corrections du dictionnaire · **CODE** (ensemble de signes latins + « « »)
- Lien dictionnaire : `crates/core/src/dictionary.rs:75` `apply` = `apply_for(…, Active::FR)` ; `controller.rs:1485` passe `Active::of`.
- API : `crates/cli/src/web/mod.rs:295-308` `api/signs` convertit `Langs`→`"fr"|"en"|"es"|"both"` pour `Dictionary.svelte:23-27`.

### 3.3 Commandes vocales — `crates/core/src/commands.rs` (1537 l.), `mail.rs`, `web_search.rs`, `snippet.rs`, `voice_app.rs`, `import_commands.rs`
- `commands.rs:406-545` `builtin()` · 6 commandes à phrases par défaut en 3 langues : `format.gras`, `format.italique`, `format.souligne`, `entourer.parentheses`, `entourer.guillemets`, `entourer.crochets`, `entourer.accolades`, `dictionnaire.ajouter` (8 fiches ; fr 7+7+10+6+6+6+6+7 ≈ 55 phrases, en ≈ 4+4+4+5+6+6+6+6 ≈ 41, es ≈ 4+4+5+4+4+4+4+7 ≈ 36) · champs `phrases_fr/phrases_en/phrases_es: Vec<String>` · **DONNÉE** (mais 3 champs fixes dans `CommandDef` :74-84) · `commands.rs` tests (`commands_001…`, `~887-1537`), `fixtures/espagnol.json` (6 `recognize_command`), `crates/core/tests/import_commands.rs`
- `commands.rs:553-596` `words`/`fold_char`/`normalize` · repliement : minuscules, accents (à â ä á ã å→a, ç, é è ê ë, î ï í ì, ñ→n, ô ö ó ò õ, ù û ü ú, ÿ ý, œ→oe, æ→ae, ß→ss) · **CODE** (alphabet latin occidental ; `word_guard.rs:16-30` et `rewrite.rs content_words` en ont chacun une copie plus courte) · tests `commands_002`
- `commands.rs:16` `MIN_WORDS = 2`, `:703` `INSTRUCTION_MAX_WORDS = 25` (mots, pas de langue) · **PARAMÈTRE**
- `commands.rs:630-680` `recognize` (boucle sur `catalogues(language)`) · **CODE** (générique par catalogue)
- `commands.rs:811-831` `search_without_target` · utilise `SEARCH_LEADS` (fr, en) + `SEARCH_LEAD_ES` si catalogue Es · **CODE** (cas particulier es codé à part)
- `web_search.rs:214-278` `SITES` : 4 sites (Google, YouTube, Wikipédia, DuckDuckGo) × (phrases fr 2-4, en 2-4, es 2-4 ; modèle d'URL fr/en/es : Wikipédia `fr.|en.|es.wikipedia.org`) · `struct Site{fr,en,es,phrases_fr,phrases_en,phrases_es}` · ≈ 34 phrases + 12 URL · **DONNÉE** · tests `web_search.rs:420-500`, `commands_516`
- `web_search.rs:280-283` `SEARCH_LEADS: ["nouvelle recherche","new search"]`, `SEARCH_LEAD_ES = "nueva busqueda"` (sans accent, normalisé) · **DONNÉE**
- `web_search.rs:293-310` `defs()` : sites perso → mêmes phrases dans les 3 langues (`phrases_fr: w.phrases.clone()`…) · **PARAMÈTRE** (les phrases de la personne valent pour toutes les langues)
- `mail.rs:13-22` `PHRASES_FR` 5, `PHRASES_EN` 3, `PHRASES_ES` 4 ; `SUBJECT_LEADS` 4 (« objet, sujet, subject, asunto ») · **DONNÉE** · tests `mail.rs:75+`
- `snippet.rs:81-83`, `voice_app.rs:83-85` · phrases de la personne copiées dans les 3 langues · **PARAMÈTRE** · tests internes (langue `Multi`)
- `import_commands.rs:131` · `[Lang::Fr, Lang::En, Lang::Es]` : une phrase importée doit être libre dans les 3 langues · **CODE** (liste des langues en dur) · `tests/import_commands.rs`
- `crates/cli/src/web/mod.rs:1780-1830` `commands_view` (envoie `fr/en/es` + `fr_default/en_default/es_default`), `validate_command_phrase` (`lang` : "en"→En, "es"→Es, sinon Fr ; sans `lang` valide dans les 3) · **CODE** (3 langues en dur)
- UI : `components/commands/BuiltinCommands.svelte:12,26,40-42` (`Lang='fr'|'en'|'es'`, champs `c.fr/c.en/c.es`) ; `CustomCommands/SnippetCommands/SiteCommands/AppCommands.svelte` envoient `lang: i18n.lang` · **CODE**

### 3.4 Typographie et espacement
- `crates/core/src/typography.rs:1-25` · `french_typography` : NBSP avant `? ! ;` et `:` ; heures `19h`→`19 h`, `19h30`→`19 h 30` ; 4 regex (`BEFORE_SIGN`, `BEFORE_COLON`, `HOUR_MINUTES`, `HOUR`) · 25 l. · **CODE** (règle propre au français ; la lettre « h » des heures aussi) · `fixtures/typography.json` (12 cas), `espagnol.json` (invariant « pas de typographie en es »)
  - Appliquée seulement quand `language == Fr` (voir 3.1). En `en`, `es`, `multi` : aucune retouche (l'espagnol et l'anglais n'ont pas de règle ; `¿ ¡` viennent du modèle ou de Whisper).
- `crates/core/src/spacing.rs:1-76` · `for_paste` : une espace après chaque dictée collée (sauf fin d'espace/saut ou remplacement de sélection) · **PARAMÈTRE** (aucune dépendance de langue ; une langue sans espaces — chinois — la voudrait coupée) · tests internes 9
- `crates/core/src/inline.rs:8-47` · `OPENERS = "«“\"'‘(¿¡ …"` ; `inside_a_sentence` : retire point final, minuscule initiale (sauf sigle/dico) · **CODE** (suppose majuscules) + 1 **DONNÉE** (ouvrants, déjà fr/es) · tests internes ; pas de cas `fixtures`
- `crates/core/src/cleaner.rs:406-452` `strip` · retire balises `<dictée>`/`<dictado>` (`DICTATION_TAGS` regex), gras Markdown, bloc de code, note finale ; guillemets englobants `" "`, `« »`, `“ ”` · **CODE** (ensemble de guillemets) · `fixtures/cleanup_guard.json` (cleaner_strip), `espagnol.json` (1)
- `cleaner.rs:396-404` `is_note` · notes du modèle : `(note`, `(remarque`, `note :`, `remarque :` (fr seulement ; pas de « nota » es) · **DONNÉE** (4 motifs) · cleanup_guard
- `cleaner.rs:244-262` `keeps_signs` · compte `( ) [ ]`, `« » " “ ” „`, `\n` · **CODE** (ensemble de guillemets de toutes langues)

### 3.5 Hésitations, mots de remplissage, reprises (plusieurs listes, partiellement dupliquées)
- `crates/core/src/text.rs:69` `HESITATION` regex `euh heu hum mh bah ben hein pff` ; `:71` `HESITATION_ES` `eh em mmm hm` · 2 regex · **DONNÉE** (en regex) · `fixtures/already_clean.json` (37), `espagnol.json` (4 `looks_clean_lang`)
- `text.rs:115-132` `REPRISES` (16 formules fr : « non pardon », « ou plutôt », « je me reprends », « bon ben », « , tu vois »…) ; **pas d'équivalent es/en** (ignorées si `spanish`, `:134`) · **DONNÉE**
- `text.rs:138-139` `DOUBLED` (6 fr : oui non si très nous vous) / `DOUBLED_ES` (4 : sí no muy nos) · mots qui peuvent légitimement se répéter · **DONNÉE**
- `text.rs:140-149` « enfin » traité comme hésitation (fr) · **CODE** (mot en dur dans la condition `w == "enfin"`)
- `text.rs:161` `FILLERS` (6 : euh heu hum bah ben bon) et `:164-196` `NUMBER_WORDS` (31 nombres/heures fr) pour `significant_words` · **DONNÉE** ; **utilisés quelle que soit la langue** (aucun jeu es/en) · `overlap` dans `cleaner::accepts_in`
- `cleaner.rs:142-143` `FILLERS` (5 fr) / `FILLERS_ES` (6) pour `loses_words_in_short` · **DONNÉE**
- `cleaner.rs:378-379` `SKIPPED` (11 fr : euh heu hum bah ben bon alors ah eh oh donc) / `SKIPPED_ES` (5) pour `leading_words_in` ; `:385` « ouais »→« oui » en dur · **DONNÉE** + 1 **CODE**
- `word_guard.rs:50` `HESITATIONS` (5 : euh heu hum hmm mmh) · **DONNÉE**
- `crates/pipeline` : « Whisper n'écrit parfois aucune ponctuation » (`spoken_signs.rs:598`) · —
- Consigne au modèle : voir §4.1 (liste des hésitations dans `SYSTEM_REMOVE_SUFFIX` : fr « euh, heu, hum, bah, ben, bon ben, enfin bon, tu vois », es « eh, em, mmm, este, pues, o sea, bueno pues, ¿sabes? »).

### 3.6 Filtre des hallucinations de Whisper
- `crates/core/src/text.rs:17-57` `known_hallucination` · `EXACT` (14 : fr « merci d'avoir regardé »(×2), « sous-titrage st' 501 », « musique » ; en « thank(s) you for watching », « (www.)sign.org » ; es « gracias por ver (el video/vídeo) », « música », « suscríbete (al canal) ») + `FRAGMENTS` (5 : amara.org, « sous-titres réalisés par », « sous-titrage société radio-canada », « subtítulos realizados por », « subtítulos por la comunidad ») ; fragments seulement si ≤ 8 mots · listes mélangeant toutes langues, appliquées quelle que soit la langue dictée (Whisper seulement : `controller.rs:1453`) · 19 entrées · **DONNÉE** · `fixtures/whisper_hallucinations.json` (5), `espagnol.json` (3 `known_hallucination`)
- `text.rs:75-82` `SPELLED_CODE` / `join_spelled_code` (« 0,926FA6 » → « 0926FA6 ») · virgule décimale française · **CODE** léger · `tests/text_scriibe.rs`
- `crates/engines/src/whisper.rs:518+` `strip_prompt_echo` (recopie de l'amorce du dictionnaire) · **CODE** (agnostique)

---------------------------------------------------------------------------------------------------------------------------------
## 4. MISE AU PROPRE (consignes au modèle, garde-fous, banc)

### 4.1 Consignes (prompts)
- `crates/core/src/prompt_text.rs` (76 l.) · consigne FRANÇAISE de Scribe : 22 constantes `SYSTEM_*`, `VOCABULARY_*`, `FAITHFUL_LINE`, `WRAP_*` ; 8 constantes `TRANSLATION_*` ; `FAITHFUL_EXAMPLES` (6 paires dictée→texte), `STYLE_EXAMPLES` (3 paires), `TRANSLATION_EXAMPLES` (7 dictées) · ≈ 40 constantes · **DONNÉE** · **empreinte `4ed86f0c1c154918`** (`cleaner.rs:705` `built_in_prompts_fingerprint`, 8 modes de Scribe, Apaisé exclu, dictée « dictée témoin » ; figée par `fixtures/prompts.json` prompts-001, `tests/espagnol.rs:26`, `rewrite.rs:479`, `docs/TESTS.md:12`) ; invariants `prompts-002…019` cités par `crates/core/tests/prompts.rs` (22 fonctions)
  - Gabarit : `WRAP_TEMPLATE` utilise `\(dictation)`/`\(how)` (syntaxe Swift) ; balises `<dictée>…</dictée>` fr.
- `crates/core/src/prompt_text_es.rs` (96 l.) · consigne ESPAGNOLE (`_ES`, texte exact de `docs/CADRAGE_ESPAGNOL.md` § 2) : 27 constantes de consigne + `GENDER_MASCULINE_ES/FEMININE_ES`, 6 `STYLE_*_ES` (formal, wellness, tech, letter, sales, calm), `FAITHFUL_EXAMPLES_ES` (6), `STYLE_EXAMPLES_ES` (3), `CALM_EXAMPLES_ES` (3) ; gabarit `{dictation}`/`{how}` ; balises `<dictado>` · **DONNÉE** · **empreinte `803836907f9c19e9`** (`cleaner.rs:721` `built_in_prompts_fingerprint_es`, dictée « dictado de prueba ») : `fixtures/espagnol.json` espagnol-001, `tests/espagnol.rs:19` ; `system_prompt_es` ×3 dans `espagnol.json`
- `crates/core/src/cleaner.rs:480-526` `system_prompt_in` (fr) et `:528-565` `system_prompt_es` · **deux fonctions jumelles** qui assemblent les lignes dans le même ordre ; `:567-575` `wrap` ; `:595-628` `messages_in` (branches `spanish` pour exemples fidèles/style/Apaisé) · **CODE** (assemblage dupliqué par langue ; à unifier en « assemble(pack) » pour que `_ES` soit un pack)
  - Détails de variation à porter dans un pack : « seulement »/« solo » (`SYSTEM_REMOVE_ONLY_ES`), vouvoiement/tutoiement (`vouvoie`), ligne de genre (`modes.rs:72-90` `Gender::prompt_line`/`prompt_line_es`), ligne de style (`"- Style : …"`/`"- Estilo: …"` ; en fr `"- Consigne en plus : "`), vocabulaire (`VOCABULARY_*`), exemples du mode Apaisé remplacés par `CALM_EXAMPLES_ES` après détection par égalité (`cleaner.rs:577-586` `is_calm_examples`).
- `crates/core/src/modes.rs:192-217` `style()` / `style_es()` : phrase de style des 6 modes (fr dans modes.rs ; es dans prompt_text_es.rs) ; `cleaner.rs:486-488` `spanish_style` remplace la phrase livrée par sa version es **par égalité de texte** (une phrase modifiée par la personne reste telle quelle) · **DONNÉE** + 1 **CODE** (recherche par égalité)
- `modes.rs:238-247` · exemples du mode Apaisé (3 paires en français, en dur dans `profile()`) ; `cleaner.rs:653` `translation_examples` · **DONNÉE**
- `modes.rs:140-185` `label()`, `label_en()`, `summary()` : voir §1.
- `crates/core/src/translation.rs:66-110` `examples(self)` : les 7 exemples traduits dans chacune des 5 langues cibles (35 phrases) · **DONNÉE** · tests prompts.rs
- `rewrite.rs:91-122` (réécriture de la sélection sous la touche de commande) · `SYSTEM` (consigne française de 9 lignes), `REMINDER`, `EXAMPLES` (3 triplets texte/consigne/réponse), balises `<texte>/<consigne>` (`TEMPLATE_TAG :124`) · **DONNÉE** (français SEUL, aucune variante es/en) · `rewrite.rs` tests ; **hors empreinte** (`rewrite.rs:5`, :479)
- `rewrite.rs:214-230` `OPENERS` (14 : voici, voilà, certainement, d'accord, absolument, entendu, ok, okay, sure, certainly, here's, texte réécrit/corrigé, version corrigée) + `TWO_WORD_OPENERS` (bien sûr, here is, of course, avec plaisir) · **DONNÉE** (fr/en mélangés)
- `rewrite.rs:314-318` `is_translation` : mots-clés fr/en/es dans la consigne (« tradu », « translat », « anglais », « english », « espagnol », « allemand », « italien », « portugais », « langue ») · **DONNÉE**
- `rewrite.rs:205-211` `URL/EMAIL/DOMAIN` (TLD en dur : com net org fr io co be ch ca de uk eu info biz app dev xyz me ly gl link site online ru cn tk top) · **DONNÉE** (agnostique de langue)
- `rewrite.rs:320-330` `content_words` : repli des accents fr (copie) · **CODE**

### 4.2 Garde-fous de la mise au propre — `cleaner.rs`, `text.rs`, `word_guard.rs`
- `cleaner.rs:35-37` `REWRITE_REJECTED = "Reformulation écartée"`, `TRANSLATION_REJECTED = "Traduction écartée"` · chaînes **utilisées comme valeur de comparaison** (`controller.rs`, `services.rs`) et affichées → à ne PAS traduire par pack · **CODE** (identifiants déguisés en texte)
- `cleaner.rs:40-45` seuils `SIMPLE_MIN_WORDS 8`, `SIMPLE_KEPT_LONG 0.75`, `LITERAL_MIN_WORDS 5`, `LITERAL_KEPT 0.9`, `SHORT_DICTATION_WORDS 6` · **PARAMÈTRE** (par langue éventuelle)
- `cleaner.rs:47-67` `DICTATED_SIGN_WORDS` (14 fr/en : ouvrez ouvre ouvrir fermez ferme fermer parenthèse(s) guillemet(s) deux points point bullet) et `:88-140` `DICTATED_SIGN_WORDS_ES` (≈ 28) · mots de signes ignorés dans la part de mots gardés · **DONNÉE** (devrait se déduire de `spoken_signs::ALL`) · `fixtures/cleanup_guard.json`, `espagnol.json` (4 `cleaner_accepts_lang`)
- `cleaner.rs:169-241` `accepts_in` · `openers` fr (oui non voici bien certainement certes d'accord) / es (sí no claro aquí vale perfecto entendido) (`:204-209`) ; « question reste question » (`?`) · **DONNÉE** (listes) + **CODE** (`?` ; l'espagnol `¿` via `leading_words_in`)
- `cleaner.rs:264-370` `accepts_translation_from` : `REPLIES` (12 : yes sure certainly here's sí claro ja natürlich sì ecco certo sim) `:295`, `AGREEING` (26 mots FRANÇAIS de la dictée qui autorisent une réponse : oui voici voilà … ça) `:296-323`, `MAIL` (25 ouvertures de courriel dans les 6 langues : dear hi hello hola estimado querido asunto hallo liebe betreff ciao gentile caro oggetto olá oi prezado assunto…) `:329`, `GREETING` (13 fr : salut bonjour bonsoir coucou cher chère chers madame monsieur objet hello hi hey) `:333` · **DONNÉE** ; la dictée source est supposée FRANÇAISE (listes `AGREEING`/`GREETING` fr seulement, `source==Es` seulement dans le test lingua) · **PARAMÈTRE/CODE** · `fixtures/translation_guard.json` (21), `tests/prompts.rs:190` (LinguaGuesser)
- `cleaner.rs:340-366` · « resté en français » : `guesser.odds(sample, cible).french` ; si source es : « resté en espagnol » (`odds` es vs cible) · branche `source == Es` codée à part · **CODE** (devient « resté dans la langue source » pour toute langue)
- `cleaner.rs:736-740` `skips_cleanup` → `text.rs:85-157` `looks_clean_in` (déjà propre) · es : `¿`/`¡` exigés, hésitations `HESITATION_ES`, `DOUBLED_ES`, début de phrase mal découpé `BADLY_SPLIT_ES`, questions finies par un point `ASKS_WITH_PERIOD_ES` (qué cómo cuándo dónde por qué cuál puedes podrías me puedes) ; fr : `BADLY_SPLIT`, `ASKS_WITH_PERIOD` (est-ce qu, qu'est-ce qu, pourquoi, combien, tu peux, peux-tu, pourrais-tu, tu pourrais, vous pouvez, pouvez-vous) · **DONNÉE** (listes) + **CODE** (branches `spanish`) · `fixtures/already_clean.json` (37), `espagnol.json`
- `word_guard.rs` (404 l.) · contrôle mot à mot du mode Simple : `HESITATIONS` (5), `SIGNS` (27 mots de signes fr), `FAMILIES` (23 familles de formes : être/avoir/aller/pouvoir…, articles le/la/les/l, un/une, ce/cet/cette, mon/ma/mes…), `NUMBER_WORDS` (39 : zero…milliards, heure(s), euro(s), pour, demi, quart, moins, h), `stems` (suffixes `ees ee es ent e s x`), `fold` (accents fr) · **CODE** (logique d'accord et de nombres français) + **DONNÉE** (listes) ; **coupé en es** (`services.rs:424`) mais **actif en en et multi** avec des listes françaises · `tests/simple_fidelity_scriibe.rs`, tests internes
- `cleaner.rs:142-162` `loses_words_in_short` · `tests/short_dictation_guard.rs`
- Message de repli : `controller.rs` utilise `e.message == cleaner::REWRITE_REJECTED`.

### 4.3 Banc, essais, phrases types
- `crates/core/data/bench_phrases.json` (17 phrases fr, catégories : Propre, Question, Hésitations, Reprise, Reprise courte, Signes dictés, Dictionnaire, Nombres, Longue, Oral familier, Répétition, Question à plat, Question sans inversion, Propre longue, Hésitation en tête, Reprise d'une traite, Reprise courte d'une traite ; chacune avec `expect` + `checks` {kind, label, forms}) · **DONNÉE** · `fixtures/bench_checks.json` (34 cas), `bench.rs` tests
- `crates/core/data/bench_phrases_en.json` (17 phrases en, mêmes catégories ; « signes dictés » remplacés par noms propres) · **DONNÉE** · `bench.rs` tests (`:120-129`)
- `bench.rs:69-81` · `include_str!` des deux JSON ; `phrases_for` : `En`→en, **tout le reste y compris `es` → fr** · **CODE** (pas de banc es) · docs/CADRAGE_ESPAGNOL D13
- `crates/core/data/clean_samples.json` (12 phrases fr), `clean_samples_en.json` (12 en) · phrases types de l'essai des modes · **DONNÉE** · `clean_test.rs:78-154` tests
- `clean_test.rs` `CALM_SAMPLES_FR` (5) / `CALM_SAMPLES_EN` (5) · phrases tendues de l'essai d'Apaisé · **DONNÉE** (en dur dans le .rs)
- `clean_test.rs:68-110` `checks_for_sample_in` · contrôles des essais n°0-3,5,7,9,16 (« question »), 10 (reprise : « onze heures gardé / dix heures retiré / « non pardon » retiré » ; en : « eleven kept / ten removed / “no sorry” removed »), 11 (« tu vois » retiré, « annexes » gardées ; en : « you know », « appendices ») · deux blocs fr/en avec `forms` · **DONNÉE** (dans du code)
- `crates/cli/src/web/mod.rs:825-831` `phrases(language)`, `:369,376` `api/phrases`, essai → `sample_list` ; `web/trial.rs:21-111` · aiguillage par `settings.language` · **CODE** ; `ui/src/tabs/Bench.svelte:119-137`, `components/TrialBench.svelte`, `ModeTrial.svelte` affichent les phrases reçues (en fr/en), libellés des contrôles traduits via en-server.ts:348-422 (catégories du banc `:348`, « ce qu'on attend » `:366`, contrôles `:391`) · **DONNÉE**
- `crates/core/src/bench.rs:86-93` `fold`/`contains` (comparaison de formes ; minuscules, apostrophes, ponctuation) · **CODE** (agnostique)
- `crates/core/src/bench_archive.rs` (532 l.) · archives de passages ; contient des étiquettes françaises (≈) · —

---------------------------------------------------------------------------------------------------------------------------------
## 5. TRADUCTION (à la volée, touche + Maj)

- `crates/core/src/translation.rs:7-17` enum `TranslationLanguage` (En Es De It Pt), `ALL` · **DONNÉE** (liste des cibles) mais **CODE** (enum Rust + match partout) · tests prompts.rs
- `translation.rs:20-58` · `label` (« Anglais »…« Portugais (Brésil) »), `name_en` (English…), `name` (anglais…), `prompt_name` (« portugais du Brésil » si Pt, sinon `name`) · 4 matchs × 5 · **DONNÉE**
- `translation.rs:66-110` · `examples()` : 7 exemples × 5 langues cibles · **DONNÉE**
- `cleaner.rs:654-688` `wrap_for_translation`, `translation_messages`, `translation_prompt` · consigne de traduction FRANÇAISE (8 lignes `TRANSLATION_*`), gabarit « Traduis cette dictée en \(language.promptName), proprement… », exemples = les 7 dictées FRANÇAISES (`TRANSLATION_EXAMPLES`) + traductions de la cible · **DONNÉE** + **CODE** (aucune version « source es » : la dictée espagnole est traduite avec la consigne française, D6) · **hors empreinte `4ed86f0c…`** (modes uniquement) ; tests `tests/prompts.rs`
- `cleaner.rs:264-370` · garde-fou de traduction (voir 4.2) · `fixtures/translation_guard.json` 21 cas
- `crates/core/src/lang.rs:1-73` · `LanguageGuesser` (trait), `NoGuesser`, `LinguaGuesser` (feature `language-detection`, défaut activé) : `Language::{French, English, German, Spanish, Italian, Portuguese}` ; `language(target)` : match 5 bras TranslationLanguage→lingua · **CODE** (ajouter une langue = ajouter la feature `lingua` + un bras ; `crates/core/Cargo.toml:21` liste les 6 langues) · utilisé par `services.rs:463` (`self.guesser`), tests `fixtures.rs:12`, `prompts.rs:6,190`, `espagnol.rs:11,63`
- `crates/pipeline/src/controller.rs:63,1496-1531,1676,1750` · `Intent::Translation(TranslationLanguage)`, repli « Traduction écartée — collé en français », « Collé en français, sans traduction ({e}) », journal « traduction {nom} » via `name()` · **DONNÉE** (messages fr) · tests `crates/pipeline/tests/dictation.rs` (3029 l.)
- `controller.rs:799` `indicator.set_translation(name())` ; `overlay.rs:36-241` ; `web/data.rs:52` (historique : `"translation": t.name()`) · le NOM FRANÇAIS de la langue circule comme valeur de donnée (`"anglais"`) puis est traduit côté page par la clé fr (en-server.ts:204) · **CODE** (identifiant = texte français)
- UI : `Settings.svelte:36-38` (liste), `api.ts:172`, `History.svelte` (affiche `translation`), menu `tray_source.rs:94,119`.
- Aucune langue d'interface n'influence la traduction ; la langue SOURCE (dictée) n'influe que sur `accepts_translation_from` (Es) .

---------------------------------------------------------------------------------------------------------------------------------
## 6. SYSTÈMES (assistant, messages Rust, plate-formes)

- `crates/cli/src/assistant.rs:155-162` `first_launch_language(system)` · voir 3.1 · tests `assistant.rs:270-297`
- `crates/cli/src/assistant.rs` (355 l., ≈16 l. de chaînes fr) · textes de l'assistant de premier lancement, traduits via en-server.ts:177-199 · **DONNÉE**
- `crates/platform/src/locale.rs:1-34` `system_language()` · lecture OS (voir §0) · **CODE** (par système)
- `crates/platform/src/apple.rs` `parse_locale` (AppleLocale → « fr_FR ») · **CODE**
- `crates/platform/src/storage.rs:950-1175` · tests de lecture de `language` · —
- `crates/platform/src/ui_state.rs:103,149` · filtre `uiLanguage ∈ {fr,en,auto}` · **CODE** (liste des langues d'interface)
- Messages d'erreur / pastille / journal en Rust, en FRANÇAIS, **sans clé ni identifiant** :
  - Volume (chaînes contenant des accents, hors lignes de test, par fichier) : `pipeline/controller.rs` 117 · `cli/commands.rs` 68 (diagnostics en ligne de commande) · `cli/web/update.rs` 46 · `cli/web/downloads.rs` 42 · `platform/uninstall.rs` 28 · `platform/keys.rs` 28 · `platform/migration.rs` 23 · `platform/linux/wayland.rs` 21 · `engines/engine_update.rs` 20 · `core/profile_file.rs` 24 · `core/rewrite.rs` 20 · `cli/assistant.rs` 16 · `engines/trial.rs` 15 · `engines/services.rs` 14 · `engines/llama.rs` 12 · `core/import.rs` 13 · `platform/snapshots.rs` 12 · `cli/web/manifest.rs` 11 · `engines/server.rs` 10 · `cli/web/backup.rs` 10 … ≈ 900 lignes au total hors tests (≈ 2 000 avec les tests, tous crates).
  - Deux sortes : (a) texte affiché à la personne (pastille, `ServiceError`, `Result<_, String>` renvoyé à la page, `json!({"error": …})`) → doit être traduit ; (b) ligne de JOURNAL (`log.write("dictée: appui — …")`, ≈ 60 dans controller.rs) → reste en français par règle (docs/I18N.md : « Le journal, le rapport et la documentation restent en français »).
  - Couplage : en-server.ts contient ces textes (409 entrées) ; `translate()` cherche d'abord la chaîne exacte, puis le MODÈLE `{valeur}` (`fromTemplate`) ; toute reformulation d'un message Rust casse la traduction en silence (retombe en français) — le test `i18n.test.ts` ne voit PAS le Rust (pas d'orphelin contrôlé pour en-server : « pas de contrôle d'orphelins », en-tête du fichier).
  - Exemples : `controller.rs:912` `"Aucun son capté — vérifie le micro ({name})"`, `:994` `"Commande désactivée"`, `:998` `"Rien à chercher"`, `:1056-1067` messages de reformulation, `:1081` `"Reformulation copiée : l'application a changé, à coller avec {PASTE_SHORTCUT}"`.
  - Constantes de repli utilisées comme CLÉS : `cleaner::REWRITE_REJECTED`, `TRANSLATION_REJECTED` ; `translation_failure = Some("écartée"/"échouée")` (`controller.rs:1507`), `cleanup_time = "sautée"` : des **états** codés par un mot français dans le journal/l'historique.
- `crates/platform/src/windows/tray.rs` (flag `english` :93,175,239), `cli/mac_tray.rs:35-43` · propagent `view.english` · **CODE**

---------------------------------------------------------------------------------------------------------------------------------
## 7. TESTS ET EMPREINTES QUI VERROUILLENT LES LANGUES (ce qu'un pack de langue doit continuer à satisfaire)

| Verrou | Où | Ce qu'il fige |
|---|---|---|
| Empreinte FR `4ed86f0c1c154918` | `cleaner.rs:705`, `fixtures/prompts.json` (prompts-001, 19 cas), `tests/prompts.rs` (22 fn), `tests/espagnol.rs:26`, `rewrite.rs:479`, `docs/TESTS.md` | les messages exacts (système + exemples + gabarit) des 8 modes de Scribe, fr, « dictée témoin » ; **ne couvre PAS** Apaisé, la traduction, la réécriture de sélection |
| Empreinte ES `803836907f9c19e9` | `cleaner.rs:721`, `fixtures/espagnol.json` espagnol-001, `tests/espagnol.rs:19` | idem en espagnol (« dictado de prueba ») |
| `fixtures/spoken_signs.json` (100) | `crates/core/tests/fixtures.rs` | signes fr/en, listes, « à la ligne », dictionnaire |
| `fixtures/espagnol.json` (61 cas, id jusqu'à 137) | idem + `tests/espagnol.rs` (343 l., 21 fn) | 27 signes es, 11 invariants, 6 commandes, 4 garde-fous, 4 « déjà propre », 3 prompts, 3 hallucinations… ; `tools/verifier_litteraux.py` le saute (hors Scribe) |
| `fixtures/typography.json` (12), `whisper_hallucinations.json` (5), `cleanup_guard.json` (24), `translation_guard.json` (21), `already_clean.json` (37), `bench_checks.json` (34), `settings.json` (34), `ui_logic.json` (14) | `fixtures.rs` (597 l.) | comportement de Scribe en français ; « un cas de fixtures ne se modifie jamais » (CLAUDE.md) |
| `crates/core/tests/{simple_fidelity_scriibe,short_dictation_guard,text_scriibe,spoken_signs_scriibe,phrases_gender,speaker_gender,settings_scriibe,import_commands,…}.rs` | tests écrits à la main | garde-fous, genre, signes ajoutés par Scriibe |
| `crates/pipeline/tests/dictation.rs` (3029 l.) | scénarios complets | messages français de la pastille, repli de traduction, typographie seulement en `Fr` |
| `ui/src/lib/i18n.test.ts` | vitest | toute clé `t('…')` traduite ; pas d'orpheline dans `en.ts` ; mêmes `{valeurs}` ; Aide en/fr de même structure ; tutoiement (aucun « vous/votre/vos ») |
| `format.test.ts`, `typing.test.ts`, `helpsearch.test.ts`, `textes.test.ts` | vitest | séparateurs fr/en, textes de frappe, repli des accents |
| `tray_source.rs:240-372` (≈14), `assistant.rs:270-297`, `keys.rs:1022-1033`, `web/mod.rs:1850-2036` | cargo | menu fr/en, langue de premier lancement, noms de touches, validation de phrases par langue |
| Règle CLAUDE.md | — | « Pas de logique de texte sans cas de référence » ; « le prompt envoyé au modèle doit rester identique jusqu'à la dictée » (mémoire du serveur) → un pack ne doit rien rendre variable AVANT la dictée |

Zones SANS aucun verrou de langue : consigne de réécriture de sélection (`rewrite.rs`), consigne et exemples de traduction (hors empreinte), mots de signes ignorés (`DICTATED_SIGN_WORDS_*`), menu de l'icône en anglais (sauf tests tray), `format.ts` es, Aide, `typing-texts`.

---------------------------------------------------------------------------------------------------------------------------------
## 8. SYNTHÈSE CHIFFRÉE (à ≈ près)

- Données de signes : 89 signes (16 fr, 23 en, 32 es, 17 communs, 1 es-sans-mot) ; 82 + 24 mots descriptifs ; 13 nombres ; 11 mots « guion » ; listes de regex `keeps` fr 12 / es 18.
- Commandes : 8 commandes intégrées × 3 langues ≈ 132 phrases ; 4 sites × 3 langues ≈ 34 phrases + 12 URL ; mail 5+3+4 ; pivots 12+14+12 ; guillemets 3 paires ; 3 amorces de recherche.
- Consignes : fr ≈ 40 constantes (prompt_text.rs) ; es ≈ 45 constantes (prompt_text_es.rs) ; traduction fr 8 lignes + 7 exemples × 5 cibles ; réécriture de sélection 9 lignes + 3 exemples.
- Mise au propre : ≈ 20 listes de mots (hésitations, reprises, ouvertures de réponse, mots de signes, familles d'accords, nombres) réparties dans text.rs, cleaner.rs, word_guard.rs, rewrite.rs, avec 4 copies différentes du repli d'accents (`commands.rs:572`, `word_guard.rs:16`, `rewrite.rs:320`, `helpsearch.ts:5`).
- Hésitations/hallucinations : 19 phrases de hallucination, 4 jeux d'hésitations fr + 2 es.
- Interface : ≈ 780 `t()` ; en.ts ≈ 1036 clés ; en-server.ts ≈ 409 clés ; Aide 478 + 495 l. ; README 62/78 l. ; 12 guides d'installation.
- Données bench : 17+17 phrases du banc, 12+12 phrases types, 5+5 phrases d'Apaisé, 3+3 textes de frappe.
- Enums à étendre pour une 5e langue de dictée : `DictationLanguage` + `raw()` ; `Active`+`Langs`+`of` ; `commands::Lang`+`VoicePhrases`+`CommandDef`+`catalogues`+`effective_phrases`+`pair`+`pivot_words`+`validate_command_phrase`+`import_commands`+`commands_view`+`BuiltinCommands.svelte` ; `PromptLanguage`+2 fonctions jumelles ; `looks_clean_in`, `accepts_in`, `leading_words_in`, `loses_words_in_short` (branches `spanish`) ; `bench::phrases_for`, `clean_test::*` ; `first_launch_language` ; `Settings.svelte`/`Bench.svelte` tables ; `api.ts`.
