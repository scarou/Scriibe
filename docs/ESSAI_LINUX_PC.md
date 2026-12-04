# Consignes pour une session Claude lancée SUR le PC Linux de l'auteur

Fichier écrit le 03/11/2026 par la session « Version Linux » du Mac, pour la session Claude Code qui tourne **sur le PC Linux** (HP ProBook 450 G6, Ubuntu 26.04.1, bureau GNOME en **Wayland** ; Xfce en X11 est installé en plus). Les deux ordinateurs sont séparés : **L'auteur ne peut rien copier d'un PC à l'autre** et ne comprend ni le jargon ni les chemins abrégés. Lis d'abord `CLAUDE.md` (règles du projet) et `docs/ESSAI_LINUX.md`.

## Règles de conduite avec l'auteur

- Une étape à la fois, une seule question courte par message, en français simple. Fais toi-même tout ce qui est faisable (commandes, lecture des journaux, installation) ; ne lui demande que ce que lui seul peut faire (mot de passe `sudo`, cliquer, tenir la touche et parler). Il ne doit jamais retaper une commande : lance-les toi-même.
- **Principe de l'auteur : le logiciel doit s'adapter à son environnement, pas l'inverse.** La cible finale est donc **GNOME Wayland sur Ubuntu 26.04** (pas besoin de changer de bureau). Xfce/X11 ne sert qu'à vérifier que le reste de la chaîne marche.
- Rien n'est téléchargé sans son accord (annonce la source et la taille). Pas de publication de Release.

## Ce qui existe déjà (voir `CHANGELOG.md`, `docs/ESSAI_LINUX.md`)

