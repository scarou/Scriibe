# Chantier — retour du bêta-testeur hispanophone (ROADMAP n°40 à 47)

Note de chantier des tâches 0 à 18 du découpage (chemin dans `CLAUDE.md`). Un § par tâche : Fait · Pièges · Relais. Contexte : retour du 01/12/2026, Windows 11, GTX 1650 4 Go.

## Tâche 0 — Mise en place

- **Fait** : créée le 02/12/2026 (CLAUDE.md pointé sur le découpage, note créée)
- **Pièges** :
- **Relais** :

## Tâche 1 — Dictée sans moteur : erreur visible

- **Fait** : moteur ou modèle absent → message sur la pastille « Moteur de transcription non installé → Moteurs et modèles » (idem modèle absent, et un message unique quand les deux manquent ; mêmes trois cas pour la mise au propre llama). `missing_both` ajouté au trait `Launcher` (`server.rs`). `install_hint()` renvoie « onglet Moteurs et modèles » partout (plus de `brew`/`winget`/PATH/« à côté de l'appli »). Traductions dans `en-server.ts`, écart noté dans `docs/ECARTS.md`. Test `missing_binary_and_model_together_…` + tests existants adaptés.
- **Pièges** : le texte arrivait déjà à la pastille (`fail_dictation(e.to_string())`) mais illisible pour un débutant ; la pastille n'a pas de lien cliquable, d'où la flèche « → Moteurs et modèles » dans le texte. Aucun encart dans la fenêtre (Accueil) : à voir en tâche 2 avec l'assistant. Le fixture `llama_status` garde son `install_hint` passé en paramètre (cas de Scribe).
- **Relais** : tâche 2 (assistant jamais fini sans moteur, langue « multi », choix du modèle « base »).

## Tâche 2 — Assistant : jamais fini sans moteur

- **Fait** : (1) `assistant::unfinished` : « Terminer », « Garder mes réglages » et « Appliquer » ne marquent `setup_done` que si Whisper a son programme et un modèle, ou si le moteur en ligne (Deepgram) a sa clé ; sinon l'assistant reste ouvert et dit ce qui manque (route `api/assistant/finish`, `skip` garde la même règle). (2) `first_launch_language` : langue système ni fr ni en → « multi » à l'application d'une chaîne, au premier lancement seulement. (3) Modèle par niveau : `whisper_model_need` → « turbo » (q5_0, 574 Mo, nouvel élément `whisper-turbo` de la page Installation) quand carte capable + 12 Go + 6 cœurs, « small » pour la chaîne GPU sur machine plus juste, « base » sinon (portable mesuré inchangé). Aide FR/EN, traductions. Tests : espagnol → multi ; i7 + GTX 1650 → turbo ; fin refusée sans moteur, acceptée avec moteur en ligne + clé.
- **Pièges** : cause de « base » **non reproduite** (Mac) : aucune chaîne ne demandait turbo (base ou small seulement) ; de plus `is_capable` exigeait ≥ 4 Go pile (tolérance 3 900 Mo ajoutée) et la VRAM vient de `HardwareInformation.qwMemorySize` du registre, qui peut être un REG_BINARY lu comme tableau d'octets (donc `None` → carte non capable) : **non corrigé, à vérifier sur le PC en tâche 7** (script PowerShell de `machine.rs`). Turbo sur processeur seul est lent (7 à 13 s chez le testeur) : l'accélération vient du CUDA bêta (tâche 5) ; en attendant, la carte du testeur n'est utilisée que par llama (Vulkan, tâche 4). Le télécharger est de 574 Mo, annoncé par la page Installation (pas de téléchargement fait ici).
- **Relais** : tâche 3 (indice « Cliquez d'abord dans une autre application », micro lent au premier appui).

## Tâche 3 — Indices et micro

- **Fait** : (1) S08 permet de dicter dans la fenêtre de Scriibe (la page relaie les touches, `api/keys/page`), mais seulement utile dans un champ de texte (Dictionnaire, mode) : ailleurs le Ctrl+V ne va nulle part. La page dit maintenant si un champ a le focus (`editable` dans chaque touche relayée) ; si l'appli au premier plan est Scriibe (nom de l'exécutable, Windows et Linux) et qu'aucun champ n'a le focus, le texte est **copié** (pas collé) et la pastille dit « Cliquez d'abord dans une autre application — texte copié » (traduit). Avec un champ, le collage reste celui de S08. Tests : deux dans `tests/dictation.rs`. (2) Micro lent : enquête par lecture du code, **cause non établie**, piste notée au ROADMAP n°40 (g).
- **Pièges** : l'identifiant de Scriibe au premier plan n'est connu que par le nom de l'exécutable (`current_exe`) : sous Mac il diffère (identifiant de bundle) et l'indice n'agit pas, voulu (la fenêtre n'y a pas ce défaut). Une dictée « copiée » reste dans l'historique. Micro : le délai de 10 s de `recorder.rs` expire, le flux ouvert en retard est refermé, le second appui trouve le pilote chaud ; rien n'est prouvé, à mesurer sur le PC (tâche 7) avec une durée par étape au journal.
- **Relais** : tâche 4 dans une nouvelle session (⚙ Sonnet · Moyen), entrée : §§ Tâches 1 à 3.

