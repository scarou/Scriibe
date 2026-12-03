# Chantier — menu de gauche repliable et hors ligne strict

ROADMAP n°38 (menu repliable) et n°36 (option « hors ligne strict »). Découpage : `decoupage-2026-12-03-menu-hors-ligne.md` (dossier du projet dans le carnet). Version visée : **0.21.0**. Cette note est la « note de la tâche » de la règle Relais du `CLAUDE.md`.

## Décisions (03/12)

Décidées par l'auteur :

- **D1 (n°38)** : replier les groupes du menu de gauche (clic sur le titre d'un groupe), état retenu d'une ouverture à l'autre ; le groupe de l'onglet ouvert reste visible. L'onglet Commandes n'est pas touché.
- **D2 (n°36, mise à jour de Scriibe)** : exception sur clic. Vérification automatique coupée ; « Vérifier maintenant » reste, avec une ligne qui dit qu'il va sur GitHub.
- **D3 (n°36, téléchargements)** : exception sur clic. Rien d'automatique (dont la mise à jour des moteurs au lancement) ; un téléchargement ou une recherche Hugging Face demandés par un bouton restent permis, avec la mention « en ligne ».
- **D4 (n°36, moteur en ligne choisi)** : refus + message. Choix Deepgram et OpenRouter grisés dans les Réglages ; une dictée avec un moteur en ligne est refusée avec un message qui dit de passer en local ; aucun repli silencieux.

Par défaut (proposées avec le découpage) :

- **D5** : « Tester la clé » Deepgram/OpenRouter bloqué aussi.
- **D6** : LM Studio ou Ollama à une adresse non locale (ni `localhost`, ni `127.0.0.1`, ni `::1`) traités comme en ligne.
- **D7** : les commandes vocales qui ouvrent une recherche (Google, Amazon, YouTube, Wikipédia) ne sont pas concernées : Scriibe n'envoie rien, il ouvre le navigateur à la demande ; l'Aide le dit.
- **D8** : Scribe n'a pas cette option : écart noté dans `docs/ECARTS.md` ; un fichier de réglages de Scribe se relit sans erreur (option absente = décochée).

Règles communes : commit local entre deux tâches, pas de push hors publication (tâche 7) ; aucun cas de `fixtures/` modifié ; empreinte de prompt `4ed86f0c1c154918` inchangée ; tout texte de l'interface en fr, en, es (`docs/I18N.md`).

## Tâche 0 — Mise en place

- **Fait** : CLAUDE.md pointé sur le découpage ; cette note créée.
- **Pièges** :
- **Relais** :

## Tâche 1 — Menu de gauche repliable

- **Fait** : titre de chaque groupe du `<nav>` = bouton (`aria-expanded`, `aria-controls`, clavier natif). Logique pure dans `ui/src/lib/menuFolds.ts` (replier, rouvrir, groupe actif jamais caché, relecture), 8 cas dans `menuFolds.test.ts`. Groupes dotés d'un `id` dans `tabs.ts`. Aide, état, version et boutons du bas inchangés. Aucun texte nouveau (infobulle = `Replier` / `Déplier`, déjà traduits en et es) ; Aide non modifiée (elle ne décrit pas les groupes du menu).
- **État retenu** : dans `folds` de `ui-state.json` (même convention que les cartes repliées), clés `menu-<groupe>` : aucun changement côté Rust, la page les accepte déjà (identifiants valides, plafond de 300 loin d'être touché).
- **Groupe actif** : jamais caché, même retenu replié (liens internes, « Nouvelle version disponible » compris) ; son état retenu est gardé, il se replie dès qu'on change de page. Un clic sur le titre du groupe actif ne fait rien.
- **Fenêtre étroite** (≤ 640 px) : titres de groupe déjà masqués, la bande montre toutes les pages (rien n'y est replié).
- **Mesuré** : `npm run check` 0 erreur ; Vitest 236 tests (34 fichiers) ; build ok ; `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` verts. Non essayé à l'écran (pas de session graphique).
- **Pièges** :
- **Relais** :

## Tâche 2 — Inventaire réseau

- **Fait** : inventaire du 03/12 (lecture seule de `crates/` et `ui/src`, recherche de `ureq`, `HttpRequest`, `http.send`, `https://`, `open_address`, `fetch(`, sockets ; Cargo.toml : seule dépendance réseau = `ureq`). Les noms de tests de la dernière colonne sont **à écrire** par la tâche indiquée (aucun n'existe encore).
- **Pièges** :
  - **Point de passage unique des moteurs** : `Cleaner::endpoint()` (`crates/engines/src/services.rs:216`) sert `complete`, `complete_on`, `warm_up` et `rewrite_selection` ; y refuser en tâche 3 couvre mise au propre, traduction, banc, essai et reformulation d'un coup. **Mais** `Endpoint.local` vaut `true` pour LM Studio et Ollama **quelle que soit l'adresse** (`services.rs:231-244`) : le test d'adresse doit se faire sur l'adresse (`rewrite::is_loopback_address`, déjà utilisée par `may_receive_selection`), pas sur ce drapeau. Même chose pour `local_models` (`services.rs:504`), qui lit l'adresse sans passer par `endpoint()`.
  - `deepgram::test` et `openrouter::test` (`services.rs:89`, `:100`) **n'ont aucun appelant hors tests** : la page n'a pas de bouton « Tester la clé » (seulement « Enregistrer » une clé, qui ne contacte personne). D5 vise donc, aujourd'hui, du code mort ; la tâche 3 y met quand même le refus (elles ne reçoivent que `http` et la clé : leur donner le réglage ou refuser chez l'appelant futur), la tâche 5 n'a rien à griser pour la clé. À dire à l'auteur, pas bloquant.
  - La page Réglages (section Moteurs) et le banc (`TrialBench.svelte`) appellent `api/local-models` **d'elles-mêmes** à l'affichage ; avec une adresse réglée sur une machine distante, c'est une sortie automatique : bloquée par D6 (tâche 3), la page doit afficher le refus, pas une erreur de connexion.
  - Les moteurs lancés par Scriibe (whisper-server, llama-server) écoutent `127.0.0.1` avec un modèle fichier (`-m`) : pas d'option de téléchargement (`--hf*`) dans les arguments.
  - Le découpage cite `engine_update.rs` côté interface : le fichier est dans `crates/engines/src/engine_update.rs` et **ne fait aucun appel réseau** (il reçoit le téléchargement par fermeture) ; le réseau est dans `crates/cli/src/web/engines_step.rs` et `downloads.rs`.
  - Liens `<a href target=_blank>` de la page (GitHub, site d'aide, `about.ts`) et commandes vocales d'ouverture (`controller.rs:1360` adresses de recherche, `:1396` `mailto:`) : le navigateur ou la messagerie s'ouvre, Scriibe n'envoie rien. D7 ne cite que les recherches ; je l'étends au même principe (liens de la page, `mailto:`, sites ajoutés par l'auteur dans Commandes). Si l'auteur ne veut pas cette extension, c'est une ligne à changer, sans effet sur le code.
- **Relais** : tâche 3 : entrée = le tableau ci-dessous.

### Tableau (D2 à D7)

Déclencheur : **auto** = sans geste de l'auteur ; **dictée** = déclenché par la touche ou le pipeline ; **clic** = bouton ou commande explicite. Traitement : **Bloqué** = refus avec message, aucune requête ; **Permis (en ligne)** = reste sur clic avec la mention « en ligne » ; **Non concerné**.

| # | Fichier · fonction | Déclencheur | Destination | Traitement strict | Décision | Tâche | Test qui le prouve (à écrire) |
|---|---|---|---|---|---|---|---|
| 1 | `engines/src/services.rs` · `deepgram::transcribe`, `request`, `url` (via `Transcriber::transcribe`, appelé par `pipeline/controller.rs:1442`) | dictée | `api.deepgram.com/v1/listen` | **Bloqué** : refus avant l'envoi, message « passe en local », pas de repli sur Whisper | D4 | 3 | `strict_offline_deepgram_transcription_sends_nothing` (FakeWorld : 0 requête) ; pipeline : dictée refusée, message affiché, texte non collé |
| 2 | `pipeline/src/controller.rs:772` · `warm_up_transcription` (HEAD) | dictée (à l'appui sur la touche, avant de parler) | `api.deepgram.com/v1/listen` | **Bloqué** : pas de préchauffage | D4 | 3 | `strict_offline_deepgram_warm_up_sends_nothing` (dictation.rs : 0 requête `api.deepgram.com`) |
| 3 | `engines/src/services.rs:89` · `deepgram::test` | aucun appelant (code mort) | `api.deepgram.com/v1/projects` | **Bloqué** (garde dans la fonction, pour tout appelant futur) | D5 | 3 | `strict_offline_deepgram_key_test_refused` (0 requête) |
| 4 | `engines/src/services.rs:100` · `openrouter::test` | aucun appelant (code mort) | `openrouter.ai/api/v1/key` | **Bloqué** (idem) | D5 | 3 | `strict_offline_openrouter_key_test_refused` (0 requête) |
| 5 | `engines/src/services.rs` · `Cleaner::endpoint` → `complete`, `cleanup`, `translate`, `rewrite` (appelés par `controller.rs:1504`, `:1554`, `web/mod.rs:1392` banc, `web/trial.rs:57,106` essai) | dictée (banc et essai : clic) | `openrouter.ai/api/v1/chat/completions` | **Bloqué** : refus dans `endpoint()` ; en dictée message « passe en local », aucun repli silencieux (le texte brut n'est pas présenté comme mis au propre) | D4 | 3 | `strict_offline_openrouter_cleanup_sends_nothing` ; `strict_offline_openrouter_translate_sends_nothing` ; banc : `bench_model` renvoie le refus |
| 6 | `engines/src/services.rs:497` · `Cleaner::warm_up`, branche non locale (HEAD `/v1/models`) ; appelants `controller.rs:637,713,731,733,753`, `web/trial.rs:54,104` | dictée (appui sur la touche) ; essai : clic | `openrouter.ai/api/v1/models` | **Bloqué** : pas de préchauffage (couvert par `endpoint()`) | D4 | 3 | `strict_offline_openrouter_warm_up_sends_nothing` |
| 7 | `engines/src/services.rs:362` · `Cleaner::rewrite_selection` (`controller.rs:1045`) | dictée (touche de commande) | moteur choisi : OpenRouter ou adresse réglée | **Bloqué** pour OpenRouter et toute adresse non locale, **même avec l'accord de reformulation** (l'accord ne lève pas le hors ligne) ; boucle locale permise | D4, D6 | 3 | `strict_offline_rewrite_selection_ignores_consent` (accord en place, 0 requête) ; localhost permis |
| 8 | `engines/src/services.rs:231,238` · `Cleaner::endpoint` branches LM Studio et Ollama (`complete`, `warm_up` branche locale `:478-495`) | dictée (banc, essai : clic) | `settings.lm_studio_url`, `settings.ollama_url` (réglables) | **Bloqué** si l'adresse n'est pas `localhost`, `127.0.0.1` ou `::1` ; **permis** si locale (inchangé) | D6 | 3 | `strict_offline_lm_studio_remote_address_sends_nothing`, `…_ollama_…` (ex. `192.168.1.20`, `exemple.org`, `127.0.0.1.exemple.org`, `[::1]`, `localhost:1234`) ; locales : requête partie |
| 9 | `engines/src/services.rs:504` · `Cleaner::local_models` (route `api/local-models`, `web/mod.rs:879`) ; appelée **d'elle-même** par `Settings.svelte:63` (section Moteurs) et `TrialBench.svelte:41` | auto (affichage de la page) | `{lm_studio_url,ollama_url}/v1/models` | **Bloqué** si adresse non locale (la page affiche le refus) ; permis si locale | D6 | 3 (code), 5 (affichage) | `strict_offline_local_models_remote_address_sends_nothing` ; Vitest de l'affichage du refus (tâche 5) |
| 10 | `engines/src/services.rs:300` · `Cleaner::post_with`, `send` (point commun des lignes 5 à 8) | — | — | Défense en profondeur possible : un `Http` enveloppe qui refuse tout hôte non local quand le réglage est coché (relu à chaque appel) — à décider par la tâche 3 si le garde de `endpoint()` laisse un chemin | D4, D6 | 3 | `strict_offline_http_wrapper_refuses_non_loopback` (si retenu) |
| 11 | `cli/src/web/mod.rs:185` · `spawn_update_checker` → `update::latest()` (30 s après le lancement, puis toutes les 6 h ; réglage `check_updates`) | auto | `api.github.com/repos/{REPO}/releases` | **Bloqué** : la boucle ne lance rien quand l'option est cochée (le réglage `check_updates` n'est pas modifié) | D2 | 4 | Fil d'essai avec faux réseau : option cochée → 0 requête sur la durée simulée ; décochée → inchangé |
| 12 | `cli/src/web/mod.rs:166` · `spawn_first_start` → `engines_step::first_start` → `update::installed_once()`, `downloads::fetch_engine_zip` (1 min après le lancement, jusqu'à 15 essais) | auto | GitHub (manifeste de la version installée puis zips des moteurs) | **Bloqué** (mise en service des moteurs au premier démarrage : rien d'automatique) ; le « premier démarrage dû » reste dû pour la prochaine ouverture sans l'option | D3 | 4 | Option cochée + `first_start_due` vrai → 0 requête, état « dû » conservé ; décochée inchangé |
| 13 | `cli/src/web/mod.rs:1552` · `check_update` (`api/update/check`, bouton « Chercher » de `Update.svelte:106`) | clic | `api.github.com/repos/{REPO}/releases` | **Permis (en ligne)** : « Vérifier maintenant » reste actif, avec la ligne « va sur GitHub » | D2 | 4 (actif), 5 (mention) | `strict_offline_manual_update_check_still_works` ; Vitest de la mention |
| 14 | `cli/src/web/mod.rs:1560` · `check_reinstall` (`api/update/reinstall-check`) ; `:1567` `list_versions` (`api/update/versions`) ; `:1583` `check_chosen` (`api/update/version-check`) | clic | `api.github.com/repos/{REPO}/releases` | **Permis (en ligne)** | D2 | 4, 5 (mention) | `strict_offline_manual_version_choice_still_works` |
| 15 | `cli/src/web/mod.rs:798` · `install_update` → `web/update.rs` `run_update`, `download`, `open_https` (`api/update/install`, confirmation obligatoire) ; `web/engines_step.rs:192` · `step` (moteurs téléchargés dans la même mise à jour : `update::download`) | clic confirmé | GitHub (zip de la Release et zips des moteurs) | **Permis (en ligne)** | D2, D3 | 4 | `strict_offline_install_on_click_still_allowed` (le garde n'est pas dans cette route) |
| 16 | `cli/src/main.rs:74` · sous-commande `verifier-mise-a-jour` → `web::update_report` | clic (ligne de commande explicite) | GitHub | **Permis** (geste explicite) ; l'aide de la commande dit qu'elle va sur GitHub | D2 (par analogie) | 4 | Vérifier que la commande n'est lancée par aucun fil automatique (revue de code, test d'absence d'appel dans `commands::run`) |
| 17 | `cli/src/web/downloads.rs:204,219` · `repo_files`, `resolve` HF (`api/downloads/resolve`, boutons « Voir » / « Télécharger » de `Install.svelte:46,67`) | clic | `huggingface.co/api/models/{repo}/tree/main` | **Permis (en ligne)** | D3 | 5 (mention) | Vitest de la mention « en ligne » sur ces boutons |
| 18 | `cli/src/web/mod.rs:1436` · `hub_look` → `downloads.rs:214` (`api/hub/look`, `HubSearch.svelte:23`, bouton de recherche) | clic | `huggingface.co/api/models?search=…` | **Permis (en ligne)** | D3 | 5 (mention) | idem |
| 19 | `cli/src/web/downloads.rs:560` · `fetch`, `fetch_engine_zip`, `fetch_zip_from` ; `:458` `open_https` (`api/downloads/start`, confirmation obligatoire, https exigé) | clic confirmé | `huggingface.co/{repo}/resolve/main/{file}` ; zips des moteurs de la Release GitHub | **Permis (en ligne)** | D3 | 5 (mention) | `strict_offline_download_on_click_still_allowed` |
| 20 | `engines/src/server.rs:271` · ping `127.0.0.1:{port}` ; `engines/src/trial.rs:137,152` ; `engines/src/whisper.rs:474` (adresse fixe `127.0.0.1`, port du moteur lancé par Scriibe) | dictée, essai | `127.0.0.1` (non réglable) | Non concerné | D6 (non réglable) | — | — |
| 21 | `cli/src/commands.rs:119` · `ureq::post(…/api/instance/show)` | auto (lancement alors qu'une autre Scriibe tourne déjà) | serveur de la page de Scriibe, `127.0.0.1` (non réglable) | Non concerné | D6 (non réglable) | — | — |
| 22 | `platform/src/open.rs:55` · `open_address` (`controller.rs:1360`, commandes vocales : Google, Amazon, YouTube, Wikipédia, sites ajoutés dans Commandes `SiteCommands.svelte`) | dictée (commande vocale) | navigateur de l'auteur (`ShellExecuteW`, `open`, `xdg-open`) ; Scriibe n'envoie rien | Non concerné (l'Aide le dit) | D7 | 5 (Aide) | Test d'Aide (structure) ; aucun test réseau |
| 23 | `controller.rs:1396` · commande vocale « envoyer un courriel » (`open_address` d'un `mailto:`) | dictée | messagerie de l'auteur ; Scriibe n'envoie rien | Non concerné, par extension de D7 (voir Pièges) | D7 (extension) | 5 (Aide) | idem |
| 24 | `ui/src/tabs/Update.svelte:262,318,327` ; `ui/src/lib/about.ts` · liens `<a href target=_blank>` (GitHub, site d'aide) | clic | navigateur de l'auteur ; la page ne charge rien de ces adresses | Non concerné (extension de D7) | D7 (extension) | — | — |
| 25 | `ui/src/lib/api.ts:40` · `fetch('api/…')` | page | serveur local de Scriibe (adresse à jeton, non réglable) ; aucune ressource externe dans `index.html` ni les CSS | Non concerné | D6 (non réglable) | — | — |
| 26 | `platform/src/macos/*`, `windows/*`, `linux/x11.rs`, `wayland.rs` (sockets X11, bus de session) ; `app.rs:86-93` (lecture du trousseau Linux) | auto | IPC local, aucun accès réseau | Non concerné | — | — | — |

**Bilan** : 26 lignes, aucune sans décision. À bloquer : lignes 1 à 9 (tâche 3, + 10 si retenue) et 11, 12 (tâche 4). Permis sur clic : 13 à 19. Non concerné : 20 à 26. Tout est dans le code de `crates/cli`, `crates/engines` et `crates/pipeline` ; `ui/src` n'émet que vers le serveur local.

## Tâche 3 — Hors ligne : moteurs

- **Fait** (lignes 1 à 10 du tableau de la tâche 2) :
  - **Réglage** `strictOffline` (`AppSettings.strict_offline`, défaut `false`, propre à l'ordinateur : `COMPUTER_KEYS`, et `backup::COMPUTER_FIELDS` pour qu'une sauvegarde d'un autre système ne change pas le choix de cet ordinateur). Un fichier de Scribe (sans la clé) ou une valeur illisible donne `false`. Écart noté dans `docs/ECARTS.md` (D8).
  - **Règle du cœur** : `crates/core/src/offline.rs` (fonctions pures `transcription_refusal`, `cleanup_refusal`, `engine_refusal`, `dictation_refusal`, et les 5 messages). Adresse locale = `rewrite::is_loopback_address` (lecture stricte : `127.0.0.1.exemple.org`, `127.0.0.2`, `localhost@exemple.org`, `[0:0:0:0:0:0:0:1]`, adresse sans `http://` = refusées).
  - **Moteurs** (`engines/src/services.rs`) : refus dans `Transcriber::transcribe` (Deepgram, avant de lire la clé), dans `Cleaner::endpoint` (point de passage de `cleanup`, `translate`, `rewrite`, `warm_up`, `rewrite_selection` : l'accord de reformulation ne lève pas le refus), dans `Cleaner::local_models` (liste des modèles, appelée d'elle-même par la page), dans `deepgram::test` et `openrouter::test` (nouveau paramètre `&AppSettings` ; D5).
  - **Chef d'orchestre** (`pipeline/src/controller.rs`) : dictée refusée **dès l'appui** (avant d'ouvrir le micro) et, au relâchement, **à nouveau** sur les réglages relus (coché pendant la prise ; traduction Maj, qui appelle le moteur même en Littéral) ; préchauffage Deepgram coupé. La dictée est refusée en entier : rien n'est collé, pas de repli sur Whisper, pas de texte brut « collé sans mise au propre ».
  - **Dernier rempart** : `OfflineGuard` (`engines/src/http.rs`), `Http` enveloppe branché dans `cli/src/app.rs` : tant que le réglage est coché (relu à chaque requête), toute requête vers un hôte non local est refusée et aucune redirection n'est suivie (ligne 10 du tableau : retenue). Les messages précis viennent des moteurs ; la garde n'est que le filet.
  - **Messages** (fr, traduits en et es dans `langues/*/interface.json`, 5 clés) : Deepgram, OpenRouter, adresse de LM Studio, adresse d'Ollama, connexion refusée par la garde. Ils citent « Hors ligne strict » (libellé de la case de la tâche 5) et « Réglages → Moteurs ».
  - **Tests** : `crates/core/src/offline.rs` (`offline::tests`, 6), `crates/core/tests/settings_scriibe.rs` (`strict_offline_is_off_by_default_reads_a_scribe_file_and_is_kept`), `crates/engines/tests/strict_offline.rs` (15 : `strict_offline_deepgram_transcription_sends_nothing`, `…_deepgram_key_test_refused`, `…_openrouter_key_test_refused`, `…_openrouter_cleanup/translate/warm_up_sends_nothing`, `…_rewrite_selection_ignores_consent`, `…_lm_studio/ollama_remote_address_sends_nothing`, `…_allows_lm_studio_and_ollama_on_this_computer`, garde du réseau, et 3 `unchecked_option_leaves_…_unchanged`), `crates/pipeline/tests/dictation.rs` (8 `strict_offline_*` et `unchecked_strict_offline_leaves_every_engine_as_before`). Chaque test « bloqué » prouve `world.requests()` vide ; le seul test existant modifié est l'appel de `deepgram::test` (nouveau paramètre).
  - **Mesuré** : `cargo fmt`, `clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (1258 réussis, 5 ignorés), `cd ui && npm test` (236, dont `i18n.test.ts`). Empreinte `4ed86f0c1c154918` : test d'empreinte vert, `consignes.json` non touché. `fixtures/` non modifié, aucun cas ajouté : la règle est propre à Scriibe, sans équivalent dans Scribe (« Si une règle du cœur change » : aucune règle existante ne change, défaut inchangé). Clippy `x86_64-pc-windows-gnu` non lancé (`crates/platform` inchangé). `tools/verifier_fixtures.py` non lancé (refusé par l'environnement d'exécution ; aucune fixture touchée).
- **Pièges** :
  - **Moteur de transcription par défaut = Deepgram** (comme Scribe) : un utilisateur qui coche « Hors ligne strict » sans avoir choisi Whisper verra sa première dictée refusée, avec le message qui dit où aller. À signaler dans l'Aide (tâche 5) ; la case ne change pas le moteur toute seule (pas de repli silencieux).
  - **Le préchargement au lancement** (`Controller::preload`) préchauffe aussi Deepgram et le moteur de mise au propre : ligne absente de l'inventaire (rangée sous « dictée »), couverte par les mêmes gardes (`strict_offline_*_preload_sends_nothing`).
  - `Endpoint.local` n'est pas l'adresse : le test se fait sur l'adresse (`engine_refusal`), jamais sur ce drapeau.
  - La garde du réseau relit `config.settings()` (copie complète des réglages) à chaque requête : négligeable (requêtes rares), à surveiller si un jour un sondage rapide passe par `rt.http`. Son message n'arrive pas à l'écran tel quel : `http::send` le traduit en « … injoignable » ; c'est voulu, aucun chemin connu n'y mène (les moteurs refusent avant, avec leur propre message).
  - Lignes 11 et 12 (vérification automatique, mise en service des moteurs au premier démarrage) : **pas faites ici**, c'est la tâche 4. La garde du réseau ne couvre pas `ureq` de `cli/src/web/update.rs` et `downloads.rs` (clients à part).
  - Aucune interface : la case et le grisage sont la tâche 5 ; `strictOffline` n'est pas encore dans le type TypeScript `Settings` (`ui/src/lib/api.ts`). Le réglage se change déjà par `POST api/settings`.
- **Relais** : tâche 4 : `strict_offline` existe (`AppSettings`), les moteurs refusent ; reste à couper `spawn_update_checker` (`web/mod.rs:185`) et `spawn_first_start` (`web/mod.rs:166`) quand `settings.strict_offline`, avec des tests à faux réseau.

## Tâche 4 — Hors ligne : mises à jour et téléchargements

- **Fait** (lignes 11 et 12 du tableau de la tâche 2 ; tout est dans `crates/cli/src/web/mod.rs`) :
  - **Ligne 11** (vérification automatique de version, 30 s après le lancement puis toutes les 6 h) : le corps de `spawn_update_checker` est extrait en `update_check_tick(settings, dossier, journal, last, latest)` ; `auto_check_due` = `check_updates` **et pas** `strict_offline` **et** six heures passées. Option cochée : `latest()` n'est jamais appelé, rien n'est noté ; le réglage `check_updates` n'est pas modifié (décoché, l'option ne change rien à ce que l'auteur avait choisi).
  - **Ligne 12** (mise en service des moteurs au premier démarrage, 1 min après le lancement, 15 tours) : `first_start_tick(settings, run)` ; option cochée, `run` (`engines_step::first_start`, qui lit le manifeste et télécharge) n'est pas appelé et l'état « dû » n'est pas touché : la mise en service reste due pour un démarrage sans l'option (ou pour un tour suivant si l'option est décochée pendant les 15 minutes). Choix : le fil **continue** (au lieu de s'arrêter), pour que décocher l'option reprenne la mise en service sans relancer Scriibe ; recommandé parce que « dû » est conservé de toute façon.
  - **Autres sorties automatiques de l'inventaire** : aucune autre (lignes 1 à 9 faites en tâche 3 ; 20 à 26 non concernées). `engine_update.rs` ne fait aucun appel réseau (déjà noté) : rien à y couper. Relu : `update::latest`, `installed_once`, `download` n'ont pas d'autre appelant automatique (grep) ; la page n'appelle les routes `api/update/*`, `api/hub/*`, `api/downloads/*` que sur clic.
  - **Gestes sur clic inchangés** (D2, D3) : « Vérifier maintenant », réinstaller, choisir une version, installer (confirmation), télécharger un modèle ou un moteur, chercher sur Hugging Face : aucun de ces chemins ne lit l'option. Lot 2 des mises à jour (9 mineurs, n°34) non touché.
- **Tests** (4, `web::tests` de `mod.rs`) : `strict_offline_automatic_update_check_sends_nothing` (faux réseau : 0 appel sur 3 tours puis après 6 h simulées, journal vide) ; `unchecked_strict_offline_leaves_the_automatic_update_check_as_before` (1 appel au premier tour, pas deux de suite, un de plus après 6 h, rien si `check_updates` décoché) ; `strict_offline_first_start_of_the_engines_downloads_nothing_and_stays_due` (0 appel de `run` cochée, 5 issues inchangées décochée) ; `strict_offline_manual_update_and_download_gestures_stay_allowed` (garde de non-régression par le code source : `update.rs`, `downloads.rs`, `engines_step.rs` ne contiennent pas `strict_offline`, et les six fonctions de route sur clic de `mod.rs` non plus). Aucun test existant modifié.
- **Mesuré** : `cargo fmt`, `clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (1262 réussis, 5 ignorés : 1258 + 4), `cd ui && npm test` (236, 34 fichiers). `crates/platform` inchangé : clippy `x86_64-pc-windows-gnu` non lancé. `fixtures/` non touché, empreinte de prompt inchangée.
- **Pièges** :
  - Le test des gestes sur clic est un contrôle de code source (pas de requête simulée) : `update::latest` & co. utilisent `ureq` en direct, sans `Http` injectable. Il prouve l'absence de garde, pas le comportement réseau ; la preuve réelle viendra de l'essai de la tâche 7.
  - Le filet de `OfflineGuard` (tâche 3) ne couvre pas ces `ureq` : c'est voulu (gestes sur clic permis).
  - Il n'y a pas encore de mention « en ligne » ni de ligne « va sur GitHub » sur « Vérifier maintenant » : c'est la tâche 5.
- **Relais** : tâche 5 : l'option coupe maintenant les deux fils automatiques ; reste la case dans la carte des moteurs (`strictOffline` à ajouter au type TS `Settings`), le grisage, les mentions « en ligne » (lignes 13 à 19) et l'Aide fr, en, es.

## Tâche 5 — Réglage dans l'interface

- **Fait** :
  - **Case « Hors ligne strict »** en tête de la carte « Transcription et mise au propre » (`Settings.svelte`, section Moteurs), avec sa phrase d'explication. Option cochée : les choix Deepgram et OpenRouter sont grisés (`disabled`, libellé « … — refusé en hors ligne strict ») ; si l'un d'eux est déjà choisi, un avertissement dit que la dictée ou la mise au propre sera refusée ; LM Studio ou Ollama à une adresse non locale : avertissement sous le champ d'adresse. `strictOffline?` ajouté au type `Settings` (`api.ts`).
  - **Logique pure** `ui/src/lib/offline.ts` : `isLocalAddress` (même lecture stricte que `rewrite::is_loopback_address`) et `offlineView` (ce qui est grisé ou signalé). Test `offline.test.ts` (4 cas : adresses permises et refusées, option décochée, cochée, adresse distante).
  - **Mention « en ligne »** (option cochée seulement, `{label} (en ligne)`) sur : « Chercher une nouvelle version », « Réinstaller la version », « Choisir une version » (`Update.svelte`, avec une ligne « va sur GitHub, seulement quand tu cliques ») ; « Voir la taille et la source » et « Télécharger (taille) » (`Install.svelte`) ; « Chercher » et « Télécharger » de la recherche Hugging Face (`HubSearch.svelte`, avec une ligne d'explication).
  - **Aide fr, en, es** : sous-rubrique « Hors ligne strict » dans « Sur cet ordinateur ou en ligne » (`#privacy`) : refusé, permis sur clic, pas concerné (recherches vocales et nouveau mail qui ouvrent le navigateur ou la messagerie, D7), avertissement sur Deepgram par défaut. `aide.test.ts` vert (même structure dans les trois langues).
  - **Traductions** : 9 clés nouvelles dans `langues/en/interface.json` et `langues/es/interface.json` (`i18n.test.ts` vert).
- **Mesuré** : `npm run check` 0 erreur ; Vitest 240 (35 fichiers) ; build ok ; `cargo fmt`, `clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (1262 réussis, 5 ignorés). Non essayé à l'écran (pas de session graphique) : à voir à l'essai de la tâche 7.
- **Pièges** :
  - **« Tester la clé »** : il n'existe aucun bouton de ce nom (voir § Tâche 2) : rien à griser ; les gardes de `deepgram::test` et `openrouter::test` (tâche 3) couvrent un futur bouton.
  - Les mentions « en ligne » ne s'affichent qu'option cochée ; les autres boutons de téléchargement (guide d'installation, essai d'une mise à jour) n'existent pas dans la page ; « Revenir à la version précédente » ne télécharge rien (non marqué).
  - Le grisage est visuel : le refus réel reste dans le Rust (tâche 3), un réglage poussé par `POST api/settings` est refusé de la même façon à la dictée.
  - ~~Le refus de `local-models` sur adresse distante s'affiche déjà dans `local.status`~~ : **faux**, corrigé en tâche 6 (la page disait « ne répond pas »).
- **Relais** : tâche 6 : relecture sécurité par un sous-agent ; entrée = ce § et les commits des tâches 3 à 5.

## Tâche 6 — Relecture sécurité

- **Fait** : relecture par un sous-agent Sonnet (lecture seule, sans git ni exécution : relecture de l'état final de l'arbre). Aucune sortie réseau oubliée, aucun chemin de dictée qui contourne le refus (profils, modes, banc, essai, `OfflineGuard`, fils automatiques : conformes). Détail complet : rapport du relecteur (fichier temporaire de la session, non gardé) ; synthèse ci-dessous.
  - **Corrigé, avec test** :
    1. **Restaurer une sauvegarde décochait l'option** (`backup.rs`, `restored_settings`) : du même système, `settings.json` de la sauvegarde remplaçait tout, et une sauvegarde d'avant la 0.21.0 n'a pas la clé (= décochée) ; un fichier fabriqué faisait de même. Désormais **une restauration ne peut que cocher, jamais décocher** (valeur actuelle vraie = gardée, même système ou non). Test `restoring_a_backup_never_unchecks_strict_offline` ; l'assertion de `strict_offline_is_off_by_default_reads_a_scribe_file_and_is_kept` qui figeait l'ancien comportement (même système → `false`) est inversée (seul test existant modifié ; aucune fixture).
    2. **Message faux** (`web/mod.rs`, `local_models`) : adresse LM Studio/Ollama distante → la page affichait « LM Studio ne répond pas » au lieu du refus. Nouvelle `local_models_failure` ; la page passe le statut par `t()` (le refus est traduit en et es). Test `strict_offline_remote_address_shows_the_refusal_not_a_silent_server`. La note § Tâche 5 qui l'affirmait déjà est corrigée.
    3. **Case « Chercher automatiquement… » restée active** : elle reste cochée (réglage inchangé, voulu) mais porte « Sans effet tant que « Hors ligne strict » est coché. » (fr, en, es).
    4. **« Installer et redémarrer », « Réessayer… », « Revenir à cette version… »** (téléchargent la Release) portent maintenant « (en ligne) » option cochée.
    5. **Traductions** : en « Check for a new version » (au lieu de « Look for ») ; es « Sin conexión estricta » (accord) dans `interface.json` et `aide.md`.
  - **Écarté, avec la raison** :
    - **Assistant de premier lancement** (`assistant.rs`) : propose OpenRouter / accepte Deepgram malgré l'option. Pas de fuite (la première dictée est refusée avec le message, aucun repli), l'assistant n'est pas dans l'inventaire ni dans D4 (« choix grisés dans les Réglages ») ; le toucher change un parcours de premier lancement sans décision de l'auteur. **À dire à l'auteur** (ligne de carnet possible : griser les chaînes en ligne de l'assistant quand l'option est cochée).
    - **Refus d'une dictée dont la mise au propre aurait été sautée** (≤ 3 mots, déjà propre) et **Maj ajoutée en cours de prise** (refus au relâchement) : conformes à D4 (« une dictée avec un moteur en ligne est refusée »), plus stricts que nécessaire, sans fuite.
    - **Lecture de `settings.json` illisible → défauts de premier lancement** (Whisper + local) : pas de fuite par ce chemin ; `OfflineGuard` relit le même fichier.
    - **`is_loopback_address` plus strict que l'Aide** (`127.0.0.2`, `localhost.`) : sans danger.
    - **Test des gestes sur clic par le code source** (fragile si un commentaire de ces fichiers contenait `strict_offline`) : voulu, il échoue dans le bon sens ; l'essai de la tâche 7 est la vraie preuve.
  - **Ajout (décision de l'auteur, 03/12)** : l'assistant de premier lancement grise aussi la chaîne en ligne (OpenRouter) option cochée, le serveur la refuse (`assistant::offline_refusal`, mêmes messages que Réglages → Moteurs), et Deepgram avec sa clé ne termine plus l'assistant ; test `in_strict_offline_the_online_chain_is_refused_and_deepgram_does_not_finish`.
  - **Incertitude non levée** : le message composé « Reformulation impossible — {refus} » (`controller.rs:1074`) n'est pas suivi jusqu'à l'écran en en/es ; à regarder à l'essai.
- **Mesuré** : `cargo fmt`, `clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (1264 réussis, 5 ignorés : 1262 + 2), `cd ui && npm run check` (0 erreur), `npm test` (240, `i18n.test.ts` et `aide.test.ts` inclus), build ok.
- **Pièges** : le relecteur n'a pas pu lancer git ni les tests (permissions) : il n'a pas relu les diffs des commits, seulement l'état final.
- **Relais** : tâche 7 (essai Mac, Windows, Linux et publication, nouvelle session) : points à regarder à l'écran : case et grisage, mentions « en ligne », message « Reformulation impossible » en en/es, restauration d'une sauvegarde avec l'option cochée.

## Tâche 7 — Essai et publication 0.21.0

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 8 — Clore l'idée

- **Fait** :
- **Pièges** :
- **Relais** :