- Couche X11 (`crates/platform/src/linux/`) : touche globale par XInput2 (Ctrl droit par défaut), collage (presse-papiers + Ctrl+V par XTest), micro `cpal` (ALSA), sons, pause des médias. **Rien de cela n'a jamais été essayé sur un vrai bureau.** Wayland est refusé avec un message.
- La page de Scriibe s'ouvre dans le navigateur (pas d'icône, pas de fenêtre propre).
- Moteurs : l'onglet Installation (Réglages → Moteurs) propose sous Linux `whisper-server (Linux)` et `llama-server (Linux, processeur)`, fichiers que `release-linux.yml` ajoute à chaque Release. **Ils ne sont dans une Release qu'à partir de la prochaine version publiée** (la Release v0.2.2 n'a que `scriibe-linux-x64.zip`, sans ces cartes) : pour l'essai, **compile Scriibe depuis les sources** sur ce PC.

## Étapes

1. **Compiler** (le Mac a déjà tout vérifié ; CI verte sur les trois systèmes) : `git clone https://github.com/scarou/Scriibe`, installer ce qui manque (`build-essential`, `libasound2-dev`, `git`, `curl`, Rust par rustup, Node 22), puis `cd ui && npm ci && npm run build`, `cargo build --release -p scriibe-cli`. Demande son mot de passe à l'auteur une seule fois pour les `sudo`. Annonce la taille des téléchargements.
2. **Lancer** `target/release/scriibe lancer --sans-navigateur` avec le journal redirigé dans un fichier que **tu** lis ; ouvre la page dans le navigateur. Les lignes `ALSA lib pcm_dsnoop… unable to open slave` sont (a priori) du bruit de `cpal` : vérifie que le micro s'ouvre vraiment (Réglages → Mesures et essais).
3. **Moteurs** : demande à l'auteur de cliquer sur les cartes de téléchargement (si elles ne trouvent rien parce qu'aucune Release ne les porte encore, compile `whisper-server` toi-même : `docs/ESSAI_LINUX.md`, section « Compiler `whisper-server` soi-même »). Choisir Whisper ; la mise au propre peut rester éteinte au premier essai.
4. **Essai en session Xfce/X11** (déconnexion puis roue dentée de l'écran de connexion → « Xfce Session ») : Ctrl droit maintenu, une phrase dans un éditeur de texte, relâcher. Note chaque résultat dans `docs/ESSAI_LINUX.md` (section « Résultats ») et chaque piège dans `docs/PIEGES.md`.
5. **Wayland (GNOME)**, le vrai objectif : étudie ce que le bureau offre, *sur place* (c'est le seul endroit où on peut le tester) : portail `org.freedesktop.portal.GlobalShortcuts` (signaux `Activated` / `Deactivated` = appui / relâchement ; GNOME 48+), portail `org.freedesktop.portal.RemoteDesktop` (`NotifyKeyboardKeycode` pour coller), repli « copie seule » (le texte reste dans le presse-papiers). Écris un module `crates/platform/src/linux/wayland.rs` derrière l'interface existante (`crates/platform`), crate `ashpd` ou `zbus`. La combinaison « Ctrl droit seul » ne sera probablement pas permise par le portail : prévois de la choisir dans la fenêtre de GNOME et de l'expliquer dans la page. Pas de logique système dans `crates/core`.
6. Règles du projet avant tout commit : `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, et dans `ui` : `npm run check && npm test && npm run build`. Tout texte de la page passe par `t('…')` avec sa traduction dans `ui/src/lib/locales` ; `Help.svelte` ↔ `HelpEn.svelte` ; guides `.md` ↔ `.en.md`.

## Pousser le travail

Les commits se font à l'identité de l'auteur (déjà réglée dans Git sur la machine ; ne jamais écrire l'adresse dans un fichier du dépôt), message court en français, ligne `Co-Authored-By`. Pour pousser, il faut que GitHub reconnaisse ce PC : propose à l'auteur `gh auth login` (navigateur, un code à saisir : c'est le seul « copier » qu'il aura à faire) et pousse sur une **branche `linux-pc`**, pas sur `main`. La session du Mac relira cette branche. Si l'auteur préfère ne pas connecter GitHub, laisse les commits en local et résume en quelques lignes, à lui lire à voix haute, ce qui marche et ce qui bloque.

## Sélection (tâche 5 du découpage « recoller Linux », essai du 04/12/2026)

PC : HP ProBook 450 G6, Ubuntu 26.04.1, GNOME 50.1 (Wayland). Code : `main` à `af9994a` (tâches 1 à 4) envoyé par `git bundle` sur la branche `essai-selection-linux` du PC (`main` du PC intact), compilé sur le PC ; build d'essai final `6afb49e`. `fmt`, `clippy -D warnings` et `cargo test --workspace` sur le PC (build `6afb49e`) : réussis (nombre de tests non relevé par `pilote`). Verdicts : ✅ vu à l'écran par l'auteur (et journal), ❌ échec, — non joué.

### Wayland (GNOME, session de l'auteur)

| Cas | Éditeur de texte | LibreOffice Writer | Firefox (zone de texte) |
|---|---|---|---|
| Dictée sur sélection (remplacée, sans majuscule ni point final) | ✅ journal « sur une sélection » | ✅ | ✅ |
| Presse-papiers d'origine rendu (repère copié avant) | ✅ | ✅ (essai propre) | ✅ |
| Commande « mettre entre guillemets » (sélection de 36 signes lue) | ✅ | — | ✅ |
| Reformulation (« rends cette phrase plus formelle », llama.cpp Qwen 1,5 Md) | ❌ puis ✅ après correction 1 | ✅ | ✅ |
| Gras, italique | sans objet (texte brut) | ✅ | — (zone brute, Ctrl+B ouvre les marque-pages) |
| Souligné | sans objet | ❌ puis ✅ après correction 3 | — |
| « Mes commandes » (exposant, Ctrl+Maj+P) | — | ✅ | — |
| Enregistrer une sauvegarde (portail) | ✅ (page ouverte dans Firefox) | | |
| Restaurer une sauvegarde (sélecteur) | ❌ puis ✅ après correction 4 : boîte ouverte, aperçu « ce que la restauration va remplacer », annulé sans restaurer | | |

### X11 (fenêtre Xephyr + xfwm4 : GNOME 50 n'a plus de session X11, voir `docs/SELECTION_LINUX.md`)

| Cas | Éditeur de texte |
|---|---|
| Dictée sur sélection remplacée | ✅ |
| Presse-papiers rendu après dictée, puis après reformulation | ✅ |
| Commande « mettre entre guillemets » (touche de commande X11 = Ctrl gauche tenu avec Ctrl droit) | ✅ |
| Reformulation | ✅ (avec gestionnaire de fenêtres ; sans lui l'appli est « Inconnue » et la reformulation est refusée : limite de l'essai, pas d'une vraie session X11) |

Non joués : Writer et Firefox sous X11 (applis snap, ne s'ouvrent pas sur Xephyr, voir `SELECTION_LINUX.md`) ; Chromium, applis Qt, terminaux ; la restauration n'a pas été confirmée jusqu'au bout (seul le sélecteur et l'aperçu comptaient). Arrêt voulu par l'auteur : pas d'autres variantes.

### Preuves

Journal du PC (jamais le texte) : `collage: … sur une sélection`, `commande: entourer.guillemets (sélection : 36 signes)`, `commande: reformulation collée (…)`, `commande: format.gras/format.italique (…)`. Écran : constaté par l'auteur à chaque étape ; deux captures par sous-agent (`pilote verifier`, effacées) ont montré qu'aucune boîte de fichier n'était ouverte pendant l'échec 4.

### Corrections (commits locaux « Tâche 5 : »)

1. `88446e5` : reformulation refusée sous Wayland (« l'application a changé »), car l'appli y est toujours « Inconnue » ; `ForegroundApp::can_tell()`, test `under_the_command_key_a_rewrite_works_where_the_system_cannot_tell_the_application`. Écart noté dans `docs/ECARTS.md`.
2. `3a2397c`, `70ca3d9` : le premier build Linux de `file_dialog.rs` ne compilait pas (`ashpd::desktop::ResponseError`).
3. `eecd5aa` : Whisper small entend « Maître en soulignée » ; phrases de `format.souligne` complétées (« mettre/mets en soulignée », « maître en souligné/soulignée », « en souligné/soulignée »), cas dans `commands_301`.
4. `6afb49e` : sélecteur de fichier Linux, une seule boucle `tokio` pour tout le processus. Une boucle jetable par appel laissait « Enregistrer sous » marcher et « Restaurer » muet (aucune boîte ni erreur, page figée sur « Lecture… »).

### Ajouts (demandes et constats en cours d'essai)

- « Mettre en barré » n'est pas un préréglage (retiré sur Mac) : rien à porter ; l'essai de « Mes commandes » a utilisé « mettre en exposant ».
- Remarque de l'auteur : une seule instance de Scriibe et un seul jeu de scripts pendant un essai ; trop de relances ont brouillé deux essais (voir « Pièges »). Aucune nouvelle fonction demandée.
- Constat, pas de code : un presse-papiers **vide** au départ garde le dernier texte collé (aussi sous Windows : `clear_if_empty` seulement pour les extraits), y compris la sélection entourée de guillemets. Ligne de carnet proposée.
- Constat : une commande mal entendue par Whisper (consigne de ≤ 25 mots) devient une reformulation qui remplace la sélection (vu : « quatrième » remplacé par 53 signes). Ctrl+Z la retire. Ligne de carnet proposée avec l'essai du modèle `ggml-large-v3-turbo-q8_0` (déjà sur le PC) à la place de `small`.

### Pièges

- Relancer Scriibe vide le presse-papiers (Scriibe le tient) : ne pas relancer entre la copie du repère et son contrôle. Deux « presse-papiers perdus » de cet essai venaient de là.
- Le build d'essai réécrit `~/.local/share/applications/fr.scriibe.Scriibe.desktop` (Exec vers `target/release`) : copie de sauvegarde avant, remise après, Exec vérifié sur `~/scriibe/scriibe`.
- Lancement par SSH sous Wayland : variables de `systemctl --user show-environment` plus `XAUTHORITY=/run/user/1000/.mutter-Xwaylandauth.*`, sinon « Failed to initialize gtk ». Éditeur de texte à une instance : pour l'ouvrir dans Xephyr, `dbus-run-session`.
- X11 : seule la touche de commande par défaut (Ctrl gauche) marche, les touches personnalisées sont lues seulement sous Windows et Mac ; réglage lu au démarrage.
- Un portable n'envoie pas F9 sans Fn : choisir des touches qui existent.
- Restes sur le PC : branche `essai-selection-linux` dans `~/Scriibe` (pour la tâche 6, même build), fichier `~/Bureau/scriibe-sauvegarde-2026-12-04.scriibe.json` (contient l'historique de l'essai), historique de dictées d'essai dans Scriibe. Rien d'autre : scripts, fichiers d'essai et sauvegardes supprimés, `.desktop` et réglages (moteur de mise au propre « aucun ») remis.

## Rattrapage (tâche 6 du découpage « recoller Linux », essai du 04-05/12/2026)

Même PC et même build que la tâche 5 (`essai-selection-linux`, build `6afb49e`, GNOME 50.1 Wayland), Scriibe lancé à la main depuis `target/release` sur les données de l'auteur. Verdicts : ✅ vu à l'écran par l'auteur, 🔎 lu par D-Bus ou par l'API sur le PC, ✔ soldé sur pièces d'un essai antérieur, ⏸ non fait (arrêt voulu par l'auteur).

| Ligne du carnet | Point | Verdict | Preuve |
|---|---|---|---|
| 12/11 | Aide : sommaire fixe en grande fenêtre | ✅ | auteur |
| 12/11 | Aide : bande en haut sous 860 px, qui reste en haut au défilement | ✅ | auteur |
| 12/11 | Aide : remontée en haut de la rubrique au clic | ✅ | auteur |
| 12/11 | Aide en anglais (interface en anglais, rubriques, sommaire) | ✅ | auteur, langue réglée par l'API puis remise sur « auto » |
| 12/11 | Coche du menu de l'icône (« Simple » coché, passe sur « Soutenu » au clic) | ✅ 🔎 | auteur ; D-Bus `dbusmenu` : `toggle-state` suit le mode, page→menu et menu→page, re-clic sur le mode coché sans décocher, mode conservé après redémarrage |
| 13/11 | Dictée et raccourci du portail après réinstallation | ✔ | journal du PC : dictées collées avant et après (tâche 5, build identique ; 00:11 : 41 signes) ; jeton `remote_desktop` présent dans `portail-wayland.json`. L'auteur a refusé de la refaire (« déjà vérifiée des dizaines de fois ») |
| 17/11 | Surlignage de l'Aide dans WebKitGTK (« backup » surligné, résultat qui mène au passage, « zzzqq » sans résultat) | ✅ | auteur |
| 17/11 | Anglais à l'écran | ✅ | auteur (voir Aide en anglais) |
| 17/11 | Exports : utilisateur (743 octets, `kind: profile`), commandes (361 octets), mode (430 octets) | ✅ 🔎 | boîte « Enregistrer » du portail vue par l'auteur à chaque fois ; fichiers relus (type, contenu) |
| 17/11 | Imports : commandes et mode (chemin tapé, aperçu puis application), utilisateur (aperçu, nouvel utilisateur créé « Essai rattrapage ») | 🔎 | API `import/read` puis `import/apply` ; vérifié sur disque (`profile.json`) ; retirés ensuite (utilisateur mis de côté, mode et commande vidés) |
| 16/11 | Démarrage sous X11 (13/11), X11 du lot 3 (16/11) | ⏸ | arrêt voulu par l'auteur |
| 16/11 | « Nouveau mail » avec objet | ⏸ | arrêt voulu ; aucune messagerie sur le PC (`xdg-mime` → `xfce4-mail-reader.desktop`, non configuré) |
| 13/11 | Dossier temporaire de l'assistant de désinstallation | ⏸ | arrêt voulu ; `/tmp` du PC ne contient que des restes de tests (`scriibe-instance-*`, `scriibe-mode-sync-*`, sons) |
| 23/11 | Trousseau fermé | ⏸ | arrêt voulu, aucun accord demandé pour verrouiller le trousseau |

### Écarts et constats

- **Carte d'export, texte faux sous Linux** : « Il est placé dans le dossier Documents » (`ui/src/lib/exportwhere.ts`, commentaires de `web/export.rs` et `user_file_io.rs`), alors que la boîte du portail s'ouvre depuis la tâche 3 et propose le **dossier personnel** (nom proposé : `scriibe-utilisateur-<jour>.scriibe.json`). Même constat qu'à l'essai du lot 2 (17/11), réglé à l'envers. Ligne de carnet proposée.
- Sans moteur de mise au propre, les modes du menu de l'icône sont **grisés et sans coche** (`enabled: false`, aucune coche, le mode actif étant masqué) : voulu, mais l'essai de la coche exige un moteur (passé à llama.cpp pour l'essai, remis sur « aucun »).
- Une boîte du portail ouverte par un appel d'API peut rester derrière la fenêtre de Scriibe : le consigner dans les pièges de l'essai.
- L'import d'un utilisateur par chemin tapé passe aussi sous Linux (le chemin tapé est honoré tant qu'il n'y a pas de boîte, `cfg!(not(any(windows, macos)))`) : la logique « pas de boîte sous Linux » est périmée dans les commentaires.

### Ajouts (demandes de l'auteur en cours d'essai)

- « Ne refaire aucun essai déjà prouvé » : la dictée au raccourci a été soldée sur le journal ; règle notée en mémoire. Aucune nouvelle fonction demandée.
- « Arrête là » (05/12, après la dictée) : les cinq points non vus (X11 au démarrage, X11 du lot 3, nouveau mail, assistant, trousseau) restent au carnet.

### Remise en état du PC

Réglages remis (`cleanupEngine: none`, `uiLanguage: auto`, mode « Simple »), lanceur `~/.local/share/applications/fr.scriibe.Scriibe.desktop` remis sur `~/scriibe/scriibe` (le build d'essai l'avait réécrit), Scriibe et ses moteurs arrêtés. Sur la branche d'essai `essai-selection-linux` (build `6afb49e`, à remettre sur `main` en tâche 7).
