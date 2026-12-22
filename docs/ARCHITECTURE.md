# Architecture de Scriibe

Ce document fixe l'architecture visée. Le comportement fonctionnel est celui de [Scribe](https://github.com/scarou/scribe) (macOS) ; ce document ne le redécrit pas, il dit comment le reproduire sur trois systèmes avec un seul code.

## 1. Le parcours d'une dictée

```
touche appuyée ─► micro (mono 16 kHz) ─► touche relâchée
      ─► transcription (Whisper local ou Deepgram)
      ─► corrections de texte (signes dictés, listes, dictionnaire)
      ─► mise au propre (modèle + mode, garde-fou)  [ou texte brut si échec]
      ─► typographie française
      ─► collage dans l'appli active, presse-papiers remis
```

Ce n'est **pas** du streaming : la transcription part au relâchement. La mise au propre par un modèle de langage est le cœur de la valeur (modes, garde-fou, traduction à la volée).

## 2. Découpage

```
scriibe/
├─ crates/
│  ├─ core/        logique de texte pure : aucune dépendance système, aucun réseau
│  ├─ engines/     whisper-server, llama-server, clients Deepgram / OpenRouter / LM Studio / Ollama
│  ├─ platform/    interface par système + une implémentation par système (+ faux pour les tests)
│  ├─ pipeline/    le chef d'orchestre : touche → micro → transcription → mise au propre → collage → historique
│  └─ cli/         `scriibe` : l'exécutable (icône de notification, serveur local de l'interface, fenêtre Tauri sous Windows, sous-commandes de diagnostic)
├─ ui/             interface web Svelte 5 + TypeScript : Tableau de bord, Historique, Modes, Dictionnaire, Réglages, Installation, Banc d'essai, Mise à jour, Journal, Aide
├─ fixtures/       cas de référence JSON tirés de Scribe
└─ docs/
```

### `crates/core` (pur, testable partout)

Signes dictés et listes, remplacements du dictionnaire, tolérance aux variantes de Whisper, typographie française, garde-fous (`acceptsCleanup`, `acceptsTranslation`), modes et construction des prompts, historique et purge (avec les totaux par jour). Aucune entrée-sortie : des fonctions de texte et des structures de données. C'est la partie qu'on porte avec le plus de soin et qu'on teste le plus.

### `crates/engines`

