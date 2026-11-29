# Cadrage — mise à jour de Scriibe sur Windows, macOS et Linux (S12)

Statut : **chantier A écrit en S12 et terminé en S13** (alerte, entrée du menu de l'icône) ; **S14 (02/11/2026) : dépôt public, vérification et installation Windows par les Releases, sans jeton** ; **S15 (03/11/2026) : installation intégrée sur Mac** (voir la fin du fichier) ; reste Linux (chantier C) ; **S15 (04/11/2026) : installation intégrée sous Linux** (`scriibe-linux-x64.zip` remplace `scriibe`, `update::program_path` relance le nouveau programme et non `scriibe.old` ; tests unitaires seulement, à essayer avec une vraie Release postérieure à la 0.2.2).

## État actuel

- **Windows seulement** : onglet « Mise à jour » (`crates/cli/src/web/update.rs`). « Chercher » interroge l'API GitHub (dernière exécution verte de la CI sur `main`), montre commit, date et taille ; après confirmation, télécharge l'artefact `scriibe-windows-x64`, remplace `scriibe.exe` (l'ancien est gardé de côté) et relance.
- La **version installée** est l'empreinte du commit (`GITHUB_SHA`), absente d'une compilation à la main (donc « jamais à jour » en local).
- **Aucune alerte** : rien ne vérifie tout seul, il faut cliquer.
- Dépôt **privé** : il faut un jeton GitHub en lecture seule (Gestionnaire d'identifiants). Les artefacts de la CI **expirent après 30 jours**.
- La CI ne publie que `scriibe.exe`. Mac et Linux : `git pull` + compilation à la main, `tools/faire_app_macos.sh`.

## Trois chantiers, indépendants

**A. Alerte de nouvelle version (tous systèmes).**
Vérification au démarrage puis toutes les 6 h : une requête légère à GitHub (aucune donnée personnelle envoyée, le jeton ne part que vers `api.github.com`). Résultat : texte « Nouvelle version disponible » sous la ligne d'état de la barre latérale, pastille sur l'onglet « Mise à jour », entrée dans le menu de l'icône. Réglage « Chercher automatiquement les mises à jour » (proposé : activé, désactivable). Sur un programme compilé à la main (pas d'empreinte), l'alerte est muette. Le jeton reste nécessaire tant que le dépôt est privé.

**B. Publication par la CI (Mac et Linux).**
- Windows : déjà fait.
- Linux : un exécutable `scriibe` (x86-64) en artefact, simple.
- macOS : une `Scriibe.app` zippée. **Coûteux** : le forfait compte macOS ×10, donc seulement à la main ou sur une étiquette de version, pas à chaque envoi. **Signature** : la signature ad hoc change à chaque compilation et fait perdre à macOS les autorisations (Surveillance de l'entrée, Micro) à chaque mise à jour. Il faut une signature stable : soit exporter le certificat « Scribe Dev » en secret GitHub (la CI signe comme le fait `tools/faire_app_macos.sh`), soit compiler et signer sur le Mac de l'auteur. Sans compte Apple Developer, pas de notarisation : suffisant pour une appli installée par Scriibe lui-même (rien n'est téléchargé par un navigateur, donc pas de quarantaine) ; **pas** pour la donner à d'autres personnes.
- Option plus propre : des **versions étiquetées** (GitHub Releases, « 0.2.0 ») au lieu des artefacts : plus d'expiration, un vrai numéro de version à afficher et à comparer. Si le dépôt devient public (étape « Ouverture » de la feuille de route), les Releases se lisent **sans jeton** : l'alerte et l'installation n'ont plus rien à configurer.

**C. Installation intégrée (Mac, puis Linux).**
- Mac : télécharger le zip, vérifier la taille, remplacer `~/Applications/Scriibe.app` (ou l'emplacement actuel), relancer par `open`. Le bundle en cours d'exécution se remplace en le déplaçant de côté, comme `replace_program` le fait pour Windows.
- Linux : remplacer l'exécutable ; l'emplacement et le mode d'installation (dossier, AppImage, paquet) sont à décider après un essai sur un vrai bureau Linux, jamais fait. À reporter.

## Ordre proposé

1. **A** seul : petit, utile tout de suite, sans CI ni signature (comparaison d'empreintes, comme aujourd'hui).
2. **B-Mac + C-Mac** ensemble, quand la signature est tranchée.
3. **B-Linux + C-Linux** après l'essai sur un vrai Linux.
4. Option **versions étiquetées** : à décider avec 2.

## Décisions à prendre

1. Alerte automatique activée par défaut, ou à cocher dans les Réglages ?
2. Mac : signature par certificat exporté en secret GitHub (mise à jour sans clic mais secret à garder), ou compilation sur le Mac de l'auteur ?
3. Scriibe sera-t-il donné à d'autres personnes (alors Apple Developer + notarisation, 99 $/an) ou reste-t-il pour vos propres machines ?
4. Passer aux versions étiquetées (Releases) ?

## Décisions de l'auteur (01/11/2026, S13)

1. **Alerte automatique désactivée par défaut** (fait en S13 : `checkUpdates` faux par défaut). Une aide complète pour novices est écrite dans l'onglet « Mise à jour » (carte « Comment ça marche ? ») et dans la FAQ de l'Aide.
2. **Mac : compilation sur le Mac de l'auteur**, pour le moment (pas de certificat exporté en secret GitHub).
3. **Donner Scriibe à d'autres personnes** : rien ne l'empêche techniquement. Sans notarisation (99 $/an), macOS affiche un avertissement au premier lancement d'une appli téléchargée par un navigateur (il faut l'ouvrir par Réglages Système → Confidentialité et sécurité → « Ouvrir quand même »), et Windows de même (SmartScreen, sans certificat Authenticode). Une mise à jour installée par Scriibe lui-même n'a pas ce problème. À reprendre si Scriibe est vraiment diffusé.
4. **Versions étiquetées (GitHub Releases) : accepté**, à écrire avec le chantier B. Scribe numérotait ses versions (`Info.plist`, préfixe de commit « Scribe x.y.z : »), mais sans étiquettes ni Releases GitHub (aucune étiquette dans son dépôt).

**Suite (S13)** : procédure d'installation pour une autre personne dans `docs/INSTALLATION_MACOS.md` ; publication d'une version Mac par `tools/publier_macos.sh` (chantier B-Mac, Release GitHub, compilation sur le Mac de l'auteur) ; mise à jour décrite pas à pas dans l'onglet « Mise à jour ». Reste du chantier C (installation intégrée sur Mac) et B-Linux : non écrits. À décider : dépôt privé (inviter chaque personne) ou public (Releases lisibles sans jeton).

**S14 (02/11/2026) : Releases, sans jeton.** Le dépôt `scarou/Scriibe` est public. La version installée est le numéro de `Cargo.toml` ; la vérification (réglage « automatique » toujours décoché au départ, bouton « Chercher ») lit `https://api.github.com/repos/scarou/Scriibe/releases/latest` sans identification (60 demandes par heure et par adresse, largement assez) et compare les numéros `x.y.z`. Windows : `scriibe-windows-x64.zip` de la Release remplace `scriibe.exe` ; ce zip est compilé et ajouté par `.github/workflows/release-windows.yml` quand une Release est publiée. Mac : alerte seulement, mise à jour à la main (chantier C non fait). Publier : mettre le numéro dans `Cargo.toml`, compiler, commiter, pousser, puis `tools/publier_macos.sh x.y.z` (le script refuse si le numéro diffère de `Cargo.toml`). Le jeton, son champ, son aide et `KeyKind::GitHub` sont supprimés ; un jeton déjà rangé dans le trousseau reste inutilisé et peut être effacé à la main.

**S15 (03/11/2026) : installation intégrée sur Mac.** Même parcours que Windows (`crates/cli/src/web/update.rs`). La Release est cherchée par `Scriibe-x.y.z-macos.zip` ; le zip est téléchargé en mémoire (https seulement), écrit dans un dossier de travail caché à côté de `Scriibe.app` (même disque, donc un simple renommage) et décompressé par `ditto` (l'outil qui l'a fabriqué : droits et signature intacts). Contrôles avant tout remplacement : `Scriibe.app/Contents/MacOS/Scriibe` présent, identifiant `fr.scriibe.app` dans l'`Info.plist`, `codesign --verify --deep --strict` valide. Puis l'ancienne application est renommée `Scriibe.app.old` (macOS laisse renommer une application qui tourne), la nouvelle prend sa place, et l'ancienne est remise si quelque chose échoue. Relance : un petit `sh` détaché attend la fin du processus puis lance `open Scriibe.app` — comme un double-clic, pour que macOS rattache les autorisations (Micro, Surveillance de l'entrée) à l'application, ce qu'un programme lancé par un autre ne ferait pas, et sans que `open` réactive l'ancienne instance. `Scriibe.app.old` est supprimée au lancement suivant (`remove_leftovers`). Aucune quarantaine : le zip n'est pas téléchargé par un navigateur. Hors `Scriibe.app` (`cargo run`), la mise à jour refuse. **Les autorisations ne restent acquises que si la nouvelle application porte la même signature** (certificat « Scribe Dev », identifiant `fr.scriibe.app`) : le zip publié par `tools/publier_macos.sh` l'est ; une signature ad hoc les ferait redemander.

**S15 (03/11/2026) : Linux.** Fichier de Release : `scriibe-linux-x64.zip` (un exécutable `scriibe`), ajouté par `.github/workflows/release-linux.yml` comme le zip Windows. La mise à jour intégrée était **une simple alerte** sous Linux à ce moment-là ; **écart corrigé (chantier mises à jour, tâche 4) : le code installe aussi sous Linux** (`update::can_install()`, `replace_program`, `scriibe-linux-x64.zip`) et propose « Réinstaller cette version » ; ce qui suit décrit la raison d'alors (`can_install()` faux) : l'emplacement d'installation n'est pas imposé (dossier choisi par la personne, pas d'AppImage ni de paquet), donc Scriibe ne sait pas quel fichier remplacer ; la procédure à la main est dans `docs/INSTALLATION_LINUX.md`. À reprendre quand l'essai sur un vrai bureau aura montré où les gens rangent le programme (remplacer `current_exe()` comme `replace_program` le fait pour Windows serait alors presque gratuit).

## Revenir à la version précédente et réparer à la main (lot 1, tâche 8)

**Retour manuel** (`update::revert`, bouton « Revenir à la version précédente (x.y.z) » de l'onglet Mise à jour, ou `scriibe revenir` hors ligne). Il remet la version gardée (`.old`) à la place de celle qui tourne, qui passe en `.retour` (supprimée au lancement suivant). Avant tout : `version-precedente.json` doit exister, son `path` être la place attendue, et la somme SHA-256 du fichier gardé être celle notée à l'échange (Mac : `Scriibe.app.old/Contents/MacOS/Scriibe`) ; sinon rien ne bouge. Les réglages ne sont restaurés (instantané de la mise à jour) que si le schéma avait changé, comme pour le veilleur. La version quittée est notée refusée (`mise-a-jour.json`, `refusees`) : la vérification automatique ne la repropose pas. `version-precedente.json` est ensuite supprimé : un second retour de suite n'a pas de sens. Pas de veilleur après un retour manuel (l'ancienne version n'en a peut-être pas) ; le retour automatique reste réservé à la mise à jour. `scriibe revenir` exige que Scriibe soit fermée (verrou d'instance) ; sur Mac la relance passe par `open`. **Commande réelle** (le programme n'est dans le PATH sur aucun système) : Mac `/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir` ; Windows `C:\scriibe\scriibe.exe revenir` (chemin du dossier où il est) ; Linux `~/scriibe/scriibe revenir` (selon l'installation). L'onglet Mise à jour affiche le chemin exact de l'installation en cours ; l'Aide donne les chemins habituels par système.

**Réparation à la main, « fichier absent, `.old` présent »** (coupure de courant entre les deux renommages de l'échange) : le programme n'existe plus à sa place, mais l'ancien est à côté. Dans le dossier de Scriibe :

| Système | Geste |
|---|---|
| Windows | renommer `scriibe.exe.old` en `scriibe.exe`, puis le lancer |
| Linux | `mv scriibe.old scriibe`, `chmod +x scriibe`, puis le lancer |
| Mac | renommer `Scriibe.app.old` en `Scriibe.app` (retirer « .old »), puis ouvrir Scriibe |

Au lancement, un `mise-a-jour.json` « en attente » est alors traité comme interrompu (`reconcile_at_launch`) sans refuser la version. **`Scriibe.app.old`** est l'ancienne application, gardée telle quelle (version précédente) ; son extension `.old` fait que macOS ne la prend pas pour une application : pas de seconde Scriibe dans le Launchpad ni dans les ouvertures par défaut. Ne pas la lancer, ne pas la supprimer (c'est le retour). Ces gestes sont dits dans l'onglet Mise à jour (aide, par système).

**Moteurs rangés par version** (R1, `engines/fs.rs`) : `engines/actuels.json` (`{"whisper": "v1.9.5", "llama": "b8123-vulkan"}`) désigne `engines/whisper/<dossier>/` et `engines/llama/<dossier>/` ; `binary_candidates` les met **avant** l'ordre habituel (systèmes compris). Fichier absent, illisible ou nom qui sortirait du dossier : ignoré. Écrit par la mise à jour des moteurs (lot 3) ; lu dès le lot 1 pour qu'un retour depuis une version future retrouve ses moteurs.

**Version cassée volontaire** (essai de la tâche 9, jamais dans une version publiée) : fonctionnalité `depot-essai` + variable de **compilation** `SCRIIBE_CASSEE` : `plante` (sort tout de suite avec le code 3, après avoir écrit son PID : le veilleur voit un processus mort) ou `bloque` (reste en vie sans jamais écrire « démarrée » : le veilleur l'arrête par son PID après 90 s). Voir `docs/CHANTIER_MISES_A_JOUR.md`, § Tâche 8, pour la commande.