## Tâche 4 — Vulkan proposé

- **Fait** : `variant_for` (engines_step.rs) prend Vulkan pour llama.cpp sur installation neuve quand une carte compatible est détectée (`capable_gpu()`, même détection que l'assistant, mesurée une fois), processeur sinon ; une variante déjà en service n'est jamais changée. `vulkan_proposed` + champ `llama.vulkan_proposed` du statut : la page Installation ajoute une ligne à « llama-server » (carte détectée, moteur géré sur processeur) vers le bouton Vulkan existant ; traduite. Tests : carte NVIDIA, Radeon, aucune carte, manifeste sans Vulkan, installation existante (pas de bascule, proposition seulement).
- **Pièges** : la détection ne distingue pas les marques (`Gpu::is_capable`) ; elle porte la limite connue de la VRAM lue au registre (tâche 2, à vérifier sur le PC en tâche 7) : si elle échoue, Vulkan n'est ni choisi ni proposé. Whisper n'est pas concerné (pas de variante Vulkan, CUDA en tâche 5). Une mise à jour garde le processeur d'une installation existante ; seul le bouton bascule.
- **Relais** : tâche 5 (Whisper CUDA bêta), même session.

## Tâche 5 — Whisper CUDA bêta

- **Fait** : archive officielle `whisper-bin-win-cuda-12.4.0-x64.zip` de la Release `b5907` de ggml-org (735 571 214 octets, SHA-256 `34f872ce…6039` lu dans l'API GitHub, comme la procédure « Monter un moteur » de `docs/CLOTURE.md`) ajoutée à `engines.lock.json` (whisper, windows-x64, variante `cuda`, `root` « Release », mêmes `requiredOptions` que le processeur). **Rien n'a été téléchargé** : le contenu du zip a été lu par requêtes d'octets (liste des fichiers : `Release/whisper-server.exe`, `ggml*.dll`, `cublas*`, `cudart`, `nvrtc*` ; ≈ 1,3 Go décompressé, sous le plafond de 2 Go). Bouton « whisper-server (carte NVIDIA, CUDA — bêta) » (`whisper-cuda`) sur la page Installation, **montré seulement si une carte NVIDIA est détectée** (`Gpu::is_nvidia`, par le nom : la mémoire vidéo ne compte pas), Windows seulement, traduit. Jamais choisi seul : `variant_for` ne prend `cuda` que s'il est déjà en service (test). Dossier `engines/whisper/b5907-cuda`, essai avant bascule, précédent gardé. Tests : lock (variantes `cpu`, `cuda`, dossier), `variant_for` (jamais par défaut), installation en monde simulé (ggml de whisper CUDA, de whisper CPU et de llama.cpp ne se mélangent pas), `is_nvidia`, boutons.
- **Pièges** : (1) la somme du verrou vient de GitHub, pas d'un téléchargement : c'est `moteurs_ci.sh` (essai à blanc de `release-moteurs.yml`) qui télécharge les 735 Mo et refuse si taille ou SHA-256 diffèrent : **à lancer avant la publication** ; sur l'exécuteur sans carte NVIDIA, `--help` de `whisper-server.exe` doit encore citer les options (non vérifié). (2) Le zip est lu en mémoire (735 Mo de RAM pendant l'installation, puis décompression) : acceptable pour une machine à 12 Go, annoncé dans le détail du bouton (≈ 735 Mo, ≈ 1,3 Go sur disque). (3) Le zip embarque `cublasLt` de 470 Mo : pas de dépendance au CUDA installé chez l'utilisateur, seulement au pilote NVIDIA. (4) Une carte NVIDIA ancienne ou un pilote trop vieux : l'essai de démarrage avant bascule refuse, le moteur processeur reste en service. (5) Une mise à jour de Scriibe garde `cuda` une fois choisi, et retélécharge donc le zip de 735 Mo à chaque montée de version de whisper.cpp. (6) Rien essayé sur une vraie carte NVIDIA (le PC de l'auteur n'en a pas) : validation par le testeur.
- **Relais** : tâche 6 (README et guides), même session.

## Tâche 6 — README et guides

- **Fait** : lien « Télécharger pour Windows » (`releases/latest/download/scriibe-windows-x64.zip`) en tête de la section Installer de `README.md` et `README.en.md` (le README n'a pas de « haut de page » avec la section Installer : placé là, avant les liens des guides) et en tête de l'étape 1 de `docs/INSTALLATION_WINDOWS.md` et `.en.md`, avec la mise en garde « Code → Download ZIP = les sources ». Dictée sur une sélection : `README.en.md` « (macOS) » → « macOS and Windows; not yet on Linux » ; ligne équivalente ajoutée à `README.md`.
- **Pièges** : Linux **n'a pas** la détection de sélection (`crates/platform/src/linux/paste.rs` n'en a pas ; ROADMAP n°3 : « reste Linux »), d'où « pas encore sous Linux ». Le lien « latest » ne marche qu'une fois une Release publiée avec le zip ; il suit la dernière Release non brouillon (0.17.0 après la tâche 7). Rien de vérifié dans un navigateur.
- **Relais** : tâche 7 dans une nouvelle session (⚙ Sonnet · Élevé), entrée : §§ Tâches 1 à 6.

## Tâche 7 — Essai et publication 0.17.0

- **Fait** : essai le 02/12/2026. Code envoyé par `git bundle` (126 commits, `main` du PC intact) sur la branche `essai-retour-beta` du PC Windows, compilé là (release) ; Mac compilé et installé sur `~/Applications/Scriibe.app`. **Mac** : n°32 (Musique reste fermée, journal « rien ne joue ») et n°33 (« Ouvrir la parenthèse, ceci est un essai, fermer la parenthèse » donne « (Ceci est un essai) ») validés. **Windows** : copie d'essai à données (`SCRIIBE_DATA`) et moteurs (`LOCALAPPDATA`) neufs, lancée par tâche planifiée `/IT` : assistant qui ne se termine pas sans moteur et dit ce qui manque, pastille « Moteur et modèle de transcription non installés → Moteurs et modèles » ; puis build lancé avec les vrais réglages de l'auteur (sauvegardés avant, identiques après) : dictée collée. Lecture du registre : la mémoire de la Radeon est un entier 64 bits (2 Go), le doute de la tâche 2 est levé. Pas d'essai Linux (aucun fichier Linux changé depuis `403e2d7`). **Publication** : 8 commits poussés (`b8c0dd0`), CI Linux/Windows/macOS verte, essai à blanc des moteurs vert (zip CUDA vérifié) ; Release 0.17.0 publiée le 02/12 avec manifeste signé. Le travail macOS de `release-moteurs.yml` a été annulé deux fois par GitHub (« capacité des exécuteurs macOS ») : `gh run rerun <id> --job <id du travail macos>` suffit, il réussit au second essai. Remise en état : tâche planifiée, branche, dossier d'essai et bundle supprimés sur le PC ; Mac revenu à son Scriibe.app 0.16.1 (sauvegarde).
- **Pièges** : (1) la Radeon RX 540 du PC a **2 Go** : sous le seuil de 4 Go de `is_capable`, Vulkan n'y est donc ni choisi ni proposé (`vulkan_proposed = false`), voulu mais la consigne attendait le contraire ; (2) la langue « multi » n'a pas été vue à l'écran : Windows la lit par `GetUserDefaultLocaleName`, sans variable d'essai, seul un changement des réglages régionaux la simulerait (non fait) ; test unitaire seulement ; (3) un lanceur planifié garde sa définition si `schtasks /Create` échoue (`>nul` sous ssh) : le premier « vrai réglage » a lancé la copie d'essai, d'où une fausse alerte ; vérifier la commande avec `/Query /XML` ; (4) une dictée de l'essai Mac d'« Ouvrir la parenthèse » n'agit qu'en tête de phrase : « Il faut ouvrir la parenthèse » reste du texte (voulu, `docs/ECARTS.md`) ; (5) lancer le build d'essai sur les vrais réglages a pris un instantané « 0.16.0-vers-0.16.1 » dans `sauvegardes-versions` (inoffensif) ; (6) micro lent (n°40 g) non mesuré, CUDA non essayé sur une carte NVIDIA.
- **Relais** : tâche 8 (message au testeur), même session.

## Tâche 8 — Message 0.17.0 au testeur

- **Fait** : `.claude-scratch/message-beta-0.17.0.md` (anglais, ton de la réponse du 01/12) : ce qui change (premier lancement, langue multi et modèle turbo, Vulkan, indice dans la fenêtre, README), CUDA bêta et comment le choisir (page « Engines and models », bouton CUDA, retour à la version précédente), trois essais demandés (CUDA sur la GTX 1650 avec les temps du rapport, un mot remplacé dans Word, « add to dictionary » sur une sélection), contenu de la 0.18.0. L'auteur l'envoie lui-même.
- **Pièges** : (1) le message promet que la 1650 recevra Vulkan : la carte compte 4 Go, donc OK, mais la **mémoire vidéo n'est lue qu'au registre** (sur le PC de l'auteur, la Radeon de 2 Go est sous le seuil) ; si le testeur ne se voit pas proposer Vulkan, demander son rapport (état + `llama-server --list-devices`). (2) Les noms de pages sont ceux de l'interface anglaise (« Engines and models », « Journal and report »), non revérifiés à l'écran. (3) La 0.18.0 est décrite d'après les tâches 9 à 17 du découpage, pas encore faites.
- **Relais** :

## Tâche 9 — Cadrage dictées longues

- **Fait** : `docs/CADRAGE_DICTEES_LONGUES.md`. Scribe lu : un seul `whisper-server` sans `-ac`, démarré à l'appui sans inférence à blanc, aucun saut de mise au propre par durée, ni conseil, ni morceaux. Source de `whisper-server` b5907 lue : le champ `audio_ctx` se règle à chaque requête. Mesuré sur le Mac (processeur, `small`) : champ `audio_ctx=512` = serveur `-ac 512` (même texte, même temps), aucun reste après une longue. Décisions : **D1** un seul serveur, `audio_ctx=512` pour les prises de 9 s ou moins ; **D2** inférence à blanc d'1 s de silence quand le préchauffage vient de démarrer Whisper ; **D3** réglage `cleanupMaxSeconds` (Jamais par défaut, 20 à 60 s), jamais pour la traduction, issue `long` ; **D4** conseil à la pastille une fois par lancement après une mise au propre de 8 s ou plus, rubrique « Dictées longues » de l'Aide ; **D5** morceaux en « Plus tard » (ROADMAP). Quatre écarts ajoutés à `docs/ECARTS.md` (marqués « codé en tâche 10 ») ; ROADMAP n°42 renvoie au cadrage.
- **Pièges** : (1) la ligne d'ECARTS du 2026-10-31 (« deux serveurs ») reste telle quelle tant que D1 n'est pas codé : la marquer « remplacée » en tâche 10, et retirer « décidé en tâche 9, codé en tâche 10 » des quatre lignes du 02/12 ; (2) la mesure de D1 est faite sur processeur Mac, pas sur CUDA : le gain de D2 n'est pas mesuré, à demander au testeur (journal) ; (3) le défaut « Jamais » de D3 est un choix d'usage, révisable par l'auteur.
- **Relais** : tâche 10 dans une nouvelle session (⚙ Sonnet · Élevé), entrée : `docs/CADRAGE_DICTEES_LONGUES.md`.

## Tâche 10 — Dictées longues

- **Fait** : les quatre décisions de `docs/CADRAGE_DICTEES_LONGUES.md` sont codées (D5 : rien, ROADMAP « Plus tard »). **D1** : `Whisper` n'a plus qu'un `EngineServer` (port 8178, sans `-ac`) ; une prise de 9 s ou moins porte `audio_ctx=512` (`multipart_body` a un paramètre `audio_ctx`), les autres ou un WAV illisible non ; la reprise d'une boucle ou d'une suite de chiffres se refait sur le même serveur sans le champ ; `SHORT_PORT`, `short_variant` et le champ `audio_ctx` du lanceur sont supprimés. **D2** : `Whisper::warm_up` (remplace `ensure_running` côté contrôleur) démarre le serveur et, seulement si c'est lui qui l'a lancé (`EngineServer::ensure_running_started`), envoie 1 s de silence (`silent_wav`, `audio_ctx=512`, sans amorce), sortie jetée ; journal « préchauffage: Whisper, inférence à blanc N s » (ou « … en échec (…) »), jamais le texte. **D3** : réglage `cleanupMaxSeconds` (0, 20, 30, 45, 60 ; ramené au plus proche), règle pure `cleaner::skips_long` (jamais pour une traduction), issue `Cleanup::Long` (« Sautée (dictée longue) », comptée avec les sautées par la carte des temps), journal « sautée (prise de N s) », menu dans l'onglet Style d'écriture sous « Sauter … déjà propre ». **D4** : conseil à la pastille une fois par lancement, après une mise au propre de 8 s ou plus, si le réglage D3 est sur Jamais et hors traduction ; un autre message de la pastille passe devant sans consommer le conseil. Aide FR/EN : sous-titre « Dictées longues » dans la section Les modes. `docs/ECARTS.md` : ligne du 31/10 marquée remplacée, « décidé en tâche 9 » retiré des quatre lignes du 02/12 ; `CADRAGE_MOTEURS_DICTEE.md`, `MOT_REPETE.md`, `PIEGES.md` annotés. Tests : 1131 réussis, 0 échec (`cargo test --workspace`), clippy `-D warnings` propre, 206 tests vitest, svelte-check sans erreur ; nouveaux : 4 cas D1 + 5 cas D2 (`crates/engines/tests/services.rs`), 6 cas D3/D4 (`crates/pipeline/tests/dictation.rs`), 3 cas réglage et règle (`crates/core/tests/settings_scriibe.rs`), 1 cas vitest.
- **Pièges** : (1) le conseil dit « Style d'écriture → « Sauter la mise au propre au-delà de » » et non « Réglages → … » comme dans le cadrage : l'onglet s'appelle Style d'écriture ; (2) la durée comparée au seuil est celle de la prise (`recording.duration`, la même que « de son » au journal), pas une relecture de l'en-tête WAV ; (3) la requête à blanc tient le serveur « occupé » (`begin_use`) : une dictée qui arrive pendant elle attend la fin de l'inférence (verrou du serveur), voulu en D2 ; (4) rien n'est mesuré sur un vrai `whisper-server` ou une carte graphique : les 51 s et les 19 s du testeur sont à relire au journal de 0.18.0 (tâche 17) ; (5) `FakeWorld` ne chronomètre pas l'inférence à blanc : le test vérifie la requête, le journal et l'absence de texte, pas un gain.
- **Relais** : contexte à 26 % à la fin de la tâche 10 (seuil 25 %), donc la tâche 11 (mode mains libres ; lire d'abord `docs/TESTS.md`, touches et crochet clavier) se fait dans une nouvelle session du même dossier, même modèle (⚙ Sonnet · Élevé). Rien de poussé, commits locaux seulement (`96d7cb5` pour la tâche 10).

## Tâche 11 — Mode mains libres

- **Fait** : réglage `handsFree` (`settings.rs`, clé de l'ordinateur, faux par défaut) ; case « Mains libres » dans Dicter (hors GNOME Wayland, où la touche est un raccourci GNOME) ; contrôleur (`controller.rs`) : `State.locked` et `pressed_at`, `lock_if_tap` au relâchement (appui < `HANDS_FREE_TAP` = 400 ms et écoute en cours : l'écoute est verrouillée, rien ne s'arrête), `stop_locked` au second appui (appelle `release`), `cancel_locked` sur Échap (`Key::Vk(0x1B)`, lu avant la machine à états ; `cancel` prend maintenant la raison pour le journal). Machine à états de `hotkey.rs` **inchangée** : les cas `hotkey-*` de Scribe se rejouent tels quels. Scribe vérifié : pas de mode semblable (écart noté dans `docs/ECARTS.md`). Tests : 8 de `crates/pipeline/tests/dictation.rs` (`hands_free_*`, `escape_does_nothing_…`), Aide FR/EN, i18n verts.
- **Décisions** : seuil 400 ms sans question à l'auteur (un appui maintenu < 0,3 s est déjà ignoré, donc l'appui court ne coûte rien à la dictée tenue ; 0,1 s de marge pour l'ouverture du micro, comptée dans l'appui) ; combinaison à `hold_ms` > 0 exclue (un appui court n'y ouvre jamais le micro, par construction) ; traduction ou commande : la touche s'ajoute au premier appui (l'ajouter au second ne fait rien) ; taper ailleurs pendant l'écoute mains libres ne l'annule pas.
- **Pièges** : (1) Échap n'est pas avalé : l'appli au premier plan le reçoit aussi (fermeture d'une boîte de dialogue…) ; (2) une écoute mains libres n'a pas de fin toute seule (pas de plafond de durée) : à décider si le testeur en oublie une ; (3) **non essayé à l'écran** : ni sur le Mac ni sur Windows (le crochet clavier ne s'exécute pas dans les tests) ; sous GNOME Wayland, le raccourci n'envoie peut-être pas de relâchement distinct : la case n'y est pas montrée ; (4) la durée de l'appui inclut le temps de `press()` (ouverture du micro), le relâchement n'étant lu qu'après.
- **Relais** : tâche 11 faite dans la session E (suite de la tâche 10). La tâche 16 attend aussi les tâches 12 à 15. Rien de poussé.

## Tâche 12 — Dictionnaire

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 13 — Conception de l'espagnol

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 14 — Langue « es »

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 15 — Signes et commandes en espagnol

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 16 — Essai et publication 0.18.0

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 17 — Message 0.18.0 au testeur

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 18 — Clore l'idée

- **Fait** : 
- **Pièges** :
- **Relais** :
