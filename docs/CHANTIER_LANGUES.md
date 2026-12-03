# Chantier packs de langue — note des tâches

Découpage : `decoupage-2026-12-02-packs-langue.md` (vault IA-OS). Cadrage : `docs/CADRAGE_LANGUES.md`. Un § par tâche ; le § Relais sert à la règle « Relais » du CLAUDE.md.

## Tâche 0

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 1

- **Fait** : l'interface passe en pack. `langues/{fr,en}/langue.json` ; `langues/en/interface.json` = `en.ts` + `en-server.ts` fusionnés (1 449 clés, `en` l'emporte sur les 3 doublons, comme avant) ; `en.ts` et `en-server.ts` supprimés. Rust : `crates/cli/src/langues.rs` (packs embarqués par rust-embed, repli sur l'anglais, `resolve`, `translate`) ; routes `api/langues` et `api/langues/<code>/interface` ; `UiLanguage` et `UiLang` deviennent des codes (`UiLanguage::AUTO/FR/EN`, `from_code` : `auto` ou 2-3 lettres minuscules ; `resolve(system, packs)`) ; filtre de `ui_state.rs` ouvert aux codes ; menu de l'icône : texte français = clé du pack, anglais écrit en Rust en repli. Page : `i18n.ts` (`setPack`, `resolveLanguage(choice, système, packs)`, modèles à valeur triés du plus précis au plus général), `i18n.svelte.ts` (`init` lit la liste puis le pack **avant** d'afficher, dans `boot.ts`), `Lang` = `string`, liste des langues du réglage tirée des packs. Tests : `i18n.test.ts` lit les JSON ; nouveau test « aucune traduction orpheline » (page ou texte Rust/`crates/*/data`) ; cas d'ouverture (`es`, `auto` sous `es-MX`/`de-DE`, clé absente → anglais) en vitest et en Rust. Contrôles : `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` (1 182 passés, 40 suites), `npm run check` (0 erreur), `npm test` (215), `npm run build`.
- **Pièges** : (1) 8 traductions que la recherche littérale ne retrouve pas dans le Rust, gardées dans `UNMATCHED` (`i18n.test.ts`) : 2 assemblées en Rust (`Collé — micro faible…`, `Le nom est trop long (40…)`), 6 **à trancher** (`désinstallation impossible`, `restauration impossible`, `Texte refusé`, `Adresse refusée`, deux messages « modes masqués du fichier » : probablement orphelines). (2) Les modèles à valeur de la page (`Collé en {language}`) passent maintenant avec ceux du Rust : sans tri par précision, ils masquaient `Collé en {language} — micro faible…`. (3) macOS n'a pas `\b` dans `sed` : utiliser `perl -pi`. (4) `ui/dist` doit être construit avant `cargo test` (rust-embed). (5) Pas de cas dans `fixtures/langues.json` : le format de `fixtures/` est rigide, les cas du cadrage § 9 (lot 1) sont des tests vitest et Rust. (6) Non vérifié en direct : la route et l'affichage dans une vraie fenêtre (essai à faire en tâche 2 avec le pack `es`).
- **Relais** : pour la tâche 2 : ajouter `langues/es/{langue.json,interface.json}` (clé = texte français ; une clé absente retombe sur l'anglais) ; `i18n.test.ts` ne vérifie encore que `en` : étendre aux packs de langue (valeurs `{…}` identiques, clés ⊆ celles de `en`). `format.ts` ne distingue que `fr`/`en` (nombres, Mo/MB) : `es` aurait le format français ; `Dictionary.svelte` filtre les signes sur `fr`/`en`/`both` ; l'Aide non-fr montre `HelpEn` (Aide en Markdown : lot 2). Le menu de l'icône cherche `fr → es` dans le pack : ajouter les textes du menu au pack `es` pour le traduire.

## Tâche 2

- **Fait** : pack `langues/es/` (`langue.json` « Español » ; `interface.json` : les 1 449 clés de `en` + 12 textes du menu de l'icône, soit 1 461). Traduit par 4 sous-agents Sonnet (un quart chacun), tutoiement, `{valeurs}` identiques vérifiées par script puis par test. Le choix de langue de l'interface vient de la liste des packs (Español apparaît tout seul). `UiLang::ES` ; tests : `auto` sous `es-MX` / `es_ES.UTF-8` → `es` (Rust), menu de l'icône en espagnol, `i18n.test.ts` vérifie `es` (100 % des clés de `en`, `{valeurs}`, textes propres à `es` présents dans le Rust, pas de « usted »). `cargo fmt`, `clippy`, `cargo test --workspace`, `npm check/test/build` verts.
- **Pièges** : traduction **brouillon non relue** par un locuteur natif (ROADMAP n°47 : relecture par le bêta-testeur) ; non confrontée à `prompt_text_es.rs` (greps ciblés seulement). Les agents ont gardé en français les phrases d'exemple dictées (« bon ben », « dix heures »…) comme dans l'anglais. Noms de touches : « Mayús », « Bloq Despl », « Re Pág / Av Pág », « Intro ». Vocabulaire choisi : « limpieza », « Nube » (Cloud), « píldora » (pastille), « Inicio » (Accueil), « Sereno » / « Formal » pour deux modes : à confirmer par le relecteur. Non essayé dans une vraie fenêtre (ni route, ni affichage).
- **Relais** : tâche 3 (session B, lot 2 : Aide en Markdown). L'Aide non-fr montre encore `HelpEn` ; `format.ts` donne à `es` le format français des nombres et « Mo ». Essai à faire à l'écran avant la release 0.19.0 (tâche 5).

## Tâche 3

- **Fait** : l'Aide passe en Markdown. `langues/fr/aide.md` et `langues/en/aide.md` (485 lignes chacun, 13 rubriques `## Titre {#id}`, ids de `help.ts`) obtenus par un script de conversion de `Help.svelte` / `HelpEn.svelte` (texte exact conservé : contrôle par comparaison des mots, rien de perdu) ; les deux Svelte sont supprimés. Rust : `Pack.help` (`aide.md`), `langues::help(code)` (repli : langue, puis anglais, puis français), route `api/langues/<code>/aide` → `{code, text}`. Page : `lib/aide.ts` (lecture et rendu en arbre de nœuds, **sous-ensemble maison, aucune bibliothèque, jamais de HTML du fichier**), `lib/aideLoad.ts` (lecture et cache), `tabs/HelpPage.svelte` (remplace les deux Svelte : sommaire, rubriques, recherche conservée telle quelle), `components/HelpInline.svelte` ; « À propos » reste `HelpAbout.svelte` (appelé par `::: about`, son `<h2>` retiré : le titre vient du Markdown). Syntaxe documentée dans `docs/I18N.md` (sa règle « toute modification de `Help.svelte` s'y reporte » devient « de `fr/aide.md` »). Particularités du format : `{{if mac}}…{{/if}}` (mac, linux, windows, translate, command, keys, settings, whisper/deepgram, cleanup-*, all-local ; liste = « ou », `!` = contraire) et `{{dictate}}`, `{{translate}}`, `{{command}}`, `{{keys}}`, `{{language}}`, `{{typingWPM}}` ; les variables « système » (touche de collage, icône, éditeur, note de collage…) sont écrites en clair dans chaque langue, par système ; la phrase sur la confidentialité (ex-`privacySummary`) est écrite en conditions. Bouton « Ouvrir : {label} » (nouvelle clé, en et es). Clé « À propos » retirée de `en`/`es` (devenue orpheline). Tests : nouveau `aide.test.ts` (17 : lecture, conditions, structure fr/en comparée sur Mac, Windows et Linux, ids et titres, conditions et variables connues, onglets existants, aucune adresse web, « jamais écrasé » sous Linux, traduction vide, tutoiement fr et es) ; `tabs.test.ts`, `links.test.ts` (liens du Markdown), `i18n.test.ts`, `transfer.test.ts` adaptés. `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` (1 183 passés), `npm run check` (0 erreur), `npm test` (228), `npm run build` verts.
- **Pièges** : (1) **Non vu dans une vraie fenêtre** (route, rendu, recherche, boutons « ? » : à faire à l'écran en tâche 5) ; le rendu des nœuds a seulement été contrôlé en rendu serveur (pas de blancs parasites). (2) Les libellés de touches de la page (« Ctrl droit » → `keyName`) viennent toujours de l'interface ; le texte de l'Aide anglaise garde « right Ctrl » en clair pour les touches par défaut. (3) Le français et l'anglais ne se vérifient que par la structure (pas par le sens). (4) En espagnol, `language` (nom de la langue de traduction) prend la minuscule initiale comme en français. (5) Une langue sans `aide.md` montre l'Aide anglaise (c'est le cas d'`es` jusqu'à la tâche 4). (6) Le script de conversion était dans le dossier temporaire de la session, non conservé : le Markdown est maintenant la source.
- **Relais** : fait : tâche 3 entière (commit local `9d12344`, rien de poussé ; tests et contrôles verts, voir « Fait »). En cours : rien. Prochain pas : **tâche 4** (`langues/es/aide.md` d'après `langues/fr/aide.md`) : mêmes ids `{#…}`, mêmes balises `{{if …}}` et `{{variables}}` que le français, mêmes nombres de blocs (`ui/src/lib/aide.test.ts` compare `es` dès que le fichier existe : structure sur Mac, Windows et Linux, tutoiement « tú » — pas « usted/su »), noms de boutons et d'onglets de `langues/es/interface.json`, signes et commandes espagnols de `docs/CADRAGE_ESPAGNOL.md` § 4 et 5 ; les phrases dictées des exemples restent comme dans l'anglais ; ajouter si besoin la clé « Ouvrir : {label} » (déjà faite). Pièges : (1) syntaxe du format dans `docs/I18N.md` ; (2) variables système écrites en clair par système (pas de variable à traduire) ; (3) l'Aide espagnole remplace le repli sur l'anglais : vérifier la page à l'écran en tâche 5. Contexte de cette session à la fin de la tâche 3 : 26 %.

## Tâche 4

- **Fait** : `langues/es/aide.md` écrit d'après `langues/fr/aide.md` : 487 lignes comme fr et en, mêmes 13 rubriques `{#…}`, mêmes balises `{{if …}}` et `{{variables}}`, mêmes liens `tab:`/`action:`. Tutoiement (« tú »). Libellés des onglets, groupes et cartes repris de `langues/es/interface.json` (Inicio, Dictar, Estilo de escritura, Mediciones y pruebas, « Mis modos », « Comandos integrados »…) ; ceux qui n'y ont pas de clé exacte (« Idioma del dictado », « Tecla mantenida además para traducir », « Mantener el modelo cargado »…) suivent la forme des clés voisines de l'interface. Vocabulaire fixé : mise au propre = « limpieza », pastille = « píldora », garde-fou = « salvaguarda », passage = « pasada », journal = « registro ». Signes et commandes espagnols tels que livrés (cadrage § 4 et 5) : exemple « El precio abre paréntesis… », liste des signes, « guion », phrases de gras, italique, souligné, entourer, ajouter au dictionnaire, nouveau mail, recherches ; les exemples dictés du français et de la traduction restent comme dans l'anglais (phrases françaises). Tests : `aide.test.ts` (17) passe avec `es` ; `npm test` 228, `npm run check` 0 erreur, `cargo test --workspace` verts.
- **Pièges** : (1) Deux retouches de `aide.test.ts`, voulues : la règle « jamais écrasé sous Linux » reconnaît aussi `nunca se sobrescribe` ; le test de tutoiement espagnol ne refuse plus que `usted/ustedes` (« su/sus » est aussi la 3ᵉ personne, « su diccionario » en parlant de l'utilisateur : le retirer obligeait à des phrases tordues). (2) La structure est vérifiée, pas le sens : relecture par une personne hispanophone à prévoir (brouillon, comme l'interface). (3) Non vu dans une vraie fenêtre : à faire en tâche 5 (route `api/langues/es/aide`, rendu, recherche, boutons « ? »). (4) Libellés devinés faute de clé : « Restaurar una copia de seguridad », « Actualización » (onglet de mise à jour), « Ítems de inicio » (réglages macOS en espagnol) ; à confronter à l'interface au passage à l'écran. (5) Les phrases d'exemple de l'Aide sont en français, donc peu parlantes pour un hispanophone : amélioration possible (exemples dictés en espagnol), non faite car le découpage dit « comme l'anglais ».
- **Relais** : fait : tâche 4 entière (commit local, rien de poussé). En cours : rien. Prochain pas : **tâche 5** dans une nouvelle session C (essai à l'écran de l'interface et de l'Aide en espagnol, puis release 0.19.0).

## Tâche 5

- **Fait** (03/12/2026) : branche locale `essai-langues` (= `main` au commit `7e42214`), envoyée aux PC par `git bundle` + `scp`, compilée dans un `git worktree` (Linux `~/scriibe-essai-langues`, cible `~/Scriibe/target-essai` ; Windows `C:\scriibe-essai-langues`, cible `C:\scriibe-dev\target-essai`) ; Mac : `Scriibe.app` d'essai fabriquée par `SCRIIBE_APP_SORTIE`. Copies isolées (Mac `HOME` + `SCRIIBE_DATA` dans le dossier temporaire ; Linux `XDG_DATA_HOME` + `SCRIIBE_DATA` ; Windows `LOCALAPPDATA` + `SCRIIBE_DATA`, lancée par tâche planifiée `/IT`). Vérifié à distance sur les trois (page ouverte par le navigateur de la session, tunnel SSH pour les PC) : routes `api/langues`, `/es/interface` (1 461 clés), `/es/aide` ; Réglages en espagnol ; retours `fr`, `en`, `auto` (→ français sous système français), `es` ; langue enregistrée dans `ui-state.json` ; Aide espagnole : 13 rubriques, aucune balise `{{…}}` visible, variantes par système (Mac, Linux, Windows). Mac : « ? » d'une carte (carte Langue → rubrique « Dictar », comme avant), recherche (« diccionario » : 42 résultats en 10 rubriques). Menu de l'icône en espagnol : **vu par l'auteur sur les trois machines** (Mac, Windows, Linux ; Linux après saisie du mot de passe du trousseau). Aucun défaut trouvé. Remise en état : copies arrêtées, worktrees, branches `essai-langues`, `target-essai`, dossiers de données et scripts supprimés avec l'accord de l'auteur ; tâche planifiée `EssaiLangues` supprimée ; LaunchAgent, `.desktop` et démarrage Windows vérifiés intacts. **0.19.0 publiée en brouillon** : CI verte sur les trois systèmes (lancement manuel de `ci.yml`, qui annule la CI de l'envoi), `tools/publier_macos.sh 0.19.0` (commit `09c788a`), zips Windows et Linux et moteurs déposés ; reste `tools/signer_manifeste.sh 0.19.0` (l'auteur).
- **Ajouts** : aucune demande nouvelle pendant l'essai.
- **Pièges** : (1) `form_input` ne déclenche pas l'événement de saisie du champ de recherche de l'Aide (faux « aucun résultat ») ; taper au clavier. (2) Linux : la copie lancée par SSH n'affiche ni fenêtre ni icône ; un dialogue du trousseau GNOME (« login keyring did not get unlocked ») bloque l'écran. (3) Windows : un `Start-Process` lancé par SSH meurt avec la session ; passer par une tâche planifiée `/IT`. (4) Lancer `ci.yml` à la main juste après un `git push` annule la CI de l'envoi (groupe de concurrence) : le lancement manuel suffit, il couvre les trois systèmes. (5) Le menu de l'icône ouvert pendant un changement de langue garde l'ancien texte : en rouvrir un.
- **Relais** : fait : tâche 5 entière (essai, 0.19.0 en brouillon, à signer par l'auteur). Prochain pas : tâche 6 dans la même session (message au bêta-testeur, `.claude-scratch/message-beta-0.19.0.md`). Pièges : aucun en suspens.

## Tâche 6

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 7

- **Fait** (03/12/2026, session D) : la dictée lit ses langues dans les packs. **Registre** `crates/core/src/packs.rs` (le dossier `langues/` n'y est embarqué qu'une fois ; `cli/langues.rs` passe par `packs::text`/`paths` et écarte aussi un pack que le cœur écarte). `DictationLanguage` devient un code (`Copy`, `&'static str` pris au registre ; constantes `FR`, `EN`, `ES`, `MULTI` ; sérialisation `fr`, `en`, `es`, `multi` inchangée, un code sans pack valide est refusé comme l'était une valeur inconnue). `spoken_signs::Langs` supprimé, `Active` = liste de codes (`Active::of(multi)` = les langues dont le pack dit `multi`) ; `ALL` remplacé par `packs::signs()`. **89 signes** extraits par un script du dump de `ALL` (rien retapé) : `fr/dictee.json` 33 (dont les 17 « Both »), `en` 23, `es` 33 (dont `guion bajo` en `nu`) ; les mots descriptifs (82 fr, 24 es) et les mots qui gardent la virgule vont dans `mots`. Paramètres `dictee` de `langue.json` : `multi`, `signesCommuns`, `listesDictees` (remplace `lists_on` en dur), `aLaLigneSeul` (remplace `es_only`). Tests : 8 nouveaux (`packs.rs` : répartition des 89, code valide ou refusé, `Active`, listes et « à la ligne », pack invalide écarté) ; `cargo fmt`, `clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (1 191 passés, 1 183 avant), `npm test` (228), `verifier_fixtures.py` (460 cas) verts ; aucun cas de `fixtures/` touché.
- **Choix** : (1) **signes « Both » dans `fr/dictee.json`, marqués `commun`**, plutôt que dupliqués dans fr et en ou dans un fichier commun : leurs motifs sont français (« ouvrez la parenthèse »), les écrire dans `en` y mettrait du français, et les dupliquer les appliquerait deux fois en `multi` ; la règle « actif en fr, en, multi et texte traduit, pas en espagnol seul » devient le paramètre `signesCommuns` du pack dictée (`fr` et `en` vrai, `es` faux), donc sans nom de langue dans le code. (2) **Champ `rang`** : le test que j'ai écrit (47 526 comparaisons, signes pris deux à deux, ancien ordre contre ordre « langue après langue ») donnait 78 différences en `multi` (« exclamation mark point com » : `!` puis « point com » ne donne pas la même chose selon l'ordre) ; chaque signe garde donc sa place de Scribe dans `rang`, et le même test donne 0 différence (test provisoire retiré). (3) `Active::has("es")` reste dans le code pour la liste espagnole par « guion » : grammaire de listes, CODE d'après l'inventaire. (4) `commands::Lang` et `PromptLanguage` ne sont pas touchés (tâches 8 et 9) ; `commands::catalogues` a un bras `_ => &[]` pour un code sans catalogue.
- **Pièges** : (1) Dans la page Dictionnaire, la liste des signes de l'interface anglaise a un **ordre d'affichage légèrement différent** (les signes communs d'abord, puis les anglais ; avant, ils étaient mêlés) : `api/signs` suit l'ordre d'application, sans effet sur la dictée ; en français et en espagnol, l'ordre est le même. (2) Les signes anglais lisent la liste de mots descriptifs **française** (elle contient aussi des mots anglais, S18) : voulu, écrit `"mots": "fr"`. (3) Le code Windows n'a pas été compilé ici (cible `x86_64-pc-windows-gnu` absente du Mac) ; seul `platform/src/storage.rs` (tests) change, pour le renommage `FR`. (4) Un script d'extraction ne sait plus relire le Rust : le JSON est maintenant la source des signes. (5) Une heredoc shell non protégée avale les accents graves des commentaires : citer `'EOF'`.
- **Relais** : fait : tâche 7 (commit local, rien de poussé). Prochain pas : **tâche 8** (commandes vocales en pack : `VoicePhrases` table code → phrases, `fixtures/langues.json` à créer, `dictee.json` reçoit phrases des commandes intégrées, mots pivots, paires de guillemets, sites de recherche, courriel, applications), dans cette session. Reste d'enum de langue dans le cœur : `commands::Lang` (63 sites dans `commands.rs`), `PromptLanguage` (`cleaner.rs`), les `if == FR/EN/ES` de `bench.rs`, `clean_test.rs`, `controller.rs:1579` (typographie), `services.rs:424` (contrôle mot à mot).

## Tâche 8

- **Fait** (03/12/2026, session D) : les commandes vocales lisent leurs phrases dans les packs. `commands::Lang` devient un code validé (`Lang::FR/EN/ES`, `from_code`, `all()`, `Copy`). `VoicePhrases` = table code → (commande → phrases), avec son propre `Serialize`/`Deserialize` : le réglage garde les clés `fr`, `en`, `es` (toujours écrites, même vides, comme avant ; un fichier de Scribe, qui n'a que `fr` et `en`, se relit à l'identique ; une langue sans pack est ignorée) ; `for_language`/`for_language_mut` remplacent les champs `.fr/.en/.es`. `CommandDef.phrases_fr/en/es` → `phrases: code → liste` (`CommandDef::from_packs` pour les 13 commandes livrées, `same_everywhere` pour les extraits, sites, applications et commandes de la personne, `phrases_in(lang)`). Dans `langues/{fr,en,es}/dictee.json` : `commandes` (13 listes de phrases), `sites` (4 modèles d'adresse), `amorcesRecherche`, `objetsCourriel`, `pivots` (12, 14, 12), `guillemets` ; paramètre `amorcesPartout` dans `langue.json`. Extraits par un test provisoire qui a vidé les valeurs du Rust (rien retapé). Le code ne garde que les fiches (identifiant, portée, exigence, complément), `pair` (parenthèses, crochets, accolades identiques partout), `catalogues` (la langue, ou celles de `multi`), `web_search::search_leads`, `commands_view` (une paire `<code>` / `<code>_default` par langue des packs) et `validate_command_phrase` (une phrase de la personne doit être libre dans toutes les langues). Nouveau `fixtures/langues.json` (13 cas : fichier de Scribe relu, phrases es, langue sans pack ignorée, phrases nettoyées, `voiceCommands` mal formé, langue de dictée `es`/`multi`/`de`/`FR`, listes dictées) ; 3 tests dans `packs.rs` (13 commandes × 3 packs, pivots/guillemets/amorces/objets, écriture d'une clé par langue). `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` (1 194), `npm test` (228), `verifier_fixtures.py` (473 cas) verts ; aucun cas de `fixtures/` modifié.
- **Choix** : (1) **amorces de recherche** : le français et l'anglais comptent toujours, l'espagnol seulement quand il est dictée (comportement d'avant) ; c'est le paramètre `amorcesPartout` du pack plutôt qu'un nom de langue dans le code. (2) **Objets de courriel** : ceux de toutes les langues comptent, quelle que soit la langue dictée (comme avant : « objet, sujet, subject, asunto »). (3) Les phrases de la personne (extraits, sites, applications, commandes) valent pour **toutes** les langues des packs, plus seulement fr, en, es : identique aujourd'hui, et une langue ajoutée en hérite. (4) Le **mot « sauf `multi` »** : `catalogues(multi)` = langues dont le pack dit `multi`, donc fr, en, es comme avant. (5) Les applications (`voice_app.rs`) et extraits n'ont **aucune donnée de langue** (leurs phrases sont celles de la personne) : rien à mettre dans `dictee.json` pour eux.
- **Pièges** : (1) `import_commands.rs` et `validate_command_phrase` utilisent `Lang::all()` : un pack ajouté en lot 5 élargira ces contrôles tout seul, mais `ui` n'a toujours que `fr`/`en`/`es` en colonnes (`BuiltinCommands.svelte`, champs `c.fr/c.en/c.es`) : à reprendre quand une 4ᵉ langue de dictée apparaît. (2) Une langue de pack sans `commandes` n'a **aucune** commande vocale (pas de repli) : à dire dans le guide « Ajouter une langue » (lot 5). (3) Les NBSP des fichiers JSON sont écrits `\u00a0` (illisibles sinon), contrairement aux fixtures de Scribe qui les écrivent en clair. (4) `fixtures/langues.json` n'a que des cas de réglages (`decode_settings`) ; les signes et commandes passent déjà par les 100 cas de `spoken_signs.json` et les 61 de `espagnol.json` (verts après l'extraction).
- **Relais** : fait : tâche 8 (commit local, rien de poussé). Prochain pas : **tâche 9** dans cette session (⚙ Sonnet · Moyen). Restent des enums de langue dans le cœur : `cleaner::PromptLanguage` (+ les deux fonctions jumelles de consigne), les `== FR/EN/ES` de `bench.rs`, `clean_test.rs`, `controller.rs:1579` (typographie), `services.rs:424` (contrôle mot à mot), `assistant.rs` (`first_launch_language`).

## Tâche 9

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 10

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 11

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 11b (ajoutée le 03/12 : retours du testeur)

- **Glossaire espagnol retenu** : limpieza → corrección ; píldora → indicador (flotante) ; salvaguarda → protección ; Mediciones y pruebas → Pruebas de rendimiento ; mode Apaisé (CNV) : « Conciliador (CNV) » proposé, à confirmer par le testeur (« Natural » et « Neutro » écartés : ils ne disent pas l'apaisement) ; « tú » et noms de touches inchangés ; exemples dictés de l'Aide en espagnol. Les tâches 12 et 13 écrivent leurs textes es avec ce glossaire.
- **Fait** : 
- **Pièges** : « tono sereno » dans `prompt_text_es.rs` (mode Bien-être) ne change pas : empreinte `803836907f9c19e9`.
- **Relais** : 

## Tâche 11c (ajoutée le 03/12)

- **Fait** : 
- **Pièges** : le cadrage D7 interdit d'ajouter un « ¿ » par le code, pas d'en retirer un orphelin.
- **Relais** : 

## Tâche 11d (ajoutée le 03/12)

- **Fait** : 
- **Pièges** : cause probable à confirmer : la 0.16.1 avait deux serveurs Whisper sur deux ports, `orphan_needles` ne vise que le port actuel.
- **Relais** : 

## Tâche 12

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 13

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 14

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 15

- **Fait** : 
- **Pièges** : 
- **Relais** : 