Gère les processus `whisper-server` et `llama-server` (`EngineServer` : démarrage partagé entre les appels, attente de « prêt », arrêt, libération au repos, reprise sans assistant MTP si l'option est refusée) et les clients (`Deepgram`, `Transcriber`, `Cleaner` pour OpenRouter, LM Studio, Ollama et llama.cpp : requêtes, préchauffage, repli en Simple, garde-fous). Même principe que Scribe : les moteurs de modèles restent des processus séparés. Cela donne le même code sur les trois systèmes, les binaires CUDA, Vulkan et Metal déjà disponibles, et le déchargement de la mémoire.

### `crates/pipeline`

Port de `DictationController.swift` : appui → préchauffage (Whisper, modèle de mise au propre) → enregistrement → relâchement → transcription → filtre des phrases inventées → corrections (dictionnaire, signes dictés, listes) → traduction ou mise au propre (ou repli sur le texte brut) → typographie → collage → historique ; autre touche = annulation ; Maj ajoutée = traduction. Il ne connaît le système que par les traits de `platform` et les moteurs par `engines`. `Controller::handle_key` reçoit les événements du clavier, `tick` est appelé à intervalle régulier (alerte de micro muet, préchauffage différé de la traduction).

### `crates/platform`

Une interface (trait) par fonction dépendant du système, et une implémentation par système, choisie à la compilation (`platform::system()`). Les systèmes pas encore pris en charge ont des implémentations « pas encore pris en charge » qui compilent partout ; `platform::testing` fournit des faux (micro, collage, indicateur…) pour tester le chef d'orchestre. Le traitement du son (mélange des canaux, passage à 16 kHz, niveau, WAV), la traduction des codes de touche de Windows et le stockage (dossier de données, réglages relus quand le fichier change, historique, journal) sont communs et testés sur les trois systèmes. Le code Windows (`windows/`) est vérifié à la compilation par la CI et à la main sur un PC.

| Fonction | Windows | macOS | Linux |
|---|---|---|---|
| Touche globale (appui, relâchement, autre touche, modificateur) | hook clavier bas niveau | tap d'événements CoreGraphics (écoute seule) | X11 ; Wayland : portail ou repli |
| Collage + presse-papiers remis | `SendInput` Ctrl+V | `CGEvent` ⌘V | X11 : XTest ; Wayland : repli copie seule |
| Micro | WASAPI (`cpal`) | CoreAudio (`cpal`) | PipeWire / PulseAudio (`cpal`) |
| Pause des médias | sessions audio + touche média | processus audio CoreAudio | MPRIS (D-Bus) |
| Secrets (clés d'API) | Gestionnaire d'identifiants | Trousseau | Secret Service |
| Icône + indicateur | zone de notification, fenêtre toujours au premier plan sans focus | barre des menus | zone de notification (si disponible) |
| Dossier de données | `%APPDATA%\Scriibe` | `~/Library/Application Support/Scriibe` | `~/.local/share/scriibe` |

Le cœur ne connaît pas cette couche : il reçoit du texte et rend du texte.

## 3. Cas de référence (`fixtures/`)

La confiance dans le portage vient de là. Les cas de `Checks.swift` (typographie, filtre Whisper, garde-fous, signes dictés, touches, fichiers) sont extraits en JSON :

```json
{ "id": "typography-007", "name": "heure « 19h » → « 19 h »", "line": 34, "fn": "french_typography",
  "args": { "text": "Je serai là vers 19h, on dîne." }, "expected": "Je serai là vers 19\u00a0h, on dîne." }
```

Le format complet, la liste des fonctions et les outils de vérification sont décrits dans [`fixtures/README.md`](../fixtures/README.md) ; ce qui reste à reprendre est dans [`fixtures/A_FAIRE.md`](../fixtures/A_FAIRE.md).

Le cœur Rust doit les passer **à l'identique** (399 cas dans 17 fichiers : 376 sont rejoués par `cargo test`, 14 attendaient l'interface, 9 concernent le mode Amusant, abandonné). Le Swift sert d'oracle ; un écart voulu se documente dans `docs/ECARTS.md`, jamais en modifiant un cas en silence. Les cas qui dépendent d'un modèle (`--cleantest`) ne sont pas des tests automatiques : ils servent de mesures, comme dans Scribe.

## 4. Interface

**Depuis S04 (étape 6)** : une **fenêtre Tauri 2** (WebView2 sous Windows) affiche une interface **Svelte 5** (`ui/`, Vite, TypeScript) que sert le petit serveur local de `crates/cli` (`tiny_http`, 127.0.0.1, port libre, adresse à jeton secret, contrôle de l'en-tête `Host`). L'interface construite (`ui/dist`) est **embarquée** dans `scriibe.exe` (`rust-embed`) : la mise à jour par l'interface (un seul exécutable) marche comme avant. Le Rust garde la logique et l'état ; l'interface affiche et envoie des requêtes (`api/…`). Choix : une seule API pour la fenêtre et pour un navigateur, ce qui permet de contrôler l'interface par captures depuis une session cloud ; les commandes Tauri (IPC) viendront pour ce qu'une page ne sait pas faire (fenêtre d'indicateur transparente sans focus, choix de fichier).

- `window.rs` (Windows) : la boucle de Tauri tourne dans son propre fil (`any_thread`), le fil principal garde la boucle de messages de l'icône et du crochet clavier ; fermer la fenêtre ne quitte pas Scriibe ; l'icône (« Ouvrir Scriibe ») la rouvre ; si WebView2 manque, l'interface s'ouvre dans le navigateur. Les autres systèmes gardent le navigateur jusqu'à leur étape (7).
- Le menu de l'icône (`platform::tray_menu`, branché par `cli::tray_source`) relit les réglages deux fois par seconde ; les sons sont synthétisés (`platform::sounds::synth`, joués par `PlaySoundW`) ; la boîte « Choisir un fichier… » est `windows::file_dialog` (route `api/pick-file`).
- Pages : Tableau de bord (chiffres, test de frappe, assistant de premier lancement), Historique, Modes, Dictionnaire, Réglages, Installation, Banc d'essai (passages gardés, comparaison), Mise à jour, Journal et rapport, Aide.
- Logique d'interface testée sans écran : `ui/src/lib/*.test.ts` (Vitest), dont le rejeu de `fixtures/ui_logic.json` ; `npm run check` (svelte-check) ; la CI construit l'interface avant `cargo`.
- Réglages : `settings.json`, même format que Scribe, plus quelques clés propres à Scriibe (`llamaDevice`, `llamaIdleMinutes`, `setupDone`) ; l'API les change par fusion de clés (`POST api/settings`).
- Scribe (Mac) garde son interface SwiftUI ; l'indicateur de dictée de Scriibe reste l'icône de la zone de notification jusqu'à sa fenêtre à part (transparente, sans focus).

## 5. Points durs connus

- **Touche de dictée** : Option droite (macOS) est AltGr sur un clavier AZERTY sous Windows. Le choix de la touche par défaut est propre à chaque système, et les touches de modification seules demandent un hook maison.
- **Collage** : bloqué dans les fenêtres lancées en administrateur sous Windows ; Wayland interdit l'injection de touches sur la plupart des compositeurs.
- **Performances** : les temps de Scribe (0,3 à 0,6 s) viennent d'un M1 Max. Sans carte graphique, `large-v3-turbo` est lent : il faudra proposer des modèles par niveau de machine.
- **Mode Amusant (schtroumpf)** : dépendait de `NaturalLanguage` (Apple) ; **abandonné** en S05 (décision de l'auteur : fonctionnait mal, apportait peu).
- **WebView** : WebKitGTK (Linux) se comporte différemment de WebView2 (Windows) et de WKWebView (macOS) ; tester l'interface sur les trois.

## 6. Décisions

| Décision | Choix | Date |
|---|---|---|
| Langage et cadre | Rust + Tauri 2, interface web | 2026-10-25 |
| Moteurs de modèles | processus externes appelés en HTTP (pas de `whisper-rs`) | 2026-10-25 |
| Version Mac actuelle | gardée inchangée, version de référence | 2026-10-25 |
| Dépôt | séparé de Scribe, privé puis public, licence MIT | 2026-10-25 |
| Ordre des systèmes | Windows → macOS → Linux X11 → Linux Wayland (bêta) | 2026-10-25 |
| Expressions régulières | `fancy-regex` (assertions arrière et groupes atomiques, que le moteur `regex` n'a pas) ; pas d'assertion arrière de longueur variable : on l'écrit en plusieurs assertions de longueur fixe | 2026-10-25 |
| Reconnaissance de la langue (garde-fou de la traduction) | trait `LanguageGuesser` ; implémentation `lingua` (français + 5 langues), fonction `language-detection` du cœur, activée par défaut (≈ 25 Mo de modèles) | 2026-10-25 |
| Calendrier | passé à chaque appel (`Calendar<Tz>`) : le cœur ne lit pas l'horloge du système | 2026-10-25 |
| Intégration continue | GitHub Actions sur Linux, Windows et macOS à chaque envoi | 2026-10-25 |
| Réseau et processus des moteurs | appels **bloquants** (`ureq`, pas de moteur asynchrone) sur des fils de travail ; HTTP, processus, horloge, journal et clés derrière des traits (`Http`, `Spawner`, `Clock`, `Log`, `Secrets`) pour tout tester avec un monde simulé (`FakeWorld`) | 2026-10-25 |
| Moteurs optionnels (idée) | Kyutai STT (`stt-1b-en_fr`, en continu) pour Mac (MLX) et PC NVIDIA, Whisper gardé pour les machines sans carte graphique ; serveur WebSocket à part | 2026-10-26 |
| Touche de dictée sous Windows et Linux | Ctrl droit, Maj en plus pour traduire (AZERTY : AltGr est Ctrl gauche + Alt droite pour Windows, jamais confondu avec Ctrl droit) | 2026-10-25 |
| Premier jalon de l'étape 5 | exécutable en ligne de commande avec icône de notification, avant la fenêtre Tauri | 2026-10-25 |
| Tâches de fond du chef d'orchestre | trait `Executor` (fils en réel, exécution immédiate ou manuelle dans les tests) | 2026-10-25 |
| Cadre de l'interface web | Svelte 5 + Vite + TypeScript (`ui/`), servie par le serveur local de `crates/cli` et affichée dans une fenêtre Tauri 2 | 2026-10-27 |
| Retrouver un serveur resté d'une session précédente | `sysinfo` (lignes de commande des processus), à la place de `pkill`, qui n'existe pas sous Windows | 2026-10-25 |
| Mises à jour vérifiées | manifeste signé Ed25519 (minisign) dans chaque Release, vérifié par `minisign-verify` avant toute installation ; le bloc `installers` porte la taille et le SHA-256 des installateurs (Mac : `Scriibe-macos.dmg`, construit par `tools/faire_dmg_macos.sh`, même application que le zip ; Windows : `Scriibe-windows-setup.exe`, `packaging/windows/scriibe.nsi` ; Linux : `installer-scriibe-linux.sh`, somme du zip en dur, `tools/generer_installeur_linux.sh`), ignoré par la mise à jour intégrée ; deux clés publiques compilées (courante, secours) ; règles dans la section 7 | 2026-11-29 |

À trancher : la gestion de Wayland ; la langue de l'interface au-delà du français.

## 7. Clés de signature des mises à jour

Les clés publiques acceptées sont compilées dans `crates/cli/src/web/manifest.rs` (`KEY_CURRENT`, `KEY_BACKUP` ; `KEY_TEST` seulement avec la fonctionnalité `depot-essai`). Aucune clé n'est acceptée à l'exécution. Clés privées : la courante sur le Mac de l'auteur (mot de passe), la secours rangée ailleurs, séparément ; jamais dans le dépôt, iCloud, `~/Documents` ni un secret GitHub.

**Ajouter ou remplacer une clé** (rotation planifiée, ou clé perdue ou volée) :

1. Créer la nouvelle paire avec `minisign -G` sur le Mac de l'auteur (mot de passe), ranger la clé privée comme celle qu'elle remplace.
2. Ajouter sa clé publique à `manifest.rs` (le test `the_published_program_trusts_only_the_two_real_keys` et `tools/verifier_sans_essai.sh` suivent) dans une version **signée par une clé que les installations actuelles acceptent** : c'est elle qui apporte la nouvelle clé aux Scriibe installés.
3. Retirer l'ancienne clé dans cette même version si elle est perdue ou volée (publiée au plus vite, signée par l'autre clé), ou dans une version suivante si la rotation est planifiée.
4. Ne jamais garder plus de deux clés de production acceptées à la fois ; noter le changement (identifiant de clé, date) dans `CHANGELOG.md`.

Perte des deux clés : plus aucune mise à jour intégrée ; il faut une installation à la main d'une version qui porte de nouvelles clés.

## 8. Données relues par une version plus ancienne

Règle de conception : **ajouter une clé ne change jamais le sens d'une clé existante et ne change pas `schemaVersion`** ; changer le propriétaire d'une clé (`COMPUTER_KEYS` ↔ `USER_KEYS`) oblige à monter `schemaVersion` ; on ne monte `schemaVersion` que pour un changement de structure qu'une version plus ancienne lirait de travers.

Les six fichiers de données (`settings.json`, `profile.json`, `ui-state.json`, `history.json`, `history-totals.json`, `dictionary.json`) sont écrits **à partir du JSON du disque** (`crates/platform/src/preserve.rs`), jamais de leurs seules valeurs typées : clés inconnues, valeurs illisibles non changées, éléments de liste illisibles et champs inconnus d'un élément (modes, entrées d'historique, corrections) survivent à une réécriture par une version plus ancienne. Est « changé » ce qui diffère de ce que la page a reçu (la valeur typée relue du disque). Conséquence pour tout nouveau champ : le lire et l'écrire par le chemin existant suffit ; ne jamais réécrire un de ces fichiers par `serde_json::to_string(&valeur_typée)` directement.

## 9. Le veilleur de mise à jour

Après l'échange des programmes, c'est **l'ancienne version**, lancée depuis son fichier mis de côté (`scriibe.exe.old`, `scriibe.old`, `Scriibe.app.old/Contents/MacOS/Scriibe`) avec `scriibe veiller-mise-a-jour --attendre <pid>`, qui lance la nouvelle et la surveille ; seul un processus extérieur peut constater qu'une version ne démarre plus. L'automate est `crates/platform/src/watcher.rs` (`Watcher::watch`, tout le système derrière `Ports`, horloge de `scriibe_engines::runtime`) ; l'état est `mise-a-jour.json` (`crates/platform/src/pending_update.rs`, dossier de données).

- Phases : `attente` (écrite par l'ancienne version après l'échange, avec les chemins des deux programmes, le schéma changé ou non et le nom de l'instantané) → `demarree` (écrite par la nouvelle) ou `retournee` / `abandonnee` (écrites par le veilleur). Le PID de la nouvelle version (`mark_alive`) est écrit **dès l'entrée dans `commands::run`** : c'est le premier signe de vie, le chronomètre de 90 s part de là ; `mark_started` n'est écrit qu'après le serveur de la page, les réglages, la fenêtre, l'icône et le crochet clavier (Mac et Linux : fin du `setup` de Tauri ; Windows : juste avant `host.run()`).
- Règle à ne pas casser : **« démarrée » s'écrit avant le chargement des modèles** (qui peut être long) et **après** tout ce qui peut empêcher l'utilisateur de dicter. Ajouter un jalon de démarrage (nouvelle pièce indispensable) = le placer avant `announce_started` (`crates/cli/src/commands.rs`).
- Un seul retour automatique par version (`refusees`) ; une version refusée n'est plus proposée par la vérification automatique, sauf une plus récente (`auto_check_skips`). Une réinstallation n'a pas de veilleur (`Relaunch::Plain`).
- Tout renommage de l'échange et du retour passe par `watcher::rename_retry` (Windows : 8 essais, délai doublé de 250 ms à 4 s) puis `fsync_parent` (Unix).

## 10. Verrou des moteurs et catalogue des versions

`engines.lock.json` (**format 2**) décrit, par moteur (`whisper`, `llama`), la version **par défaut** (le haut de l'entrée : celle que l'étape de mise à jour installe) et un `catalogue` des autres versions testées (au plus 3 versions par moteur, par défaut comprise ; jamais de variante CUDA au catalogue). `tools/signer_manifeste.sh` en recopie le bloc `engines` dans le **manifeste signé** (`tools/engines_manifeste.jq`) : **le catalogue d'un Scriibe installé est le manifeste de sa propre version**, aucune liste n'est lue ailleurs, et une version vue ailleurs n'entre pas au catalogue. Seule exception, sur demande de l'utilisateur : « Installer » sur la veille (`engines/upstream.rs`, voir `docs/ECARTS.md` du 2026-12-18), hors manifeste et marquée non vérifiée.

- Version : `version` est l'identifiant Scriibe (`[A-Za-z0-9._]`, sans tiret : le tiret sépare la variante dans `engines/<id>/<version>-<variante>/`) ; `tag` l'étiquette de la release amont ; `upstream` le dépôt, parmi `ggml-org/llama.cpp`, `ggml-org/whisper.cpp`, `unslothai/llama.cpp` (liste fermée dans `managed::UPSTREAMS` et dans les scripts) ; `label` le texte affiché ; `added` la date d'entrée au catalogue. `recommended` (`null` ou `{date, by, note}`) n'existe qu'en haut du moteur : la version recommandée est toujours la version par défaut, et elle ne change que par une version de Scriibe.
- Fichier : `from: upstream` (zip de l'amont recopié tel quel ; **taille et SHA-256 épinglés**, relevés sur l'API GitHub) ou `from: ci` (fabriqué par `release-moteurs.yml` : whisper compilé depuis `commit`, llama remballé depuis l'archive `source`). Un fichier amont dont le nom change d'une version à l'autre (`whisper-bin-x64.zip`) porte `asset` (nom amont) et `name` (nom unique dans la Release de Scriibe). Tous les `name` du verrou sont distincts.
- Compatibilité : le haut de chaque moteur garde le sens et les champs du format 1 (`lifecycle`, `version`, `files`) ; une Scriibe plus ancienne qui lit le manifeste d'une version plus récente ignore `catalogue`, `tag`, `upstream`, `label` et `recommended` (test `lock.rs`). Le `format` du manifeste reste 1.
- Lecture : `managed::parse_engines` range la version par défaut dans `Engines::list` (ce que la mise à jour parcourt) et les autres dans `Engines::catalogue` ; `Engines::version(id, v)` ne rend que ce que le manifeste contient. Une entrée illisible, en double, d'un dépôt hors liste ou « recommandée » hors du haut du moteur est ignorée avec sa raison, jamais une erreur.
- Ajouter une version : `tools/ajouter_version_moteur.sh <moteur> <dépôt amont> <étiquette> [libellé]` lit la release sur l'API GitHub (noms, tailles, `digest` SHA-256 ; **rien n'est téléchargé**) et écrit l'entrée ; la CI retélécharge, compare aux sommes épinglées et essaie `--help` sur les trois systèmes ; relire le verrou, puis publier avec la version de Scriibe suivante. Retirer une version : la supprimer du verrou.
- Un zip n'est décompressé que si sa taille et son SHA-256 sont ceux du manifeste (`engine_update::check_zip`) ; le programme décompressé n'est repris que tant que sa somme est celle de la marque `.scriibe-verifie.json` (`is_verified`).

### Installer à côté, mettre en service, revenir

- **Installer** (`engine_update::install_beside`) : place libre contrôlée d'abord (zip × 3 + 200 Mo, `NO_SPACE`), puis téléchargement, taille et SHA-256 du manifeste avant toute décompression, décompression dans `.essai-<dossier>`, marque, renommage en dossier versionné. Aucun dossier en service, précédent ou mis de côté n'est remplacé ; une erreur ne laisse rien. La version devient la « installée » (`etat.json`, clé `installee`, une seule : la précédente est nettoyée).
- **Mettre en service** (`put_in_service`) : seulement une version installée et vérifiée ; essai complet, moteur arrêté d'abord (jamais pendant une dictée), puis bascule, version quittée gardée en « précédente ». `engines/choix.json` (`{"llama": "b12977"}`) note le choix quand la version n'est pas celle par défaut ; la version par défaut l'efface. `install_and_put_in_service` fait les deux (« Revenir à la version par défaut » la retélécharge si besoin).
- **Mise à jour de Scriibe** : `target_for_update` garde la version choisie si le nouveau manifeste la contient pour le système et la variante, sinon prend la version par défaut (ligne au journal).
- **Marque** `.scriibe-verifie.json` : zip, programme et taille + SHA-256 de **chaque fichier**. Avant chaque démarrage d'un moteur géré (`Launcher::verify_binary`), tout fichier doit avoir sa somme et aucun exécutable (`.exe .dll .dylib .so …`) ne doit avoir été ajouté, sinon pas de lancement (`MODIFIED`). Une ancienne marque est acceptée si le programme est conforme, puis réécrite ; un dossier sans marque n'est pas jugé.
- **Tester** (`engines::compare`, route `web/engines_test.rs`) : les requêtes de la dictée (prompt du mode Simple, température 0, `max_tokens` de la dictée) passent par la version en service puis par la version testée, chacune dans son serveur sur un port de réserve, avec le même modèle et les mêmes options ; une chauffe non comptée, puis chaque phrase ; un seul moteur chargé à la fois ; refusé pendant une dictée, et le test s'arrête après la phrase en cours si une dictée commence (résultat partiel). Whisper : trois prises lues au micro, gardées **en mémoire** seulement. Aucune bascule, aucune écriture (un test du dépôt interdit `write_choice`, `switch`… dans ce module) ; le résultat reste en mémoire jusqu'à la fermeture. Routes : `api/engines/test/{state,start,clear,record/start,record/stop}`.
- **Veille** (`engines::watch`, `api/engines/watch`) : un clic, GET sur l'API des releases de GitHub (5 requêtes au plus, 2 Mo par réponse, seuls tag, date, `prerelease`, adresse et la ligne « Nightly build » sont lus), gardé une heure, lecture seule. Refusée **avant** toute requête en « hors ligne strict », même avec un résultat gardé. Le client passe par le trait `Http` : les tests comptent les requêtes.
- Interface locale : `POST api/engines/versions {id}` liste les versions du catalogue livré et leur état ; l'installation passe par `api/downloads/start` avec l'identifiant `programme@version` (installée et mise en service) ou `programme@version#a-cote` (installée à côté seulement). `POST api/engines/uninstall {id, version}` rend l'aperçu d'une suppression (place libérée, version précédente ou non) ou son refus ; avec `confirmed: true`, supprime définitivement la version (`engine_update::uninstall_version` : jamais celle en service ni celle mise de côté par une mise à jour de Scriibe, ni un lien symbolique, ni pendant une dictée, un test ou une installation).
