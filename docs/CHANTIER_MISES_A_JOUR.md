# Chantier — mises à jour, lots 1 à 3

Note de la tâche (règle « Relais » du `CLAUDE.md`). Découpage : `~/Library/Mobile Documents/com~apple~CloudDocs/IA-OS/1 - Projets/scriibe/decoupages/decoupage-2026-11-29-mises-a-jour-lots-1-3.md`. Cadrage : `docs/CADRAGE_MISES_A_JOUR.md`.

## Tâche 0

- Fait : CLAUDE.md pointe sur le découpage, note créée (`4144f49`) ; ligne en attente de `docs/CLOTURE.md` commitée à part (`92ee423`). Ligne remplie après coup par l'orchestrateur (29/11).
- Pièges :
- Relais :

## Tâche 1

- Fait : trois clés minisign (Ed25519), une signature d'essai vérifiée avec chacune (29/11/2026).

| Clé | Identifiant | Clé publique | Clé privée |
|---|---|---|---|
| Courante | 750ABB33E0639E5D | `RWRdnmPgM7sKdfipEBKvC8Nxb/xel9Im/m8k4C7fsUVgAjk3sGKiCNXP` | Mac de l'auteur, `~/Library/Application Support/Scriibe-signature/scriibe-courante.key`, mot de passe (rangé dans son gestionnaire de mots de passe) |
| Secours | F781671658B12503 | `RWQDJbFYFmeB92pt7xGk7lKlnDU+VXscNLATEO9/Hhaei+Yl9Olmq26w` | Note sécurisée du gestionnaire de mots de passe de l'auteur, seule copie (supprimée du Mac) ; mot de passe à part, sur papier. Écart à D1 (clé USB prévue), choisi par l'auteur |
| Essai | 00121529517D4136 | `RWQ2QX1RKRUSANBpFe83dHWojFXtB2Uk5bDTbTAi2xon6kkMXqnZ6Oz8` | Mac de l'auteur, `~/Library/Application Support/Scriibe-signature/scriibe-essai.key`, **sans mot de passe** (choix de l'auteur : signée par Claude pour le dépôt d'essai ; ne vaut que pour `depot-essai`) |

Clés publiques aussi dans le même dossier (`*.pub`).
- Pièges :
- Relais :

## Tâche 2

- Fait : manifeste signé de l'application (`crates/cli/src/web/manifest.rs`, branché dans `update.rs`), page Mise à jour (Release non vérifiable, mise à jour à la main, certificat Mac changé), contrôle `tools/verifier_sans_essai.sh` (CI, workflows de Release, `publier_macos.sh`). 959 tests verts, dont 20 nouveaux.

**Format 1, tel que codé.** Fichiers de la Release : `scriibe-manifest.json` (64 Ko au plus) et `scriibe-manifest.json.sig` (signature minisign, 4 Ko au plus, prehashed : celle que `minisign -S` fait par défaut).

```json
{
  "format": 1,
  "product": "scriibe",
  "version": "0.14.0",
  "date": "2026-12-01",
  "settingsSchema": 3,
  "uiStateVersion": 1,
  "app": {
    "windows-x64": {"name": "scriibe-windows-x64.zip", "size": 18343080, "sha256": "<64 hex>"},
    "macos-arm64": {"name": "Scriibe-0.14.0-macos.zip", "size": 21359614, "sha256": "<64 hex>", "signer": "<empreinte du certificat>"},
    "linux-x64":   {"name": "scriibe-linux-x64.zip", "size": 19000000, "sha256": "<64 hex>"}
  }
}
```

- Obligatoires : `format` (entier ≥ 1), `product` = `scriibe`, `version` (x.y.z sans « v », égale à l'étiquette), `settingsSchema`, `uiStateVersion` (entiers). `date` facultative.
- `app.<système>` : `name` (sans `/` ni `\`, nom exact du fichier de la Release), `size` (> 0), `sha256` (64 hex). Mac : `signer` obligatoire, l'empreinte `certificate leaf = H"…"` de `codesign -d -r- Scriibe.app` (aujourd'hui `6b1bdc4fd16781f1a157c9283da99b954851b087`, certificat « Scribe Dev »). Une entrée illisible est ignorée (système « sans fichier »).
- Évolution : champs, systèmes, variantes, `engines` inconnus ignorés ; `format` > 1 → « cette version se met à jour à la main » (lien vers la page de la Release).
- Ordre des contrôles : taille du manifeste → signature (clé courante ou secours ; + clé d'essai avec `depot-essai`) → `product` → `format` → champs → version = étiquette → fichier du système présent dans la Release → règle de version (`Purpose` : mise à jour strictement plus récente ; `Reinstall` et `GoBack` prêts pour les tâches 4 et 10) → téléchargement plafonné à `size` → taille et SHA-256 → décompression → Mac : certificat du fichier = `signer`, puis `codesign --verify -R=<exigence de la version installée>` sauf si la page a prévenu du changement.
- Dépôt d'essai, compilé avec `--features depot-essai` : `scarou/scriibe-essai` (à créer à la tâche 3, nom fixé dans `update.rs`).

- Pièges :
  - Les manifestes de test (`crates/cli/src/web/testdata/`) sont signés par trois clés propres aux tests (A, B acceptées ; C inconnue), clés privées jetées : pour en ajouter un, regénérer des clés et resigner tout le dossier.
  - Clippy Windows (`x86_64-pc-windows-gnu`) impossible sur le Mac (pas de mingw) : la CI Windows le fera.
  - `minisign-verify` 0.3.0 ajouté (crates.io, sans dépendance) ; `sha2` 0.10 déjà dans `Cargo.lock`.
- Relais :

## Tâche 3

- Fait : chaîne de publication signée. `tools/publier_macos.sh` (brouillon + zip Mac + empreinte gardée dans `Scriibe-signature/zips-mac/`, puis étiquette poussée), `release-windows.yml` et `release-linux.yml` (sur l'étiquette ou à la main ; dépôt dans le brouillon ; attestation `actions/attest-build-provenance@v2` pour chaque zip, moteurs Linux compris ; `--features depot-essai` hors de `scarou/Scriibe`), `tools/signer_manifeste.sh` (contrôles, manifeste, signature, dépôt, publication proposée), sous-commande `scriibe verifier-mise-a-jour`. Règles : « toute livraison porte un nouveau numéro » (`docs/CLOTURE.md`), ajout de clé (`docs/ARCHITECTURE.md` § 7).
- **Dépôt d'essai** : <https://github.com/scarou/scriibe-essai> (public ; remote git `essai` sur le Mac ; workflow `ci.yml` désactivé là-bas). Essai du 29/11/2026, version 0.13.90 (commit 271abf4, branche locale `essai-chaine` qui ne change que le numéro) : brouillon construit, trois zips, attestations vérifiées (bon workflow accepté, mauvais refusé), manifeste signé par la clé d'essai et publié ; `scriibe verifier-mise-a-jour` compilé avec `depot-essai` → « vérifiée », « plus récente » depuis 0.13.1 ; deuxième signature de 0.13.90 → refusée (journal). Le binaire normal lit `scarou/Scriibe` et dit « pas de manifeste signé » pour 0.13.1, comme prévu.
- **Lancer une publication d'essai** (Mac) :
  1. `git switch -c <branche>` depuis le commit voulu ; numéro neuf dans `Cargo.toml` (jamais un numéro de `scarou/Scriibe`) ; commit ; `git push essai HEAD:refs/heads/main` (sans `-f` si possible ; sinon nouvelle branche du dépôt d'essai).
  2. `cd ui && npm run build`, puis `cargo build --release -p scriibe-cli --features depot-essai` (après le commit, sinon `touch target/release/scriibe`).
  3. `SCRIIBE_DEPOT=scarou/scriibe-essai tools/publier_macos.sh x.y.z` (« oui »).
  4. Attendre les workflows : `gh run list --repo scarou/scriibe-essai --branch vx.y.z`.
  5. `SCRIIBE_DEPOT=scarou/scriibe-essai tools/signer_manifeste.sh x.y.z` (clé d'essai, sans mot de passe ; trois « oui »).
  6. `git tag -d vx.y.z` ici (l'étiquette ne doit jamais partir vers `origin`), `git switch main`.
- Pièges :
  - Une étiquette locale existe pour chaque vraie version (`v0.13.1`…) : `publier_macos.sh` la refuse, d'où un numéro d'essai à part.
  - La Release en brouillon s'affiche « untagged-… » jusqu'à la poussée de l'étiquette ; `gh release view/upload/download` la trouvent quand même par l'étiquette.
  - `gh run watch` peut rendre la main avant la fin d'un long travail (Windows ≈ 20 min sans cache) : vérifier `gh run view … --json status`.
  - `target/release/scriibe` est resté compilé avec `depot-essai` : `publier_macos.sh` le refuse pour `scarou/Scriibe` (recompiler sans la fonctionnalité).
- Relais :

## Tâche 4

- Fait : « Réinstaller cette version ». `update::installed()` lit la Release de la version installée par son étiquette (`GET /releases/tags/v<version>`, jamais `/latest`) et la vérifie par son manifeste, comme une mise à jour ; `Latest` porte un `purpose` (`Update` par défaut, `Reinstall`), et `Updater::start` applique la règle de version de ce but (`check_version(Reinstall)` : la même version, sinon refus avant tout téléchargement). Route `POST api/update/reinstall-check` (même forme de réponse que `api/update/check`, plus `reinstall: true`), l'installation passe par `api/update/install`. Page : bouton « Réinstaller la version 0.x » toujours visible quand l'installation est possible (même sans version plus récente) ; confirmation, puis remplacement habituel ; Release sans manifeste valide, format plus récent ou fichier absent : message de refus, rien n'est téléchargé. Journal : « réinstallation: version … ». Écarts du § 6 : `docs/MISE_A_JOUR.md` (Linux installe) et `ui/src/lib/api.ts` (`update: {version, title, date}`). Test ajouté : `a_reinstall_is_refused_without_a_valid_manifest_or_for_another_version_before_any_download` ; 5 chaînes ajoutées à `en.ts`. Tests verts : cargo test --workspace, clippy, fmt, vitest 204, svelte-check.
- Pièges :
  - La lecture par étiquette ne trouve que les Releases **publiées** : un brouillon (non encore signé) donne 404, message « rien à réinstaller ». Voulu.
  - `install(question?, confirm?)` côté page : un `onclick={install}` nu lui passerait l'événement ; garder `onclick={() => install()}`.
  - Pas de test réseau de `installed()` (comme `latest()`) : la lecture par étiquette est couverte seulement par l'essai réel du lot 1 (tâche 9, dépôt d'essai).
  - Le troisième écart du § 6 (identité du signataire) est couvert par la tâche 2 ; le quatrième (casse du dossier des moteurs Linux) est volontairement laissé.
- Relais :

## Tâche 5

- Fait : préservation de l'inconnu dans les six fichiers. Module `crates/platform/src/preserve.rs` (`overlay_object`, `overlay_list`) ; branché dans `FileConfig::save_settings` (`settings.json` et `profile.json`), `save_dictionary`, `FileHistory::persist` (`history.json`, `history-totals.json`, qui gardent le JSON brut de chaque entrée en mémoire) et `UiStateStore::patch`. Règles : (1) clés inconnues gardées ; (2) une clé connue dont la valeur écrite égale ce que la lecture en a tiré (= ce que la page a reçu) garde la valeur du disque, même illisible ; (3) une clé connue changée est réécrite ; une clé connue retirée par la lecture typée disparaît ; (4) listes (`customModes`, `trialCandidates`, `customCommands`, `webSearches`, `snippets`, `voiceApps`, mots et corrections du dictionnaire, entrées d'historique et de totaux) : éléments illisibles gardés (en fin de liste si la liste change), champs inconnus d'un élément gardés (reconnu par `id`, `heard`, `day`) ; (5) `ui-state.json` : seules les entrées que le patch change sont touchées (clés inconnues, valeurs hors limites, cartes illisibles restent). Dépendance `serde` ajoutée à `crates/platform`. `docs/ARCHITECTURE.md` § 8 : règle de conception et règle « ne jamais réécrire ces fichiers depuis la seule valeur typée ».
- **Choix (R22) : le serveur compare, la page n'envoie pas de clés modifiées.** Raison : la page renvoie l'objet complet et plusieurs routes appellent `save_settings` ; comparer à `view()` (la valeur servie) couvre tous les appelants sans toucher à l'interface. Cas limite assumé : choisir à la main la valeur par défaut affichée à la place d'une valeur illisible ne se voit pas, la valeur du disque reste (écrit dans `preserve.rs`).
- Tests : 3 unitaires (`preserve.rs`) et `crates/platform/tests/preserve_unknown.rs` (un test par fichier : settings, profile + settings avec utilisateur, ui-state, history + totals, dictionary ; plus « valeur changée bien réécrite » et « mode personnalisé illisible gardé »). Au total cargo test --workspace : 968 passés, clippy et fmt propres.
- Pièges :
  - `from_json` du dictionnaire rejetait **tous** les mots si un seul n'était pas du texte : lecture mot par mot désormais (`crates/core/src/dictionary.rs`).
  - Les identifiants d'historique, de modes et de candidats doivent être des UUID (relus en majuscules) : une entrée sans UUID reçoit un nouvel identifiant à chaque relecture, donc ne garde pas ses champs inconnus tant qu'elle n'a pas été écrite une fois.
  - `serde_json::Map` est trié : si le disque garde des clés, `settings.json` s'écrit par ordre alphabétique ; sinon il garde l'ordre des champs, comme avant (un test l'exige).
  - Avec un utilisateur, les clés de l'utilisateur encore dans `settings.json` (d'avant le rangement) en sont retirées à l'écriture, comme avant.
  - Non couverts : `restore`/import de sauvegarde et `profiles.rs` (création, copie, import) écrivent encore depuis des valeurs typées ; une restauration qui remplace l'historique en mémoire laisse les éléments illisibles de l'ancien fichier dans le nouveau jusqu'au prochain rechargement.
- Relais :

## Tâche 6

- Fait : instantané des réglages et version précédente gardée. `crates/platform/src/snapshots.rs` : `take` (copie `settings.json`, `ui-state.json` et chaque `profile.json` dans `sauvegardes-versions/<de>-vers-<à>-<AAAAMMJJ-HHMMSS>/`, avec `instantane.json` ; dossier visible seulement complet ; jamais historique, totaux, dictionnaire, `bancs/`, `utilisateurs-supprimes/`), `prune` (5 plus récents + le plus récent de chaque version d'origine), `check_at_launch` (contrôle de l'instantané annoncé, sinon pris sur place), `stage_restore` + `apply_staged` (restauration par `.restauration/` : `restore::apply_pending` reconnaît la 2ᵉ ligne `instantane`, copie l'état courant dans `avant-import-<date>/`, ne remplace que les fichiers de l'instantané et seulement pour les utilisateurs encore présents). Marque `derniere-version.json` (`derniereVersion`, `vers`, `instantane`) dans le dossier de données.
  Branchements : `Updater::start` → `install_checked` prend l'instantané **avant** l'échange (échec = mise à jour arrêtée) puis écrit la marque ; `commands.rs::setup_locked` appelle `check_at_launch` **avant** `restore::apply_pending` et `migration::run`. Une réinstallation (`Purpose::Reinstall`) ne prend rien et met l'ancienne copie de côté sous `.reinstall` (supprimée au lancement suivant) pour ne pas écraser la vraie version précédente.
  `.old` gardé : `remove_leftovers` ne le supprime plus (seulement `.reinstall` et `.new`) ; à l'échange, l'ancien `.old` est supprimé **d'abord** (`clear_aside`) avec un message clair s'il est verrouillé, rien n'est remplacé. `version-precedente.json` (dossier de données : `version`, `sha256` du programme mis de côté, `date`, `path`) écrit après l'échange (Mac : somme de `Scriibe.app.old/Contents/MacOS/Scriibe`). Guides d'installation (FR/EN) et `ESSAI_WINDOWS.md` corrigés (« gardé », plus « supprimé au lancement »).
  Tests : `crates/platform/tests/snapshots.rs` (5 : fichiers copiés seulement, rotation, restauration exacte sans toucher historique/dictionnaire/utilisateur créé après, instantané contrôlé avant la migration, instantané annoncé non repris et rien pour une réinstallation) ; `update.rs` (2 : échange avec instantané + `.old` + `version-precedente.json` puis réinstallation sans effet ; `.old` verrouillé refusé, Unix). cargo test --workspace : 975 passés, clippy et fmt propres, vitest 204.
- Pièges :
  - Les versions ≤ 0.13 n'écrivent pas la marque : au premier lancement de 0.14.0, l'instantané est pris par 0.14.0 elle-même, nommé `inconnue-vers-0.14.0-…` (avant toute écriture, mais après le lancement de l'ancienne ; c'est le mieux possible).
  - La restauration d'un instantané n'a pas encore de bouton ni de route : `snapshots::stage_restore` est prêt pour les tâches 8 et 11. Le veilleur (tâche 7) devra l'appeler si le schéma a changé.
  - Réessais des renommages Windows (R13 point 1) laissés à la tâche 7 (veilleur) comme prévu ; ici seulement le `.old` supprimé d'abord.
  - Sous Linux, le programme qui tourne après l'échange s'appelle `scriibe.old` : `clear_aside` au prochain échange le supprime alors que la nouvelle version tourne sous le nom d'origine, donc sans conflit ; mais **si** le veilleur tourne depuis `.old` (tâche 7), il ne doit pas déclencher d'échange.
  - Un instantané manquant dans le nom de la marque (écrite avant l'échange sans instantané faute de fichiers) est repris à l'identique par la nouvelle version, qui n'a alors rien à copier non plus.
- Relais :

## Tâche 7

- Fait : le veilleur (docs/CADRAGE_MISES_A_JOUR.md § 3 (b), R10 à R13, R24). **État** `mise-a-jour.json` (`crates/platform/src/pending_update.rs`) : phases `attente` → `demarree` | `retournee` | `abandonnee`, chemins des deux programmes, `schemaChange`, nom de l'instantané, `refusees`, message avec un code de raison. **Automate** `crates/platform/src/watcher.rs` (`Watcher::watch`, tout le système derrière `Ports`, horloge `Clock` de `FakeWorld`) : attend la fin de l'ancienne instance (30 s, puis arrêt forcé) → lance la nouvelle (Mac : `open` de `Scriibe.app`) → attend son PID (premier signe de vie, 300 s au plus) → 90 s depuis ce PID pour « démarrée » ; sinon (plantée, trop tard, jamais de PID, lancement impossible) : arrêt **par PID**, attente de sa fin (30 s), la nouvelle mise de côté en `.retour`, l'ancienne remise en place (si le second renommage échoue, la nouvelle est remise : rien n'est perdu), `stage_restore` de l'instantané **seulement si le schéma a changé**, état `retournee` + version refusée + message, relance de l'ancienne. **Un seul retour automatique par version** : une version déjà dans `refusees` qui échoue de nouveau n'est pas retirée, l'état passe à `abandonnee` avec le message « scriibe revenir ». Renommages (échange et retour) par `watcher::rename_retry` (Windows : 8 essais, 250 ms doublés jusqu'à 4 s ; ailleurs 1), `sync_all` de `.new` puis `fsync_parent` (Unix). **Branchements** : `update.rs` écrit `attente` après l'échange (`begin_watch`) et rend `Relaunch::Watched { watcher }` (réinstallation : `Plain`, sans veilleur) ; `web/mod.rs::restart` lance `<.old> veiller-mise-a-jour --attendre <pid>` puis s'arrête (Windows : sans console) ; `commands.rs` : `mark_alive` en tête de `run`, `reconcile_at_launch` sous le verrou (mise à jour restée en attente traitée), `announce_started` (Windows : avant `host.run()` ; Mac/Linux : fin du `setup` de Tauri, `MainSetup.started`). La vérification automatique saute une version déjà refusée (`auto_check_skips`, seule une plus récente repasse) ; « Chercher » à la main la montre avec « Réessayer ». Page : le message (retour fait, déjà fait une fois, retour impossible, interrompue) s'affiche dans l'onglet Mise à jour avec « J'ai lu » (`api/update/notice-seen`) ; textes FR/EN dans `en.ts`. `Latest.settings_schema` (manifeste) alimente `schemaChange`. `docs/ARCHITECTURE.md` § 9.
- **Choix** : (1) attente du premier signe de vie plafonnée à 300 s (la consigne ne chiffre que les 90 s) : assez pour une analyse antivirus, assez court pour que « la nouvelle ne s'écrit même pas » rétablisse l'ancienne ; (2) l'état porte les chemins des deux programmes, le veilleur ne devine rien depuis `current_exe` (qui change de nom sous Linux, et sur Mac pointe dans `.old`) ; (3) pas de reprise automatique d'un retour interrompu au milieu (coupure de courant pendant le veilleur) : l'ancienne reste dans `.old`, la réparation à la main (R11) est écrite à la tâche 8 ; (4) le message de la page est un code (`returned`, `already-returned`, `return-failed`, `interrupted`) traduit par la page, pas un texte venu de Rust.
- Tests : `watcher/tests.rs` (15, `FakeWorld` : démarrée à temps ; première exécution lente sans compter avant le PID ; PID jamais écrit ; plantée tout de suite ; démarrée mais trop tard + arrêt par PID ; nouvelle qui ignore l'arrêt ; second renommage refusé ; un seul retour automatique ; renommage réessayé avec délai croissant ; renommage jamais possible ; restauration seulement si le schéma a changé ; attente de l'ancienne instance et arrêt forcé ; lancement impossible ; rien à surveiller), `pending_update.rs` (5 : PID puis démarrée seulement pour la version attendue ; versions refusées gardées d'une mise à jour à l'autre, seule une plus récente repasse ; état périmé traité au lancement, ancienne qui se relance après une coupure ; fichier d'une version future), `crates/platform/tests/watcher_files.rs` (vrais fichiers : l'ancienne remise en place, instantané restauré par `restore::apply_pending`), `update.rs` (l'échange écrit `attente` et désigne le veilleur ; la réinstallation n'en a pas). cargo test --workspace : 996 passés, clippy et fmt propres, vitest 204, svelte-check 0 erreur.
- Pièges :
  - **Non vérifié ici** : aucun essai réel des processus (`SystemPorts` : `alive`, `kill`, `launch`, `open` du Mac) ni de Windows (le clippy croisé `x86_64-pc-windows-gnu` échoue sur `ring`, pas de compilateur C mingw sur ce Mac ; code Windows relu seulement : `creation_flags`, renommages). Tout cela est pour l'essai de la tâche 9 avec la version cassée de la tâche 8.
  - `alive` ne compte comme Scriibe qu'un processus dont le nom commence par « scriibe » (PID réutilisé) et pas zombie ; `kill` aussi. Un autre nom de programme (copie renommée) ne serait jamais arrêté : le retour échouerait avec « ne s'arrête pas ».
  - Le veilleur ne tue pas les serveurs de moteurs de la nouvelle version : l'ancienne, à son lancement, arrête ceux d'une session précédente.
  - Pas de coupure de courant testée « pour de vrai » : le cas « coupure entre les deux renommages de l'échange » est couvert par `reconcile_at_launch` (l'ancienne remise à la main et relancée abandonne la mise à jour sans refuser la version).
  - Sous Linux/Mac le veilleur tourne depuis le `.old` : il ne déclenche aucun échange, il ne fait que des renommages.
  - `docs/YOUTUBE.md` et `tools/__pycache__/` restent non suivis (non commités).
- Relais (session C, fin de la tâche 7, contexte à 27 %) :
  - **Fait** : tâche 7 complète, commit `c6d985d` (code, tests, ARCHITECTURE § 9, cette note). Rien poussé. `docs/YOUTUBE.md` et `tools/__pycache__/` non suivis, à ne pas commiter.
  - **En cours** : rien.
  - **Prochain pas** : tâche 8 du découpage (Sonnet · Moyen) : 1) bouton « Revenir à la version précédente » (onglet Mise à jour, `ui/src/tabs/Update.svelte`) et sous-commande `scriibe revenir` ; 2) `find_binary` lit `engines/actuels.json` avant l'ordre actuel, test avec un faux fichier ; 3) réparation à la main (« fichier absent, `.old` présent ») dans l'aide et `docs/MISE_A_JOUR.md`, par système, et ce qu'est `Scriibe.app.old` ; 4) version cassée volontaire sous `depot-essai`, avec la manière de la produire dans la note § Tâche 8.
  - **Pièges utiles à la tâche 8** :
    - « Revenir » réutilise l'automate et non un second mécanisme : l'état est `pending_update::begin` (phase `attente`, `program` = fichier à lancer, `previous` = `.old`, `snapshot`/`schema_change`) ; le veilleur est `Watcher::watch` lancé par `web/mod.rs::restart` depuis `Relaunch::Watched { watcher }`. Pour revenir, il faut inverser les rôles : la version qui tourne devient la « nouvelle » mise de côté, `.old` redevient le programme. Le plus simple est un veilleur qui part d'un état `attente` dont `from` = version qui tourne, `to` = version précédente (lue dans `version-precedente.json`) ; vérifier que `give_back` n'est pas appelé à tort (il remet `.old`, donc c'est l'échange lui-même qu'il faut faire, pas le retour).
    - `version-precedente.json` donne `version`, `sha256`, `path` : contrôler la somme avant de lancer le `.old` ; refuser s'il est absent.
    - `pending_update::refuse(data, version)` existe pour noter la version qu'on quitte (pas encore appelé).
    - Le message « déjà retirée une fois » de la page dit d'utiliser « Revenir à la version précédente » : le bouton doit exister, textes FR/EN dans `en.ts` (la chaîne anglaise 'Go back to the previous version' est déjà citée par le message).
    - Le veilleur ne tourne que depuis le `.old` et ne fait aucun échange ; `scriibe revenir` lancé depuis le `.old` ne doit pas se déclencher.
    - Mac : `scriibe revenir` ne se lance pas depuis le Terminal (autorisations) : l'aide le dit, la relance passe par `open`.
    - Tests : `FakeWorld` + `Machine` de `crates/platform/src/watcher/tests.rs` se réutilisent ; clippy croisé Windows impossible ici (`ring`).

## Tâche 8

- Fait : (1) **Retour manuel** : `update::revert` (`crates/cli/src/web/update.rs`), route `api/update/revert` (confirmée), bouton « Revenir à la version précédente (x.y.z) » dans l'onglet Mise à jour (visible si `version-precedente.json` + `.old` à la place attendue ; `u.previous`), sous-commande `scriibe revenir` (Scriibe fermée : verrou d'instance), citée dans l'aide (`HELP`, onglet Mise à jour, FR/EN). Contrôle d'abord la somme SHA-256 de `version-precedente.json` ; échange `courant → .retour`, `.old → courant` (annulé si le second renommage échoue), `fsync` ; instantané restauré (`snapshots::stage_restore`) **seulement si** `mise-a-jour.json` dit `schemaChange` pour la version qui tourne ; version quittée refusée (`pending_update::refuse`, qui crée l'état s'il manque) ; `version-precedente.json` supprimé. `Relaunch::Revert { launch }` : `launch_reverted` (Mac : `open` après la fin du PID ; ailleurs : le programme + `--relance`). **Pas de veilleur** après un retour manuel (l'ancienne version n'en a peut-être pas ; consigne « réutilise l'échange et le veilleur » : réutilisés = les renommages/`fsync`, l'instantané, `refusees`, le `Relaunch`). (2) **`find_binary`** : `engines/fs.rs::managed_candidate` lit `engines/actuels.json` (`{"whisper": "v1.9.5", "llama": "b8123-vulkan"}` → `engines/<moteur>/<dossier>/<programme>`), mis en tête de `binary_candidates` (whisper et llama) ; format que le lot 3 devra écrire. (3) **Réparation à la main** par système + ce qu'est `Scriibe.app.old` : onglet Mise à jour (FR/EN) et `docs/MISE_A_JOUR.md` (nouvelle section). (4) **Version cassée volontaire**, fonctionnalité `depot-essai` seulement (`commands::broken_on_purpose`, avant tout dans `run`). Tests : `update.rs` (4 : retour complet, schéma changé → instantané programmé, somme altérée ou `.old` absent refusés sans rien bouger, Mac `.app`), `fs.rs` (3 : faux `actuels.json`, fichiers abîmés ou qui sortent du dossier, géré avant système). cargo test --workspace : 1003 passés, clippy (aussi `--features depot-essai`) et fmt propres, vitest 204, svelte-check 0 erreur.
- Complément (demande de l'orchestrateur) : l'onglet **Aide** (`Help.svelte`/`HelpEn.svelte`, question « Comment revenir… ») dit par système le retour, `revenir` et la réparation `.old` ; la **commande réelle** est donnée partout (Mac `/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir`, Windows `C:\scriibe\scriibe.exe revenir`, Linux `~/scriibe/scriibe revenir`) ; l'onglet Mise à jour affiche le chemin exact (`program` dans `api/update`). Tests verts après ajout.
- **Produire la version cassée** (tâche 9, dépôt d'essai) : `SCRIIBE_CASSEE=plante cargo build --release --features depot-essai` (sort tout de suite, code 3, après avoir écrit son PID : le veilleur voit un processus mort et rétablit l'ancienne) ou `SCRIIBE_CASSEE=bloque …` (reste en vie sans écrire « démarrée » : retour après les 90 s, arrêt par PID). Le mode est figé **à la compilation** ; donner à chaque build un numéro de version (Cargo.toml) plus grand que celui installé et signer avec la clé d'essai. Sans `depot-essai` le code n'est pas compilé (`tools/verifier_sans_essai.sh` garde la clé d'essai hors des versions publiées).
- Pièges :
  - **Non essayé pour de vrai** : `launch_reverted`, le bouton, `scriibe revenir` sur Mac/Windows/Linux (tests = renommages sur fichiers temporaires seulement). Mac : un `revenir` lancé par Bash depuis ici n'a pas été fait (autorisations) ; la relance passe par `open`.
  - Linux : après un retour, le processus encore en vie s'appelle `scriibe.retour` ; il s'arrête tout de suite, `.retour` est supprimé par la version rétablie (`remove_leftovers`), mais **une version ≤ 0.13 ne connaît pas `.retour`** : il resterait là (inoffensif, à supprimer à la main).
  - Un second « Revenir » n'est pas possible (la marque est effacée) ; pour une version plus ancienne, il faudra le retour (b) du lot 3.
  - `refuse` crée désormais un `mise-a-jour.json` « abandonnée » sans message s'il n'y en avait pas : rien n'est affiché, seule `refusees` compte.
  - `actuels.json` n'est pas encore écrit par personne (lot 3) ; seul le test l'invente.
- Relais :

## Tâche 9

- Fait : essai réel du lot 1 sur le dépôt d'essai `scarou/scriibe-essai`, le 29/11/2026, sur Mac, PC Windows et PC Linux (copies d'essai isolées par `SCRIIBE_DATA`, installation de l'auteur intacte). Versions d'essai : 0.13.91 (départ) et 0.13.92 (mise à jour) ; 0.13.95 (avec les deux corrections ci-dessous) ; 0.13.96 (cassée, mode `plante`). Branche `essai-maj-lot1` (envoyée aux PC par `git bundle` + `scp`, `pilote` n'a pas de commande bundle ; supprimée des PC à la fin).

| Essai | Mac | Windows | Linux |
|---|---|---|---|
| Mise à jour (manifeste vérifié, instantané pris, veilleur « démarrée ») | oui | oui (par la fenêtre) | oui (par la fenêtre) |
| « Réinstaller cette version » (version précédente gardée) | oui, 4 réinstallations sur 4 relancées avec la correction | oui (par la fenêtre) | oui, bonne relance avec la correction |
| Retour manuel (bouton ou API) | oui | oui (par la fenêtre) | oui |
| Version cassée rétablie par le veilleur | oui | oui + message vu et « J'ai lu » effacé (à l'œil) | oui |
| Champ inconnu gardé après retour | oui | oui | oui |
| `scriibe revenir` (version cassée « abandonnée ») | oui | non essayé | non essayé |

  Mac et Linux : pilotés par l'API locale de l'appli (`api/update/*`, jeton de `instance.url`), même code que le bouton ; Windows : fenêtre pour les trois premiers essais, API ensuite. Aucun essai de coupure de courant.
- **Corrections faites** (commit sur `main`, 1003 tests verts, clippy aussi avec `depot-essai`) :
  1. **Mac, relance après « Réinstaller » défaillante** (3 échecs sur 4) : le script de relance (`update::MAC_RELAUNCH`) et le veilleur appellent `open -n` et attendent 0,5 s ; sans `-n`, `open` réactive parfois l'instance qui vient de s'éteindre. Reproduit seulement dans la vraie chaîne (le même script lancé depuis un shell réussit 5 fois sur 5).
  2. **Linux, relance après « Réinstaller »** : le programme en cours suit le renommage de son fichier (`scriibe.reinstall`) ; `original_program` retire aussi `.reinstall` (sinon la relance repartait de l'ancienne copie, le bouton « Revenir » disparaissait et le fichier était supprimé en marche). Test ajouté.
  3. **Workflows de Release** : la compilation lit la variable de dépôt `SCRIIBE_CASSEE` (absente de `scarou/Scriibe`) pour produire la version cassée de Windows et Linux ; le Mac se compile à la main avec `SCRIIBE_CASSEE=plante`.
- **Produire une version cassée pour un essai** : `gh variable set SCRIIBE_CASSEE --body plante --repo scarou/scriibe-essai` **après** la fin des étapes « Compilation » de la version normale précédente, nouveau numéro, `SCRIIBE_CASSEE=plante cargo build --release -p scriibe-cli --features depot-essai`, `publier_macos.sh`, attendre la CI, **supprimer la variable**, signer.
- Pièges :
  - **Remise en état** : une copie d'essai qui s'est mise à jour réécrit le raccourci du menu (Linux `fr.scriibe.Scriibe.desktop`) et le démarrage à l'ouverture de session (Mac `~/Library/LaunchAgents/fr.scriibe.app.plist`) vers elle-même : `SCRIIBE_DATA` ne protège pas cela. Constaté après suppression de la copie ; remis à la main (`Exec="/home/scarou/scriibe/scriibe" lancer`, `~/Applications/Scriibe.app`). À vérifier à chaque essai, avant de supprimer (`docs/CLOTURE.md`). Windows : aucune entrée de démarrage trouvée.
  - `signer_manifeste.sh` exige que le Mac soit sur le commit de l'étiquette (`git switch --detach <commit>`), puis rendre la main ; la dernière Release **publiée** devient « Latest » : remettre la bonne avec `gh release edit vX --latest` avant un essai de mise à jour.
  - Une version est notée refusée dès un retour (même manuel) et reste refusée d'une mise à jour à l'autre : un second essai de la même version cassée donne `abandonnee` (« pas de second retour automatique ») ; pour rejouer, retirer la version de `refusees` dans `mise-a-jour.json` de la copie d'essai.
  - Le veilleur est le code de la version qu'on quitte : la correction `open -n` du veilleur n'agit qu'à partir d'une version qui la contient (0.14.0 → 0.14.x), pas pour une mise à jour depuis 0.13.
  - La première tentative cassée sur Mac (veilleur sans `-n`) a donné « aucun signe de vie » (relance de `open` perdue) puis un retour correct au bout de 300 s ; avec `-n` le retour est immédiat.
  - Ta Scriibe réelle du Mac ne tournait plus à la fin de l'essai (fermée sans trace dans son journal, cause inconnue).
- **Relecture avant publication** (agent distinct, 29/11 ; détail non gardé) : 0 bloquant, 3 importants et 3 mineurs corrigés avant 0.14.0 : I1 (`mark_alive` après le verrou d'instance : un second lancement ne fait plus retirer une version saine), I2 (moteurs Linux dans `release-linux-moteurs.yml`, identité d'attestation séparée de celle du zip de Scriibe), I3 (essai seulement si `GITHUB_REPOSITORY == scarou/scriibe-essai`, contrôle sinon ; `signer_manifeste.sh` lance `verifier_sans_essai.sh` sur les exécutables des trois zips pour `scarou/Scriibe`), M1 (`give_back` relit la phase), M2 (plafond avant `Vec::with_capacity`), M7 (lien de Release limité à `https://github.com/`). **Restent pour le lot 2** : M3 (contrôle `codesign` du `Scriibe.app.old` avant un retour), M4 (échec d'écriture de `mise-a-jour.json` : retomber sur une relance simple), M5 (`api/update/revert` pendant une installation), M6 (`Pending` ne garde pas les champs inconnus ; `begin` perd `refusees` si le fichier est illisible). Non testés pour de vrai : I1 (course de deux lancements) et le contrôle des trois exécutables du signataire (seulement la détection d'un exécutable d'essai).
- **Sortie : version 0.14.0 publiée le 29/11/2026**, commit `1a0c743` (étiquette `v0.14.0`), Release « Latest » de `scarou/Scriibe` avec `scriibe-manifest.json` et sa signature (clé courante, signée par l'auteur), zips Mac, Windows, Linux attestés et deux zips de moteurs Linux (workflow `release-linux-moteurs.yml`, premier passage réussi). Les installations 0.13 et antérieures l'installent sans vérification (connu, § 0) ; la vérification commence avec 0.14.0 installée. Dépôt d'essai `scarou/scriibe-essai` : Releases 0.13.90 à 0.13.96 laissées (essais), variable `SCRIIBE_CASSEE` supprimée.
- Relais :

## Tâche 9 bis

- Fait (session E, 30/11/2026, non poussé) : les quatre reliquats de la relecture du lot 1, un test chacun ; `cargo test --workspace` 1010 tests verts, clippy (dont `depot-essai`) et fmt propres.
  - **M3** (`web/update.rs`, `revert_with`) : avant un retour sur Mac, `Scriibe.app.old` est contrôlée en entier (`codesign --verify --deep --strict`), après la somme de l'exécutable et **avant** tout renommage ; refus = rien ne bouge, la version quittée n'est pas notée refusée, `version-precedente.json` reste. Ailleurs qu'au Mac, rien de plus que la somme. Le contrôle est injecté (`revert_at` des tests le neutralise) ; test : `a_kept_app_that_fails_the_signature_check_is_not_put_back` (+ le vrai `codesign` sur une fausse application, sur Mac).
  - **M4** : `begin_watch` rend le résultat ; si `mise-a-jour.json` ne s'écrit pas, `install_checked` rend `Relaunch::Plain` (la version est installée, l'ancienne gardée pour « Revenir », le journal le dit) au lieu de lancer un veilleur qui n'aurait rien à surveiller. Test : `an_update_whose_state_file_cannot_be_written_falls_back_to_a_plain_relaunch` (un dossier à la place du fichier).
  - **M5** : `Updater::refuse_revert_while_installing` (409 si l'état est « en cours » ou « installée »), appelé par `api/update/revert` avant `update::revert`. Test sur l'état ; la route elle-même n'est pas testée (pas de banc de routes).
  - **M6** (`pending_update.rs`) : `Pending` garde les champs inconnus (`#[serde(flatten)] extra`), relus et réécrits par `mark_alive`, `mark_started`, `dismiss_notice`, `refuse`, et repris par `begin` ; `refusees` se lit même si le reste du fichier est illisible (`refused_list`, aussi pour `begin`, `refuse` et `auto_check_skips`). Tests : `unknown_fields_survive_every_rewrite_and_the_next_update`, `refused_versions_are_kept_when_the_file_cannot_be_read_as_a_whole`.
- Pièges :
  - `Pending` a un champ de plus (`extra`) : tout nouveau littéral de `Pending` doit l'initialiser (`Default::default()`).
  - Un fichier **qui n'est pas du JSON** perd encore `refusees` (rien à lire) : écriture atomique, donc cas improbable.
  - `begin` reprend aussi les champs inconnus d'un fichier lisible : un champ périmé d'une version plus récente passe donc d'une mise à jour à l'autre (voulu).
  - M3 ne compare pas le signataire de `.old` à celui de la version qui tourne : seulement la validité de la signature.
- Relais :

## Tâche 10

- Fait (session E, 30/11/2026, non poussé) : liste des versions et choix d'une version (rien dans l'interface : la page est la tâche 12). `cargo test --workspace` 1015 tests verts, clippy (dont `depot-essai`) et fmt propres.
  - **Liste** (`update::versions`, `choosable`) : `GET /releases?per_page=30`, brouillons et préversions écartés, **vérification tentée seulement pour les étiquettes ≥ 0.14.0** (D3 : aucun accès réseau pour les autres), seules les Releases au manifeste **valide pour ce système** restent (sans manifeste, signature fausse, format plus récent, pas de fichier pour ce système : absentes), triées de la plus récente à la plus ancienne. Chaque entrée porte son action d'après la version installée : `update` (plus récente), `reinstall` (la même), `go-back` (plus ancienne) — `purpose_for`.
  - **Choix** (`update::chosen`) : la version est relue par son étiquette et revérifiée (jamais crue sur la liste), l'action décidée d'après la version installée ; une version d'avant 0.14.0 est refusée avant le réseau (`manifest::check_go_back_floor`, message qui renvoie à l'installation à la main).
  - **Installation** : `Updater::start` refuse toujours une version plus ancienne hors de `Purpose::GoBack` (règle 4, `check_version`) et, pour `GoBack`, sous 0.14.0 ; une version plus récente en « revenir à » est refusée aussi. Un retour choisi se déroule comme une mise à jour (instantané si le schéma change, `.old` gardé, veilleur) et **note la version quittée comme refusée** (`refuse_version_left`), comme « Revenir » : sinon la vérification automatique la reproposerait.
  - **Routes** : `POST api/update/versions` (`{installed, versions:[{version,title,date,size,action,releaseUrl}], source}`) ; `POST api/update/version-check {version}` (même réponse que `check`, plus `goBack` et `update` ; retient la version pour `api/update/install`, qui demande toujours `confirmed`).
  - Tests : liste filtrée et triée (dont « jamais demandée » pour < 0.14.0, brouillon, préversion, étiquette illisible), version sans manifeste valide absente, action d'après la place (dont 0.9 < 0.10), plancher 0.14.0 au choix et à l'installation, ancienne version refusée hors « revenir à » (et plus récente refusée en « revenir à »), retour choisi (`.old` gardé, instantané, veilleur, version quittée refusée).
- Pièges :
  - **Pas de test réseau** : `versions()` et `chosen()` (appels GitHub) ne sont pas essayés pour de vrai ; `choosable` reçoit la vérification en paramètre. À essayer sur le dépôt d'essai au lot 2 (tâche 13), avec au moins deux Releases signées.
  - **Une seule page de 30 Releases** : au-delà, les versions plus anciennes ne sont pas listées (choix : limite des appels à GitHub, 60 par heure sans jeton ; une liste = 1 appel + 2 par Release ≥ 0.14.0, soit jusqu'à 61 appels). Attention à la limite de GitHub si la liste grossit : la page devra la montrer (message « GitHub limite les demandes ») et ne pas relancer la liste à chaque ouverture.
  - Le guide d'installation à la main (versions d'avant 0.14.0, Aide FR/EN) et l'affichage sont à la tâche 12 ; le message d'erreur du plancher dit « installation à la main » en attendant.
  - Le choix des réglages au retour (D4) n'est **pas** fait ici : un retour choisi prend l'instantané (si le schéma change) mais ne restaure rien lui-même : seul le veilleur restaure, en cas d'échec ; la proposition « garder / reprendre » est la tâche 11.
- Relais :

## Tâche 11

- Fait (session E, 30/11/2026, non poussé) : choix des réglages au retour (D4), côté code et API (la page est la tâche 12). `cargo test --workspace` 1024 tests verts, clippy (dont `depot-essai`) et fmt propres.
  - **Choix par défaut** (`snapshots::return_options`, platform) : la version visée « sait lire » les réglages actuels si le `settingsSchema` de son manifeste est au moins `SETTINGS_SCHEMA` ; alors défaut = **garder**. Sinon défaut = **reprendre l'instantané pris en quittant cette version** (le plus récent dont `de` est la version visée). L'autre choix reste proposé s'il existe ; **sans instantané, seul « garder » est possible** (la version visée les lira en lecture seule : la page doit le dire).
  - **Installation d'un retour** : l'état courant est sauvegardé d'abord (instantané `<actuelle>-vers-<visée>` pris avant l'échange, déjà le cas pour tout retour). Si « reprendre » est choisi, `stage_chosen_restore` programme `.restauration/` **après** l'échange réussi (jamais pour une installation échouée) ; la version visée l'applique à son premier lancement, avant toute lecture, en copiant l'état courant dans `avant-import-<date>/`. Seuls `settings.json`, `ui-state.json` et les `profile.json` des utilisateurs existants sont remplacés ; historique, dictionnaire et utilisateurs ne sont jamais touchés.
  - **Veilleur** : `Pending.restore_staged` (`restaurationProgrammee`) ; si la version visée ne démarre pas, le veilleur remet l'état d'avant le retour (`pending.snapshot`) **même si le schéma n'a pas changé** (sinon l'ancienne version appliquerait au lancement une restauration restée en attente).
  - **API** : `found_json` (`version-check`) ajoute `settings: {default: "keep"|"snapshot", targetReadsCurrent, snapshot: {name,date,from,to}|null}` pour un retour ; `api/update/install` accepte `settings: "keep"|"snapshot"` (absent : le défaut) ; « snapshot » sans instantané, ou valeur inconnue : refusé (409) avant tout.
  - **Schéma plus récent** (§ 2.2 « Cas particulier ») : c'est le cas `targetReadsCurrent = false` ; la page doit dire « X ne sait pas lire tes réglages actuels ; elle repartira de ceux que tu avais en la quittant (instantané du `date`), tes réglages actuels restent sauvegardés » (texte et traductions : tâche 12).
  - Tests : défaut selon le schéma (≥ : garder ; < : instantané), autre choix possible, instantané le plus récent de la version visée et pas ceux des autres versions, sans instantané (garder seul), retour avec reprise de l'instantané de bout en bout (instantané avant l'échange, restauration appliquée, copie de l'état courant, historique et dictionnaire intacts), retour en gardant (rien de programmé), retour échoué (rien de programmé), veilleur qui remet l'état d'avant quand la restauration était programmée, choix refusé sans instantané.
- Pièges :
  - Un instantané n'est pris que si `de` ≠ `vers` : un retour vers la version qui tourne n'existe pas, mais dans un test la version visée doit différer de `CARGO_PKG_VERSION` (0.14.x).
  - Les réglages repris viennent de l'instantané « en quittant X » : tout réglage changé depuis est perdu (copié dans `avant-import-<date>/`) ; la page doit le dire.
  - Pas d'essai réel : le chemin « reprendre » (restauration au premier lancement de la version visée) n'est essayé qu'en test ; à essayer sur le dépôt d'essai à la tâche 13 (retour avec schéma plus ancien, puis avec schéma égal et « reprendre » choisi).
  - Le retour du veilleur (version visée qui ne démarre pas) et « Revenir » (`.old` gardé) ne passent pas par ce choix : le premier restaure selon le schéma, le second aussi (`revert_with`) ; seul le retour choisi dans la liste propose le choix.
- Relais :

## Tâche 12

- Fait (session E, 30/11/2026, non poussé) : page « Mise à jour » (`ui/src/tabs/Update.svelte`) refaite autour des tâches 10 et 11. `vitest` 204 tests verts (dont `i18n.test.ts` : chaque texte a sa traduction, `Help`/`HelpEn` de même structure), `svelte-check` 0 erreur, `npm run build` passe.
  - **Boutons** : « Chercher une nouvelle version », « Réinstaller la version X », **« Choisir une version »** (nouveau), « Revenir à la version précédente (X) ».
  - **Choisir une version** : liste des versions vérifiables (`api/update/versions`) avec date, taille et « plus récente / version installée / plus ancienne » ; « Choisir » appelle `version-check` (relue et revérifiée côté serveur).
  - **Retour** (version plus ancienne choisie) : encadré « Revenir à la version X ? » (source, taille, « plus ancienne, plus proposée toute seule, la version actuelle est gardée »), choix des réglages en deux boutons radio (garder les actuels / reprendre ceux d'en quittant cette version, du jj/mm/aaaa), défaut = celui du serveur (D4). Texte du « Cas particulier » (§ 2.2) quand la version visée ne sait pas lire les réglages actuels ; texte d'avertissement s'il n'y a aucun instantané (lecture seule). Confirmation avant installation, puis `install` avec `settings`.
  - **Carte « Comment ça marche ? »** : sections « Choisir une autre version » et « Installer à la main une version d'avant la 0.14.0 » (par système : fichier à télécharger, quoi remplacer, sauvegarde d'abord, ce qui manque aux anciennes versions) ; **Aide FR et EN** : une question de plus (« Comment choisir une autre version, ou en remettre une d'avant la 0.14.0 ? »). Traductions dans `locales/en.ts`.
- Pièges :
  - **Pas vu à l'écran** : ni Playwright (`docs/TESTS.md`) ni essai réel de la page ; la liste et le retour ne parlent à GitHub que sur le dépôt d'essai (tâche 13). À regarder à l'essai du lot 2 : mise en page de l'encadré de retour et de la liste.
  - Le guide d'installation à la main est dans la page et l'Aide (FR/EN), **pas** dans les six `docs/INSTALLATION_*.md` : à ajouter si tu veux le retrouver dans les guides d'installation.
  - `up_to_date` d'un retour est vrai côté serveur : la page teste `goBack` avant lui (sinon « Tu as déjà cette version »).
  - La page ne montre pas encore de bouton de retour pour une version *plus récente* déjà choisie autrement que par le flux normal « Installer » (même code qu'une mise à jour : voulu).
- Relais :

## Tâche 13

- Fait (session F, 30/11/2026) : essai réel du lot 2 sur Mac, PC Linux et PC Windows, puis publication. Dépôt d'essai `scarou/scriibe-essai`, branche locale `essai-maj-lot2` (fusion `-s ours` de l'historique du dépôt d'essai, jamais poussée vers `origin`), versions signées par la clé d'essai : **0.14.90** (manifeste annonçant `settingsSchema` 1), **0.14.91** et **0.14.92** (schéma 2), **0.14.93** (manifeste annonçant 3). Les trois derniers numéros ne changent que `Cargo.toml` ; 0.14.90 et 0.14.93 portent en plus un bloc de commentaire Rust `/* pub const SETTINGS_SCHEMA … */` placé avant la vraie constante : le script de signature lit le premier `pub const SETTINGS_SCHEMA` du fichier, donc le manifeste ment, le code reste en schéma 2 (moyen de tester les deux cas sans changer le comportement de l'application).

| Essai | Mac | Linux | Windows |
|---|---|---|---|
| Liste : 0.14.9x triées, aucune 0.13.x, actions juste (`update`, `reinstall`, `go-back`) | oui (API + page vue au navigateur) | oui (par la fenêtre) | oui (par la fenêtre) |
| Mise à jour par la liste (0.14.90 → 0.14.92 / 0.14.93) | oui | oui (fenêtre) | oui (fenêtre) |
| Retour vers 0.14.90 (schéma annoncé 1 < 2) : défaut « reprendre », réglage repère rendu, état courant copié dans `avant-import-…` | oui | oui (fenêtre) | oui (fenêtre) |
| Retour avec « garder » choisi contre le défaut : repère inchangé, pas de nouveau `avant-import` | oui | non essayé | non essayé |
| Retour vers 0.14.92 (schéma égal) : défaut « garder », « reprendre » choisi : repère rendu | oui | oui | oui |
| Historique, dictionnaire intacts | contenu identique | contenu identique (réécriture des flottants seulement) | identique |
| Version d'avant 0.14.0 refusée (message « installation à la main ») | non essayé | oui | non essayé |
| Relance après réinstallation | oui | oui | non essayé |

  Pilotage : l'auteur a fait les clics de la fenêtre sur Linux et Windows (liste, mise à jour, retour avec le choix par défaut) ; le reste par l'API locale (`api/update/*`, jeton de `instance.url`), même code que les boutons. Le Mac a été piloté seul, la page vue dans le navigateur de l'application. Aucune correction n'a été nécessaire à l'essai.
- Pièges :
  - **zsh ne découpe pas `set -- $var`** : une boucle `for pair in "a b"` dans le shell de l'outil a lancé `publier_macos.sh` sans numéro et poussé un commit « version  » (vide) sur le dépôt d'essai (sans conséquence) ; écrire un script `bash`.
  - **Un instantané se prend à chaque mise à jour** (nommé `<quittée>-vers-<visée>-<date>`) ; c'est le **veilleur** (restauration en cas d'échec) qui dépend de `schema_change`, comparé au `SETTINGS_SCHEMA` de la version qui tourne. Pour « reprendre » vers une version, il faut qu'un instantané `en quittant` cette version existe.
  - La restauration réécrit l'historique ? **Non** : seules des réécritures de flottants (`1.8316882859999999` pour `1.831688286`) ; comparer l'historique par contenu, pas par somme.
  - Windows : `ssh … powershell -Command` avec JSON ou plusieurs lignes se casse (shell `cmd`) ; passer par un script `.ps1` copié avec `scp` et un corps JSON dans un fichier.
  - Remise en état : le Mac a bien réécrit `fr.scriibe.app.plist` (LaunchAgent) et le PC Linux `fr.scriibe.Scriibe.desktop` vers la copie d'essai ; rétablis depuis les copies faites avant l'essai. Sur Windows, jonction `models` retirée par `rmdir` avant la suppression du dossier d'essai. `rm -rf` est refusé par l'outil : `rm -r` sur Linux, `Remove-Item` sur Windows, `mv` pour le Mac.
  - Le code n'a pas été envoyé par `git bundle` : aucune compilation sur les PC n'était nécessaire (les zips des Releases d'essai suffisent, copiés par `scp`).
  - Non essayé : « Revenir » (`.old`) sur les trois après un choix ; un retour pendant une installation (M5, route non testée) ; GitHub limité à 60 appels par heure sans jeton (la liste coûte 1 + 2 par Release depuis 0.14.0).
- **Relecture avant publication** (agent distinct, 30/11 ; détail non gardé) : 0 bloquant, 2 importants et 1 mineur corrigés avant 0.15.0, un test chacun (1027 tests verts) : **I1** (`refuse_version_left` notait « refusée » toute version quittée par un retour choisi ou « Revenir » : le veilleur n'aurait pas retiré cette version si on la réessayait et qu'elle plantait ; nouvelle liste `quittees` de `mise-a-jour.json`, `pending_update::leave`, `was_refused` pour le message de la page, `auto_check_skips` lit les deux listes) ; **I2 et M1** (`settings_change` : une restauration d'instantané choisie rend `schemaChange` vrai même à schéma égal, car la 0.14.0 efface `restaurationProgrammee` au premier démarrage). **Restent pour une 0.15.1 (carnet)** : M2 (`api/update/install` ne reçoit pas la version confirmée : deux fenêtres peuvent s'écraser), M3 (textes de la page : « elle ne sera plus proposée » désigne la version quittée, « repartira de ceux que tu avais » affiché aussi avec « garder »), M4 (ligne « Choisir » sur la version installée inutile), M5 (messages Rust nouveaux sans traduction anglaise dans `en-server.ts`), M6 (échec réseau de la liste affiché comme « aucune version vérifiable », `codesign` relancé à chaque ligne), M7 (garde `revert` pendant une installation = contrôle de route, pas une exclusion), M8 (préparation « reprendre » ratée après l'échange : seulement au journal), M9 (`chosen` n'écarte pas les préversions), M10 (guide à la main : ne dit pas que l'historique peut perdre des champs ; Mac `~/Applications` ; date d'instantané en UTC ; reprise de `activeProfile` non essayée).
- **Ajouts** : aucun (l'auteur n'a fait aucune demande nouvelle pendant la session).
- **CI complète de la 0.15.0** (lancement manuel, Linux + Windows + macOS) : deux tests cassés trouvés, que la CI Linux de l'envoi seule ne montrait pas (elle avait déjà échoué à la 0.14.0 sans être relevée) : `a_reinstall_is_refused…` (Release factice sans zip Linux : assistant `checked_here`) et les tests du manifeste sous Windows (fins de ligne CRLF sur les données signées : `.gitattributes`, `testdata/* -text`). Après correction : cinq tâches vertes. **Piège** : un envoi + un lancement manuel dans le même groupe de concurrence, le second annule le premier ; lancer le manuel seul.
- **Sortie : version 0.15.0 en brouillon** sur `scarou/Scriibe`, étiquette `v0.15.0`, commit `813ae05` (Release Mac déposée, workflows Windows et Linux lancés ; signature du manifeste et publication par l'auteur : `git switch --detach v0.15.0`, `tools/signer_manifeste.sh 0.15.0`, puis `git switch main` ; ensuite vérifier que la Release est « Latest »).
- Relais :

## Tâche 14

- Fait (session G, 30/11/2026) : (1) **Cadrage** `docs/CADRAGE_MISES_A_JOUR.md` § 4.3 (nouveau point « Moteurs en liste ouverte, essai par cycle de vie » : exigence de `CADRAGE_MOTEURS_DICTEE.md` § Conception 6, format du lot 1 inchangé ; nommage des dossiers versionnés), § 4.4 (ordre codé) et § 8 (ligne du lot 3). (2) **Code** : module `crates/engines/src/managed.rs` (`Lifecycle` `Server`/`PerCall`/`Helper`, `KNOWN_ENGINES` = whisper et llama en `Server`, `parse_engines` en liste ouverte, `version_folder`, `actuels.json` : `current_folder`, `with_current`, `write_current` atomique, ordre de recherche `search` avec `Origin` géré/ancien rangement/système, `describe` pour la page) ; `manifest.rs` lit `engines` (`Manifest.engines`), `update.rs` le porte dans `Latest.engines` et écrit une ligne au journal par moteur ignoré au début d'une installation (`log_engines`) ; `WhisperLauncher::searched` et `LlamaLauncher::searched` (réglage), `find_binary` retiré (remplacé par `managed::search`) ; réglage `useSystemEngines` (cœur, propre à l'ordinateur, lu au lancement), case « Utiliser d'abord les moteurs du système » et version des moteurs dans la page Installation (FR/EN), paragraphe « Quelle version des programmes ? » dans l'Aide (FR/EN) ; écart noté dans `docs/ECARTS.md`. Tests : `managed.rs` (9 : moteur connu lu, **id ou cycle de vie inconnus ignorés**, cycle de vie différent, entrées illisibles, dossiers, `actuels.json` qui garde l'inconnu et que lit une 0.14, écriture atomique, **ordre de recherche avec et sans moteur système, avec et sans le réglage**, `PATH` compté comme système, version affichée), `manifest.rs` (2 : `future.json` signé dont les moteurs sont ignorés, manifeste du lot 3 lu), `update.rs` (1 : ligne au journal), réglages (1). `cargo test --workspace` : 1039 passés ; clippy (aussi `--features scriibe-cli/depot-essai`) et fmt propres ; vitest 204, svelte-check 0 erreur.

**Format d'`engines` dans le manifeste (lot 3, format 1 inchangé).** Objet `{id: entrée}` (la forme déjà présente dans `testdata/future.json`, que les 0.14 et 0.15 ignorent en entier) :

```json
"engines": {
  "whisper": {
    "lifecycle": "Server",
    "version": "v1.9.5",
    "files": {
      "windows-x64": {"cpu":    {"name": "whisper-bin-x64.zip", "size": 0, "sha256": "<64 hex>", "requiredOptions": ["-m", "--host", "--port", "-l", "-t", "-ac"]}},
      "linux-x64":   {"cpu":    {"name": "scriibe-whisper-server-linux-x64.zip", "size": 0, "sha256": "<64 hex>", "requiredOptions": ["…"]}},
      "macos-arm64": {"metal":  {"name": "scriibe-whisper-server-macos-arm64.zip", "size": 0, "sha256": "<64 hex>", "requiredOptions": ["…"]}}
    }
  },
  "llama": {
    "lifecycle": "Server",
    "version": "b8123",
    "files": {
      "windows-x64": {"cpu":    {"name": "llama-b8123-bin-win-cpu-x64.zip", "…": "…", "requiredOptions": ["<REQUIRED_OPTIONS de llama.rs>"]},
                      "vulkan": {"name": "llama-b8123-bin-win-vulkan-x64.zip", "…": "…"}},
      "linux-x64":   {"cpu":    {"…": "…"}},
      "macos-arm64": {"metal":  {"name": "llama-b8123-bin-macos-arm64.zip", "…": "…", "root": "build/bin"}}
    }
  }
}
```

- Entrée : `lifecycle` (`Server`, `PerCall`, `Helper`), `version` (lettres, chiffres, `.`, `_` ; **pas de tiret**), `files.<système>.<variante>`. Variante : minuscules et chiffres (`cpu`, `vulkan`, `metal`). Fichier : `name` (nom exact dans la Release de **Scriibe**, sans `/` ni `\`), `size` (> 0), `sha256` (64 hex), `requiredOptions` (facultatif : options que `--help` doit connaître, tâche 15), `root` (facultatif : dossier du zip dont le contenu devient le dossier versionné, chemin relatif sans `..` ; le programme doit se trouver à la racine du dossier versionné, là où une 0.14 le cherche).
- Lecture (`managed::parse_engines`) : identifiant absent de `KNOWN_ENGINES`, cycle de vie inconnu, ou cycle de vie différent de celui que cette version attend pour cet identifiant → moteur ignoré, **une ligne au journal** (« moteur « parakeet » ignoré : inconnu de cette version »), jamais une erreur ; entrée sans version lisible → ignorée de même ; système inconnu, variante mal nommée ou fichier illisible → seulement cette variante ignorée ; `engines` absent → aucun moteur, rien au journal. Champs inconnus ignorés partout.
- Dossier versionné : `engines/<id>/<version>-<variante>/` (`managed::version_folder`) ; `actuels.json` : `{"whisper": "v1.9.5-cpu", "llama": "b8123-vulkan"}`, réécrit par `managed::write_current` (fichier `.actuels.json.<pid>.tmp` du même dossier, `fsync`, renommage avec réessais sous Windows, `fsync` du dossier sous Unix) ; les autres clés (moteur d'une version plus récente) sont gardées telles quelles.

**Format d'`engines.lock.json`** (racine du dépôt, à remplir par la tâche 17 ; lu par la CI et par `tools/signer_manifeste.sh`, pas par l'application) :

```json
{
  "format": 1,
  "engines": {
    "llama": {
      "lifecycle": "Server",
      "version": "b8123",
      "upstream": "ggml-org/llama.cpp",
      "files": {
        "windows-x64": {
          "cpu":    {"name": "llama-b8123-bin-win-cpu-x64.zip", "from": "ggml-org", "size": 0, "sha256": "<64 hex>", "requiredOptions": ["…"]},
          "vulkan": {"name": "llama-b8123-bin-win-vulkan-x64.zip", "from": "ggml-org", "size": 0, "sha256": "<64 hex>", "requiredOptions": ["…"]}
        },
        "macos-arm64": {"metal": {"name": "llama-b8123-bin-macos-arm64.zip", "from": "ggml-org", "size": 0, "sha256": "<64 hex>", "root": "build/bin", "requiredOptions": ["…"]}},
        "linux-x64":   {"cpu":   {"name": "scriibe-llama-server-linux-x64.zip", "from": "ci", "workflow": "release-linux.yml", "requiredOptions": ["…"]}}
      }
    },
    "whisper": {"lifecycle": "Server", "version": "v1.9.5", "upstream": "ggml-org/whisper.cpp", "files": {"…": "…"}}
  }
}
```

- Les mêmes clés que le manifeste (le script de signature recopie `lifecycle`, `version`, `name`, `root`, `requiredOptions` et **recalcule** `size` et `sha256` sur les fichiers de la Release), plus : `upstream` (dépôt d'origine), par fichier `from` = `ggml-org` (zip repris de la Release `version` d'`upstream` : `size` et `sha256` **épinglés dans le verrou**, la CI refuse un zip différent avant de le recopier dans la Release de Scriibe) ou `ci` (compilé par le workflow nommé dans `workflow` : pas de somme dans le verrou, la compilation n'est pas reproductible ; l'attestation de provenance la remplace, vérifiée par le script).
- Monter un moteur = changer `version`, les noms et les sommes dans le verrou, dans une nouvelle version de Scriibe (§ 4.1 a).

**Choix faits ici** (et pourquoi) : objet `{id: entrée}` plutôt qu'un tableau (un identifiant ne peut pas apparaître deux fois ; forme déjà essayée par les 0.14 avec `future.json`) ; un dossier par version **et** variante (passer de CPU à Vulkan à version égale garde les deux) ; le moteur rangé par Scriibe avant les moteurs gérés (`engines/<id>/` sans version, Windows et Linux) passe **avant** le système (c'est déjà un moteur de Scriibe ; le réglage remet le système en tête) ; réglage lu **au lancement** seulement (un moteur ne change jamais au milieu d'une session, comme pour la bascule de la tâche 15) ; `PATH` compté comme système.
- Pièges :
  - `managed_candidate_on_disk` lit le **vrai** `actuels.json` de la machine, même dans les tests des lanceurs (déjà le cas en 0.14) : un `actuels.json` sur la machine de test peut changer le programme trouvé par `tests/server.rs` (qui utilise un `FakeFs` : sans effet tant que le dossier désigné n'est pas dans la fausse liste).
  - La page Installation lit l'origine par une recherche fraîche à chaque rafraîchissement, avec le réglage courant : après avoir coché la case, elle montre ce qui servira **au prochain lancement**, pas forcément ce qui tourne.
  - Non vérifié à l'écran : la case et la version affichée (à voir à l'essai du lot 3, tâche 18). Clippy Windows non lancé (pas de mingw sur le Mac).
- Relais :

## Tâche 15

- Fait (session G, 30/11/2026) : moteurs comme **étape de la mise à jour** (§ 4.3, R14, R15, R27), en deux commits (`c04b404` moteurs, puis branchement).
  - **Processus** (`runtime.rs`) : `Spawner::run` (programme lancé une fois, entrée écrite puis fermée, sorties lues sur des fils à part, plafond 1 Mo, arrêt au délai) et `Spawner::port_free` ; `FakeWorld` : `set_runner` (réponse et durée programmées, délai dépassé → `timed_out`), `runs`, `occupy_port` (un serveur lancé sur un port pris s'arrête).
  - **Essai par cycle de vie** (`trial.rs`) : `Server` = `check_help` (options obligatoires du manifeste dans `--help`, 20 s), démarrage par `EngineServer` sur un **port de réserve** (whisper 8278, llama 8279) avec le modèle configuré, requête courte (`whisper_request` : `/inference` sur le WAV embarqué, 200 + champ `text` ; `llama_request` : `/v1/chat/completions`, 8 jetons, texte non vide), arrêt toujours ; `PerCall` (code 0 + texte non vide en moins de 30 s) ; `Helper` (première ligne = objet JSON en moins de 30 s) ; `Candidate` + `try_candidate` ; `Step` (options, démarrage, requête) nommée dans l'erreur ; `sample_wav` (1 s, 16 kHz, son de 440 Hz faible, généré : aucune voix enregistrée dans Scriibe).
  - **Étape** (`engine_update.rs`) : `prepare` (déjà en service ou version quittée par un retour sous la même version de Scriibe → rien ; sinon téléchargement, **taille et SHA-256 avant décompression**, décompression dans `engines/<id>/.essai-<dossier>`, programme présent, **arrêt du moteur en service**, essai, puis renommage en `engines/<id>/<version>-<variante>` ; tout échec supprime le dossier d'essai, rien n'est basculé), `switch` (juste avant l'échange : `actuels.json` + `etat.json`), `undo` (échange raté : les deux fichiers remis). `update.rs::run_update` : moteurs d'abord (un échec ou le réseau absent → « rien n'est échangé », l'application n'est pas téléchargée), application ensuite, bascule, échange, annulation si l'échange échoue. `web/engines_step.rs` : `in_service` (Whisper si choisi, llama.cpp si mise au propre activée et locale), `variant_for` (variante en service, sinon Vulkan si l'ancien rangement Windows l'avait, sinon `cpu`, sinon la première), `step` (refus si une dictée est en cours ; un moteur à la fois), `try_program` (lanceur sur port de réserve, modèle configuré, carte graphique du réglage).
  - **Retour automatique** (`rollback.rs`) : état `engines/etat.json` (`previous`, `failures`, `rolledBack`, `refused` avec la version de Scriibe) ; `EngineServer::set_start_hook` + `StartReport` (démarré, programme absent, **modèle absent**, **port pris** (vérifié après l'échec), échec propre au moteur) ; `decide` : deuxième échec propre de suite + version précédente + aucun retour encore → essai de la précédente (`Watch::report`, sur un fil à part), réussi → `actuels.json` réécrit, programme changé à chaud (`Binary` partagé par les lanceurs, serveurs normal et court de Whisper), version quittée notée « refusée » jusqu'à la version suivante de Scriibe, message à la page (`engine_notices`, page Installation, FR/EN) ; sinon la vraie cause au journal. Seul un moteur **géré** est surveillé.
  - Tests : `crates/engines/tests/managed_engines.rs` (10, `FakeWorld` : essai `Server` réussi sur le port de réserve et arrêté ; échec à chaque étape nommé ; `PerCall` et `Helper` factices réussis et ratés (code, vide, délai, JSON) ; essayé dans le dossier d'essai, rien de basculé avant `switch`, `undo` ; chaque échec (réseau, somme, taille, essai) sans bascule ni dossier ; version refusée non réessayée ; **deux échecs propres → un seul retour** ; **pas de retour si le modèle manque, si le port est pris** ou si la précédente ne passe pas l'essai ; démarrage réussi signalé), `rollback.rs` (3), `update.rs` (2 : étape ratée ou hors ligne → ni téléchargement ni échange ; bascule juste avant l'échange, annulée s'il échoue), `engines_step.rs` (2 : seuls les moteurs en service, variante). `cargo test --workspace` : 1056 passés ; clippy (aussi `depot-essai`) et fmt propres ; vitest 204, svelte-check 0 erreur.
- Choix faits ici (et pourquoi) : bascule **à l'échange** et non à l'essai (une version ne tourne jamais avec d'autres moteurs que les siens, R15) ; dossier essayé tel quel s'il est déjà là (gardé d'une version précédente : pas de nouveau téléchargement) ; requête whisper jugée sur un champ `text` présent (un son sans parole peut donner un texte vide) ; essai de la version précédente au retour **sans** contrôle d'options (on ne connaît plus son manifeste) mais avec démarrage et requête ; programme changé à chaud au retour, sans relancer Scriibe ; un seul `Watch` actif par moteur, branché au lancement du serveur de la page.
- Pièges :
  - **Décompression encore à plat partout** (`downloads::unzip_flat_bytes`), `root` ignoré : le Mac (`ditto`, sans aplatir, R16), les doublons et la bombe de zip sont la **tâche 16**.
  - **Retour de Scriibe par le veilleur ou « Revenir »** : ne remet pas encore `actuels.json` (tâche 16, retour qui rétablit les moteurs de la version visée).
  - `PerCall` réel : le WAV embarqué est un son, pas une voix ; un vrai `parakeet-cli` pourrait rendre un texte vide → au lot C, embarquer un court échantillon de voix (pas celle de l'auteur).
  - `Helper` : protocole supposé (WAV sur l'entrée, fin d'entrée, une ligne JSON) ; le compagnon Apple (lot B) fixera le sien, le crochet se remplace sans toucher au reste.
  - Le délai d'essai d'un serveur est celui de son démarrage normal (whisper 30 s, llama 2 min) ; la mise à jour peut donc durer quelques minutes avec deux moteurs ; la page affiche seulement « en cours » pendant ce temps (pas de progression par moteur).
  - Non essayé pour de vrai : aucun vrai `whisper-server` ni `llama-server` lancé par l'essai (tests `FakeWorld` seulement) ; à voir à l'essai du lot 3 (tâche 18), avec un manifeste d'essai qui porte `engines` (tâche 17).
- Relais (30/11/2026, session G à 35 % de contexte : la tâche 16 passe à une session G2, Opus · Moyen) :
  - Fait : tâche 14 (`a809905`) et tâche 15 (`c04b404`, `5cb332e`), commits locaux, rien de poussé ; 1056 tests Rust, vitest 204.
  - En cours : rien (arbre propre hormis `docs/YOUTUBE.md` et `tools/__pycache__/`, jamais commités).
  - Prochain pas, tâche 16 :
    1. **Décompression** : `web/engines_step.rs::step`, fermeture `extract` (aujourd'hui `downloads::unzip_flat_bytes`, `root` ignoré). Ajouter au zip des moteurs le refus des entrées de même nom (à plat) et un plafond de taille décompressée (bombe de zip), § 4.2 ; Mac : `ditto -x -k` (comme `update.rs::unpack_app`) dans le dossier d'essai, sans aplatir, puis contenu de `root` remonté à la racine du dossier versionné (liens symboliques et `@rpath` gardés, R16). `engine_update::prepare` vérifie déjà que le programme est à la racine.
    2. **Retour de Scriibe** : « revenir à » (lot 2) passe déjà par `Updater::start` → `run_update` → l'étape prépare et bascule les moteurs du manifeste visé (dossiers gardés réutilisés, sinon retéléchargés et vérifiés) ; une version visée sans `engines` (lots 1 et 2) garde les moteurs actuels (`step` rend une liste vide). Restent : **« Revenir » (`update::revert`, `.old`) et le veilleur** (retour automatique de l'application), qui ne touchent pas `actuels.json` : la version rétablie tournerait avec les moteurs de la quittée. Piste : noter dans `version-precedente.json` (ou à côté) le contenu d'`actuels.json` d'avant la bascule (l'`Undo` de `engine_update::switch`) et le remettre au retour.
    3. **Nettoyage** (D5) : après une bascule réussie, garder 2 dossiers versionnés par moteur (en service + `previous` d'`etat.json`), supprimer les autres et les `.essai-*` restés ; jamais un dossier désigné par `actuels.json` ou `previous`. Moment proposé : au premier démarrage réussi de la nouvelle version (après « démarrée » du veilleur), pas avant l'échange (un retour de Scriibe en aurait besoin).
    4. Un test par cas restant du § 4 (Tests) : zip avec doublon ou trop gros refusé, nettoyage au-delà de deux, Mac sans aplatissement (test sur un zip à sous-dossier, `ditto` seulement sur Mac).
  - Pièges : voir ci-dessus (tâches 14 et 15) ; `managed_candidate_on_disk` lit le vrai `actuels.json` de la machine ; clippy Windows impossible sur le Mac ; tests du dossier temporaire nommés `scriibe-t15-*` (en ajouter avec un autre préfixe).

## Tâche 16

- Fait (session G2, 30/11/2026) :
  - **Retour de Scriibe qui rétablit les moteurs** : « revenir à » (liste, lot 2) passait déjà par l'étape des moteurs du manifeste visé (dossier gardé essayé sans téléchargement, sinon retéléchargé et vérifié ; version visée sans `engines` → moteurs actuels gardés). Ajouté pour **« Revenir »** et le **veilleur** : `engines/avant-mise-a-jour.json` (`engine_update::remember`, écrit par `run_update` après un échange réussi, sauf réinstallation : version de Scriibe qui s'en va + contenu d'`actuels.json` et d'`etat.json` d'avant la bascule, ou tels quels sans bascule) ; `engine_update::restore_for(version)` les remet si la note est pour cette version (`update::revert` ; veilleur par `Ports::restore_engines`, avant la relance de l'ancienne version).
  - **Décompression** (`web/downloads.rs`) : `unpack_engine` remplace `unzip_flat_bytes` dans l'étape. Partout : refus de deux entrées de même nom (sans la casse), plafond de 2 Gio décompressés (`MAX_UNPACKED`, taille annoncée **et** octets réellement écrits), contenu de `root` seul. Mac : `check_tree` (chemins enfermés, doublons, plafond, liens symboliques relatifs sans `..`), puis `ditto -x -k` dans un dossier brut et contenu de `root` remonté par renommages (liens et sous-dossiers gardés, R16).
  - **Nettoyage (D5)** : `engine_update::clean`, lancé sur un fil à part quand la nouvelle version écrit « démarrée » (`commands::announce_started`, seulement après une mise à jour) : par moteur, garde le dossier en service, `previous` d'`etat.json` et celui d'`avant-mise-a-jour.json` ; supprime les autres dossiers versionnés et les `.essai-*`. Ne touche ni aux fichiers (ancien rangement), ni aux dossiers d'un autre nom, ni à un moteur sans dossier en service.
  - Tests (7) : `downloads.rs` (doublon refusé à plat et sans aplatir ; trop gros refusé, juste au plafond accepté ; `root` seul ; lien hors du dossier refusé ; **Mac** : zip `ditto` à sous-dossier, lien symbolique et droits gardés), `managed_engines.rs` (retour : dossier gardé réutilisé sans téléchargement, sinon retéléchargé, somme fausse refusée ; nettoyage au-delà de deux), `update.rs` (moteurs notés à l'échange, remis pour la bonne version seulement, rien noté à une réinstallation, notés tels quels sans bascule), veilleur (moteurs remis avant la relance, pas sans retour). `cargo test --workspace` : 1063 passés ; clippy (aussi `depot-essai`) et fmt propres. Interface non touchée.
- Choix faits ici (et pourquoi) : une note à part dans le dossier des moteurs plutôt que dans `version-precedente.json` (écrite par le code des moteurs, lisible par le veilleur sans dépendre du format du lot 2) ; nettoyage au premier démarrage réussi et non à la bascule (un retour du veilleur a encore besoin des anciens dossiers) ; plafond 2 Gio (≈ 13 fois un llama Vulkan, laisse de la marge à une variante plus lourde) ; noms comparés sans la casse (disques du Mac et de Windows).
- Pièges :
  - `restore_for` est appelé avec la version de `version-precedente.json` (« Revenir ») ou `pending.from` (veilleur) : ces deux versions doivent être écrites comme `current_version()` (sans `v`), c'est le cas aujourd'hui.
  - Le dossier brut et le zip de `ditto` sont dans le dossier d'essai (`.scriibe-brut`, `.scriibe-moteur.zip`), supprimés à la fin ; un nom identique dans `root` serait écrasé (improbable).
  - Plafond sur Mac vérifié sur la taille **annoncée** seulement (`ditto` écrit lui-même) ; le zip est déjà vérifié par sa somme signée avant.
  - Non essayé pour de vrai : vrai zip `macos-arm64` de llama.cpp (`@rpath`, Gatekeeper), « Revenir » et veilleur avec moteurs : à l'essai du lot 3 (tâche 18). Clippy Windows non lancé (pas de mingw sur le Mac).
- Relais : rien en cours ; tâche 17 en session H (Sonnet).

## Tâche 17

- Fait (session H, 30/11/2026) : la CI recopie et vérifie les moteurs des trois systèmes, le signataire les met dans le manifeste, Scriibe ne cherche plus rien « parmi les dernières Releases ».
  - **Verrou** `engines.lock.json` (format de la note § Tâche 14, plus `from`, `workflow`, `source`, `commit`) : whisper.cpp **`b5907`** (zips Windows de `ggml-org` ; `whisper-server` compilé depuis le commit épinglé `5eaee0c…` pour Linux et pour Mac Metal) et llama.cpp **`b12859`** (zips Windows CPU et Vulkan repris tels quels ; Linux et Mac remballés en zip depuis les `.tar.gz` de `ggml-org`, dont taille et SHA-256 sont épinglés dans `source`). Cinq zips de `ggml-org` ou remballés, sommes lues dans l'API GitHub (`digest`), rien téléchargé à la main. Options obligatoires de llama = `REQUIRED_OPTIONS` de `llama.rs` (test) ; whisper : `--model --host --port --language --threads --audio-ctx` (présentes dans `--help` de b5907 sur les trois systèmes).
  - **CI** `.github/workflows/release-moteurs.yml` (remplace `release-linux-moteurs.yml`, **mêmes noms de zip Linux** : les Scriibe 0.14 et 0.15 les trouvent encore) : un travail par système (`windows-latest`, `ubuntu-22.04`, `macos-latest`) qui lance `tools/moteurs_ci.sh <système>` : zips `ggml-org` refusés si taille ou SHA-256 diffèrent du verrou, whisper compilé (commit vérifié contre le verrou), llama remballé, puis **chaque zip décompressé comme Scriibe le fait** (Mac : `ditto`) et `--help` cherché pour chaque option obligatoire ; attestation (`actions/attest-build-provenance`, identité `release-moteurs.yml`, distincte de celle de l'application) et dépôt dans le brouillon. Lancement à la main sans étiquette = essai à blanc (rien n'est envoyé). `parakeet-cli` non compilé (D4).
  - **Signataire** `tools/signer_manifeste.sh` : si le commit de l'étiquette a un `engines.lock.json`, chaque zip du verrou doit être dans le brouillon, attesté par `release-moteurs.yml` (même commit, même étiquette), ceux de `ggml-org` conformes aux sommes épinglées ; tailles et sommes **recalculées** ; bloc `engines` fabriqué par `tools/engines_manifeste.jq` (champs de la CI laissés de côté). Sans verrou : manifeste inchangé (lots 1 et 2).
  - **Code** `web/downloads.rs` : plus de `release_asset` (les 30 dernières Releases) ni de llama Linux non épinglée ; les boutons de programmes (Windows : whisper, llama CPU, llama Vulkan ; Linux : whisper, llama) lisent le manifeste **signé de la version installée** (`update::installed()`), prennent le zip de la Release de Scriibe, vérifient taille et SHA-256 **avant** de décompresser (`install_engine`), rangent dans `engines/<id>/<version>-<variante>/` (`root` respecté) et remettent `actuels.json` (atomique). Refus clair si la version installée n'a pas de manifeste vérifiable ou d'`engines`. `scriibe verifier-mise-a-jour` liste maintenant les moteurs du manifeste pour ce système et ce qui manque dans la Release. Textes FR/EN des deux boutons Linux mis à jour.
  - **Essai (dépôt d'essai seulement)** : version **0.15.90** (commit `bd0868a` sur `scarou/scriibe-essai`, fusion « ours » pour pousser sans `-f`) : les trois workflows (Windows, Linux, moteurs) verts, Release publiée avec 10 fichiers (3 de l'application, Mac compris, + 7 zips de moteurs : Windows whisper, llama CPU et Vulkan ; Linux whisper et llama ; Mac whisper et llama), attestations vérifiées par le signataire (clé d'essai), manifeste signé avec `engines` (whisper `b5907`, llama `b12859`, 3 systèmes chacun). **Accepté par le code de la tâche 14** : `scriibe verifier-mise-a-jour` (compilé avec `depot-essai`) lit les deux moteurs Mac sans rien ignorer et les trouve dans la Release. Tests : `cargo test --workspace` 1068 passés (dont `crates/engines/tests/lock.rs` : le verrou est lu sans rien ignorer, chaque fichier a son origine et sa vérification, options de llama = celles du code, `downloads.rs` : zip du manifeste rangé et mis en service, somme ou taille fausse refusée avant décompression, programme absent refusé sans rien laisser), clippy (aussi `depot-essai`) et fmt propres, vitest 204.
- Choix faits ici (et pourquoi) : **un seul workflow** `release-moteurs.yml` à trois travaux (une identité d'attestation pour tous les moteurs, un seul fichier à relire par le signataire) plutôt qu'un par système ; **whisper `b5907` pour les trois systèmes** (les zips Windows de whisper.cpp sont publiés sous une étiquette de build `bNNNN`, jamais sous `v1.9.x` : `v1.9.6` n'a aucun fichier) et compilation Linux/Mac depuis le commit de cette même étiquette, pour qu'un moteur ait **une** version ; llama.cpp `b12859` = la plus récente avec les quatre fichiers ; sommes épinglées d'après l'API (`digest`) puis revérifiées par la CI sur les fichiers eux-mêmes ; archives Linux et Mac **remballées** (ggml-org ne publie plus de zip pour elles) avec les liens symboliques gardés sur Mac (`zip -y`, `ditto` à l'arrivée) ; moteur installé par bouton **sans essai de démarrage** (clic explicite, et le retour automatique surveille son démarrage) alors que la mise à jour l'essaie ; le workflow d'application n'a pas changé.
- Pièges :
  - `macos-14` : « configuration not supported » (le travail est annulé sans journal) → `macos-latest`. `jq` de Windows termine ses lignes par CR LF : une option lue avec `\r` « manquait » dans `--help` (filtré dans `moteurs_ci.sh`). `printf … | grep -q` sous `pipefail` : tube coupé = faux « option absente » (remplacé par des chaînes ici).
  - Windows : `whisper-bin-x64.zip` a un dossier `Release/` (`root`) et contient aussi `parakeet-cli.exe`, ignoré ; `llama-server.exe` du zip llama est un lanceur de 10 Ko avec `llama-server-impl.dll` à côté (un seul dossier, pas d'aplatissement à craindre).
  - Un zip Mac de llama garde tous les `.dylib` et liens du dossier du programme (≈ 17 Mo) ; `whisper-server` Mac ne lie que des bibliothèques système (Accelerate, Metal, MetalKit, Foundation) : **Metal embarqué à confirmer par un vrai lancement** (tâche 18).
  - Monter un moteur : voir `docs/CLOTURE.md` (« Monter un moteur ») ; une montée change le verrou **et** donc une version de Scriibe (§ 4.1). Les sommes sont à relire dans l'API : un zip `ggml-org` republié sous le même nom fait refuser la CI, pas silencieusement passer.
  - Publier sur le dépôt d'essai depuis le dossier de travail : `git worktree add` (pas de changement de branche ici), fusion `-s ours` de `essai/main` pour pousser sans `-f`, `echo oui | tools/publier_macos.sh`. L'étiquette locale `v0.15.90` et le dossier de travail d'essai sont supprimés ; `target/release/scriibe` est recompilé sans `depot-essai`.
  - **Non essayé pour de vrai** : lancement des binaires sur les trois systèmes (la CI ne lance que `--help`), Gatekeeper et `@rpath` du zip Mac, Vulkan sur une vraie carte, les boutons de la page (nécessitent une version **publiée** avec manifeste : `update::installed()` lit la Release de la version installée), une mise à jour qui emporte les moteurs : tout cela est la tâche 18.
- Relais : tâche 18 (session I). Prêt pour elle : la Release d'essai `v0.15.90` (Latest du dépôt d'essai) porte application et moteurs des trois systèmes, manifeste signé par la clé d'essai ; installer une 0.15.0 puis la mettre à jour vers elle exerce l'étape des moteurs (essai du vrai `whisper-server` et `llama-server`, jamais fait). **Page Mac** : encore « Homebrew seulement » (texte et aucun bouton Mac) ; `engine_of` (`downloads.rs`) accepte ajouter `whisper-server-mac` → `("whisper","metal")` et `llama-server-mac` → `("llama","metal")` (items, `offered`, traductions) pour le passage de D2.

## Tâche 18

- Fait (session I, 30/11/2026) : essai réel du lot 3 sur Mac, PC Windows et PC Linux, dépôt d'essai `scarou/scriibe-essai`, branche locale `essai-maj-lot3` (fusion `-s ours` de `essai/main`, jamais poussée vers `origin`, supprimée ici après report des correctifs sur `main`). Copies d'essai **isolées jusqu'aux moteurs** (voir Pièges) ; installations de l'auteur intactes sur les trois machines (vérifié à la fin : LaunchAgent identique, `.desktop` identique, dossiers `engines/` réels non touchés, Scriibe réelle de Windows toujours lancée). Aucun `git bundle` : les zips des Releases d'essai suffisent (comme à la tâche 13). Versions signées par la clé d'essai : **0.15.90** (départ, tâche 17), **0.15.91** (cible normale, moteurs réels des 3 systèmes), 0.15.93 et 0.15.94 (moteur cassé jamais essayé, voir Pièges), **0.15.95** (cible normale avec les boutons Mac), **0.15.96** (whisper factice cassé, version de moteur `b5907.casse`). Le numéro 0.15.92 est perdu (CI ratée : pas de `zip` sous Git Bash de Windows, Release supprimée).

| Essai | Mac | Windows | Linux |
|---|---|---|---|
| Mise à jour 0.15.90 → 0.15.91 avec moteurs : téléchargement, taille et SHA-256, essai du **vrai** serveur sur le port de réserve, bascule | oui : whisper `b5907-metal` (Metal embarqué, aucun `.metallib` à côté) et llama `b12859-metal` ont passé l'essai (≈ 18 s) | oui : `b5907-cpu` et `b12859-cpu` | oui : `b5907-cpu` et `b12859-cpu` (llama activé en changeant `cleanupEngine` dans la copie) |
| Dictée réelle avec le moteur géré | oui, à la touche, dans Notes (« Bonjour, ceci est un essai de dictée… » : bien transcrit, mis au propre par llama géré, 8 s dont 6,5 s de démarrage du serveur normal après une « boucle vue » de whisper court : déjà vue 6 fois avec Homebrew) | transcription d'une phrase de synthèse (`say`, WAV 16 kHz) par le `whisper-server.exe` géré, appelé à la main : texte juste | idem sur Linux |
| Version des moteurs affichée | oui, page Moteurs et modèles : « b5907 (metal), géré par Scriibe — chemin » | via `api/status` (`engine.origin = managed`, version, variante) | idem |
| Retour de Scriibe (« Revenir », 0.15.91 → 0.15.90) rétablit les moteurs d'avant | oui : plus de moteur géré, retour à Homebrew (`actuels.json` supprimé) | oui | oui |
| Réinstaller / mettre à jour sans changement de moteur (0.15.91 → 0.15.93, 0.15.94, 0.15.95) | oui : aucun essai de moteur, aucun téléchargement | oui | oui |
| **Moteur cassé** (0.15.96, whisper factice `b5907.casse` qui annonce les options mais s'arrête) | refusé : « essai raté à l'étape « démarrage »… rien n'est échangé » ; reste en 0.15.95, `actuels.json` inchangé, aucun dossier d'essai laissé | idem | idem |
| Boutons « installer les moteurs » (nouveaux sur Mac) | oui : zips du manifeste signé de la version installée, rangés dans `engines/<id>/<version>-metal/` avec liens symboliques, `llama` géré passe une phrase d'essai (`api/trial/sample`) | existants (tâche 17), non repris | existants, non repris |

- **Corrections faites sur `main`** (tests voir ci-dessous) :
  1. **Boutons Mac** (`web/downloads.rs`, `Install.svelte`, FR/EN) : `whisper-server-mac` et `llama-server-mac` (cases `("whisper","metal")`, `("llama","metal")`), offerts sur Mac seulement ; la carte « Les programmes » du Mac propose les deux boutons et garde Homebrew en alternative. **Pourquoi** : la 0.15.0 n'a pas l'étape des moteurs, donc la mise à jour 0.15.0 → 0.16.0 **ne bascule aucun moteur** ; sans bouton, un Mac sans Homebrew n'aurait eu de moteur qu'à la mise à jour suivante, et le Mac de l'auteur serait resté sur Homebrew jusque-là.
  2. **Textes** : la page Installation et l'Aide (FR et EN) disaient « sur Mac, les programmes viennent de Homebrew : rien ne se télécharge ici » ; ils disent maintenant que ce sont ceux de Scriibe, Homebrew restant possible.
  3. **Outils d'essai** : `SCRIIBE_MOTEUR_CASSE` (`tools/moteurs_ci.sh`, `tools/moteur_casse.c`, `release-moteurs.yml`, refusée sur `scarou/Scriibe`) ; `docs/CLOTURE.md` (isolation des moteurs, moteur cassé).
- Pièges :
  - **Les moteurs ne suivent pas `SCRIIBE_DATA`** : `engines_folder()` vient de `HOME` (Mac), `XDG_DATA_HOME` (Linux) ou `LOCALAPPDATA` (Windows). Une copie d'essai qui met à jour avec des moteurs aurait écrit dans ceux de l'installation réelle. Isolation retenue : Mac `open -n --env HOME=… --env SCRIIBE_DATA=… Scriibe.app` (aussi le LaunchAgent), Linux `XDG_DATA_HOME=…` (aussi le raccourci du menu : rien à remettre), Windows `LOCALAPPDATA=…` par une tâche planifiée `/IT` supprimée à la fin. Sans changement de code (`SCRIIBE_ENGINES` aurait demandé une version de plus).
  - **Un moteur de même version que celui en service n'est ni téléchargé ni essayé** (`prepare` : « déjà en service » → rien). Un moteur factice de même numéro (0.15.93, 0.15.94) a donc été installé sans aucun essai. Pour essayer un refus : une **autre version de moteur**, et seulement lettres, chiffres, `.` et `_` (`b5907-casse` est lu « version illisible » et le moteur ignoré, 0.15.94).
  - Le moteur factice de Windows demande `from = ci` dans le verrou d'essai (le zip n'est pas celui de `ggml-org`) ; Git Bash de Windows n'a pas `zip` (7z).
  - La variable `SCRIIBE_MOTEUR_CASSE` est lue au démarrage de chaque travail « moteurs » : la poser après la fin de ceux de la version normale précédente, la supprimer dès ceux de la version cassée finis.
  - **Premier lancement d'une copie sur le Mac : sa touche écoutait aussi** : la copie (même identifiant de bundle, mêmes autorisations) et la Scriibe réelle ont toutes deux réagi à une dictée de l'auteur dans Notes (14:38, 163 signes collés par la copie, peut-être en double) ; pour l'essai de dictée, la Scriibe réelle a été fermée (`kill -TERM`), puis relancée par `open`.
  - La phrase d'erreur d'un essai de démarrage de whisper (« modèle illisible ? ») est celle du démarrage normal : elle peut faire croire à un modèle absent alors que c'est le moteur qui s'arrête (à reprendre au lot 4 si le cas se présente).
  - `api/update/install` demande `{"confirmed":true}` et `api/update/check` avant ; Windows : `curl.exe` et fichiers `.ps1` copiés avec `scp` (guillemets et accents du shell `cmd` cassent les commandes longues).
  - Linux : lancer la copie par SSH marche pour l'API (« touche indisponible » attendu), jamais pour la touche (mémoire de session).
  - **Non essayé pour de vrai** : retour automatique d'un moteur **en service** qui tombe (deux échecs propres, version précédente réutilisée : tests `FakeWorld` seulement, il faut deux versions réelles d'un moteur), veilleur de l'application avec moteurs changés dans la même mise à jour, Vulkan sur une vraie carte, Gatekeeper sur un zip Mac téléchargé par un navigateur (les zips de l'application ne portent pas de mise en quarantaine), dictée à la touche sur Windows et Linux avec moteurs gérés (moteur appelé à la main), mise à jour depuis une vraie 0.15.0 (la clé d'essai n'est pas dans sa version).
  - **À savoir pour le Mac de l'auteur** : 0.15.0 → 0.16.0 ne change aucun moteur (Homebrew reste en service) ; le passage aux moteurs gérés se fait par les deux boutons de la page Installation (ou à la mise à jour suivante) ; retour : case « Utiliser d'abord les moteurs du système » (au prochain lancement), ou « Revenir » juste après une mise à jour qui a basculé, ou suppression du dossier `~/Library/Application Support/Scriibe/engines/`. Homebrew n'est jamais touché.
- Ajouts : aucun (l'auteur n'a fait aucune demande nouvelle). Idée notée pour le carnet : mettre en service les moteurs du manifeste au premier démarrage après une mise à jour qui n'avait pas l'étape (0.15.x → 0.16.0), au lieu d'attendre les boutons ou la mise à jour suivante.
- **Relecture avant publication** (agent distinct, 30/11 ; détail non gardé hors de la session) : 0 bloquant, 2 importants, 10 mineurs ; aucun zip de moteur n'est décompressé avant le contrôle de taille et de SHA-256. **Corrigés avant 0.16.0** (un test chacun, 1070 tests verts) : **I1** (`stop_running` revérifie qu'aucune dictée n'a commencé juste avant d'arrêter le moteur en service : le téléchargement dure des minutes ; refus « dictée en cours : réessaie », dossier d'essai supprimé), **I2** (`in_service` ne compte pas un moteur dont un programme du système passe avant, réglage « moteurs du système » coché et programme trouvé : un essai raté du moteur géré refusait toute mise à jour), **M9** (garde de `SCRIIBE_MOTEUR_CASSE` insensible à la casse). **Restent pour une 0.16.1 (carnet)** : M1 (les boutons d'installation lisent le zip sans plafond ni contrôle https, `update::download` à réutiliser ; pas de reprise du `.part`), M2 (un bouton ne fait ni essai ni `record_switch` : `previous` périmé, dossiers qui s'accumulent ; un dossier jugé bon par son nom seul), M3 (ports de réserve 8278/8279 fixes sans contrôle), M4 (sortie du moteur d'essai non gardée au journal ; message « voir llama-server.log » trompeur), M5 (nettoyage trop large : tout dossier `<mot>-<minuscules>` non gardé disparaît, et tout `.essai-*`), M6 (écritures d'`actuels.json` et d'`etat.json` sans verrou), M7 (renommage du dossier d'essai sans reprises sous Windows), M8 (version installée lue chez GitHub à chaque clic), M10 (message de retour automatique non traduisible : passer par un modèle `t()` avec valeurs).
- **Sortie : version 0.16.0 en brouillon** sur `scarou/Scriibe`, étiquette `v0.16.0`, commit `e4c12f0` (Release Mac déposée, workflows Windows, Linux et moteurs lancés ; signature du manifeste et publication par l'auteur : `git switch --detach v0.16.0`, `tools/signer_manifeste.sh 0.16.0`, puis `git switch main` ; ensuite vérifier que la Release est « Latest » et que `engines` est dans le manifeste).
- Relais (30/11/2026, session I à 36 % de contexte) :
  - Fait : tâche 18 (essai réel, corrections, relecture, brouillon 0.16.0) ; commits locaux poussés sur `origin/main` (dernier : `e4c12f0` puis ce relais).
  - En cours : rien dans le code ; attendre la fin de la CI de `v0.16.0`, puis la signature et la publication par l'auteur.
  - Prochain pas : **tâche 19** du découpage (ROADMAP n°23 : lots 1 à 3 faits avec versions et commits, lot 4 à découper ; `/carnet` : lignes du 13/11 et du 16/11 Faites, 17/11 et 20/11 restent Transmises ; aucune ligne « Publier la version » en attente ; entrée `log.md` du vault). Y ajouter au carnet : mettre en service les moteurs du manifeste au premier démarrage après une mise à jour qui n'avait pas l'étape (0.15 → 0.16), et les mineurs de la relecture (M1 à M8, M10) pour une 0.16.1. Ajouter aussi à `log.md` la ligne de livraison de la 0.16.0 (`## [AAAA-MM-JJ] livraison | scriibe 0.16.0 : … · relu : oui, 2 défauts corrigés (+1 mineur) · test du bug : sans objet`).
  - Pièges : voir § Tâche 18 ; ne pas lancer `publier_macos.sh` ici (déjà fait pour 0.16.0).

## Tâche 19

- Fait (30/11/2026) : ROADMAP n°23 (lots 1 à 3 faits avec commits, lot 4 à découper, moteur de dictée découpable) ; carnet : lignes du 13/11 et du 16/11 Faites et archivées, 17/11 et 20/11 restent Transmises, deux lignes ajoutées (0.16.1 : M1 à M8 et M10 ; moteurs mis en service au premier démarrage après 0.15 → 0.16) ; aucune ligne « Publier la version » en attente ; `log.md` du vault (MAJ et livraison).
- Pièges : aucun.
- Relais : rien en cours ; prochain chantier : découper le lot 4 et le choix du moteur de dictée avec /superviser.

## Orchestration

Essai du 29/11/2026 : une session Opus · Élevé (« Orch · tâches 4 à 8 ») lance les sessions B et C sur Sonnet, vérifie chaque tâche en lecture seule (commit et fichiers, tests du code touché relancés, note, critère du tableau) et enchaîne. Session A vérifiée avant le lancement : commits `4144f49` à `24c06f9`, 959 tests Rust, 204 Vitest, svelte-check sans erreur.

| Tâche | Session | Modèle · effort | Vérification | Retours envoyés | Contexte en fin de tâche |
|---|---|---|---|---|---|
| 4 | B | Sonnet · Moyen | juste du premier coup (`ac87162` ; cli 166, Vitest 204) | — | 14 % |
| 5 | B | Sonnet · Élevé | juste du premier coup (`866c893` ; platform + core 593) | — | 23 % |
| 6 | B | Sonnet · Élevé | juste du premier coup (`d7557da` ; platform + cli 424) | — | 29 % |
| 7 | C | Sonnet · Élevé | juste du premier coup (`c6d985d` ; platform + cli 445 ; les 9 cas du § 3 (Tests) couverts) | relais demandé : 27 % ≥ 25 %, la session allait attendre « tâche 8 » sans l'appliquer (`16373ac`) | 27 % |
| 8 | C2 (relais de C) | Sonnet · Moyen | juste après retours : 1ʳᵉ vérification, Aide non touchée et commande `scriibe revenir` sans chemin réel ; 2ᵉ, contenu juste mais `docs/YOUTUBE.md` commité → échec, arrêt, l'auteur fait retirer le fichier (`55454b1`, `df88c4d`, `96f2ee0`) | 2 : Aide FR/EN et commande réelle par système ; commit refait sans `docs/YOUTUBE.md` | 19 % |

Fin : `cargo test --workspace` 1003 passés ; Vitest 204 ; rien poussé ; `docs/YOUTUBE.md` et `tools/__pycache__/` non suivis.

**Bilan**
- Tâches justes sans retour : 4 / 5 (4 à 7) ; la tâche 8 l'est après 2 retours.
- Interventions de l'auteur : 3 (archiver B, archiver C, retirer `docs/YOUTUBE.md` du commit), plus une question de suivi. Aucune autorisation demandée par une session.
- Sessions : B (4 à 6), C (7), C2 (8, relais). Orchestrateur : 15 % de contexte après la tâche 7, aucun relais.

**À changer à la consigne**
1. Relais : l'orchestrateur lit le taux de la session avant d'envoyer « tâche N+1 » ; à 25 % ou plus, il demande le relais au lieu d'envoyer la tâche. La session C ne l'a pas fait d'elle-même.
2. Fichiers jamais commités : les mettre dans `.git/info/exclude` (local, hors dépôt) au lieu de compter sur chaque session ; à défaut, imposer `git add <chemins>` dans chaque consigne.
3. Journal : le tenir hors de la note tant qu'une session code dans le même dossier (il partirait dans ses commits) ; le reporter à la fin, comme ici.
4. « Dans l'aide » : écrire « onglet Aide (`Help.svelte` et `HelpEn.svelte`) » ; « l'aide » a été lu comme l'onglet Mise à jour.
5. Archivage : autoriser l'orchestrateur à archiver une session vérifiée sans demander (réversible) ; deux interventions sur trois en viennent.
6. Étape 0 : « § Tâches 0 à 3 remplies » aurait arrêté l'essai pour une ligne vide (tâche 0, commits présents) ; dire « commits et critères présents ».

### Tâches 9 bis à 12

Deuxième essai, le 30/11/2026 : une session Opus · Élevé (« Orch · tâches 9 bis à 12 ») lance la session E (Sonnet), vérifie chaque tâche en lecture seule et enchaîne ; journal tenu hors de la note pendant que E codait. Tâche 9 vérifiée avant le lancement : commits `a75207a` à `43a7c26`, étiquette `v0.14.0` sur `1a0c743`, Release « Latest » avec manifeste et signature.

| Tâche | Session | Modèle · effort | Vérification | Retours envoyés | Contexte en fin de tâche |
|---|---|---|---|---|---|
| 9 bis | E | Sonnet · Élevé | juste du premier coup (`696a4d4` ; workspace 1010 ; un test par point M3 à M6) | — | 14 % |
| 10 | E | Sonnet · Élevé | juste du premier coup (`2c433ad` ; workspace 1015 ; liste filtrée, sans manifeste absente, ancien refusé hors « revenir à », plancher 0.14.0) | — | 19 % |
| 11 | E | Sonnet · Élevé | juste du premier coup (`7952e2e` ; workspace 1024 ; « utilisateurs jamais touchés » couvert par le test de restauration de la tâche 6, même chemin `restore::apply_pending`) | — | 23 % |
| 12 | E | Sonnet · Moyen | juste du premier coup (`421bcaa` ; Vitest 204 dont `i18n.test.ts`, svelte-check 0 erreur ; Aide FR/EN) | — | 26 % |

Fin : rien poussé ; chaque commit ne contient que ses fichiers. Non vérifié : la page à l'écran, et les appels GitHub de la liste et du choix (`versions`, `chosen`) : à l'essai du lot 2 (tâche 13).

**Bilan**
- Tâches justes sans retour : 4 / 4.
- Interventions de l'auteur : 2 (première consigne collée dans une session Opus, renvoyée ; archivage de E à faire à la main : l'app l'a refusé à l'orchestrateur, session « gardée pour l'utilisateur »). Aucune autorisation demandée par la session E.
- Pas de relais : E finit à 26 % (seuil lu avant chaque envoi) ; orchestrateur à 15 % après la tâche 10.

**À changer à la consigne**
1. Archivage : l'app refuse d'archiver une session ouverte à l'écran ou épinglée ; ne pas l'ouvrir pendant l'orchestration, ou garder « propose-moi d'archiver » en repli.
2. Tâche d'interface : dire dans la vérification ce qui tient lieu de « vue à l'écran » (capture Playwright, `docs/TESTS.md`) ou la reporter explicitement à l'essai du lot.
3. Critère partagé avec une tâche précédente (utilisateurs intacts, tâche 6) : préciser qu'un test existant sur le même chemin de code suffit.

### Tâches 14 à 17

Troisième essai, le 30/11/2026 : une session Opus · Élevé (« Orch · tâches 14 à 17 ») lance G (Opus), G2 (relais de G, Opus) et H (Sonnet), vérifie chaque tâche en lecture seule et enchaîne ; journal tenu hors de la note pendant que les sessions codaient. Tâche 13 vérifiée avant le lancement : étiquette `v0.15.0` sur `813ae05`, Release « Latest » avec manifeste et signature.

| Tâche | Session | Modèle · effort | Vérification | Retours envoyés | Contexte en fin de tâche |
|---|---|---|---|---|---|
| 14 | G | Opus · Élevé | juste du premier coup (`a809905` ; workspace 1039, Vitest 204 ; critère par `managed.rs` : `an_unknown_engine_or_lifecycle_is_ignored_without_error`, `search_order_takes_the_managed_engine_first_unless_the_setting_prefers_the_system`) ; case « moteurs du système » et version affichée : à voir à l'essai du lot 3 (tâche 18) | — | 24 % |
| 15 | G | Opus · Élevé | juste du premier coup (`c04b404`, `5cb332e` ; workspace 1056 ; `managed_engines.rs` : chaque échec sans bascule, deux échecs propres → un seul retour, `PerCall` et `Helper` factices) | relais (35 % ≥ 25 %) écrit par G d'elle-même (`24bf459`) | 35 % |
| 16 | G2 (relais de G) | Opus · Moyen | juste du premier coup (`64351fb` ; workspace 1063 ; chaque cas du § 4 (Tests) couvert : doublon, plafond, nettoyage au-delà de deux, `ditto` ; « moteur en service arrêté avant l'essai » par l'assertion de `prepare_with` (tâche 15) ; le cas CI est la tâche 17) | — | 20 % |
| 17 | H | Sonnet · Élevé | juste du premier coup (`0de4583` à `9aa1e0e` ; workspace 1068 ; Release d'essai `v0.15.90` vérifiée par `gh release view` : 7 zips de moteurs (Windows whisper, llama CPU et Vulkan ; Linux et Mac whisper et llama), manifeste avec `engines` pour les 3 systèmes, tailles égales aux fichiers ; workflows Windows, Linux et moteurs verts) | — | 29 % |

Fin : rien poussé vers `origin` (`origin/main` toujours `304cbd3`) ; push et Release sur `scarou/scriibe-essai` seulement (autorisés). Non vérifié : lancement réel des moteurs, Gatekeeper et `@rpath` du zip Mac, Vulkan, boutons de la page : tâche 18.

**Bilan**
- Tâches justes sans retour : 4 / 4.
- Interventions de l'auteur : 3 (« continue » pendant la tâche 15 ; lancer G2 et H par leur carte : l'app refuse qu'un orchestrateur réveillé par une fin de tour ou une tâche de fond démarre une session). Aucune question ni autorisation demandée par une session ; aucune signature (manifeste d'essai signé par la clé d'essai).
- Relais : un (G à 35 % après la tâche 15, la session l'a fait d'elle-même). Pause volontaire de 19 min avant G2 : quota de 5 heures à 94 %. Archivage de G, G2 et H par l'orchestrateur, sans refus. Orchestrateur : 15 % de contexte après la tâche 15.

**À changer à la consigne**
1. Lancement d'une session après une autre : l'app ne laisse démarrer une session que sur un message de l'auteur ; un orchestrateur réveillé ne peut que proposer une carte. Prévoir que l'auteur clique la carte (G2, H), ou lancer toutes les sessions dès le premier message quand elles n'ont pas d'ordre imposé.
2. Relais d'une session Opus : une tâche Opus · Élevé de conception consomme ≈ 11 points de contexte par tâche ; avec 24 % après la première, la deuxième dépasse le seuil : prévoir le relais après deux tâches Opus, pas trois.
3. Quota : lire le quota de 5 heures avant d'envoyer une tâche Opus ; au-delà de 85 %, attendre la remise plutôt que de risquer une coupure en pleine tâche.

# Lot 4 (0.16.1)

Découpage : `decoupage-2026-11-30-mises-a-jour-lot-4.md` (vault, `1 - Projets/scriibe/decoupages/`).

## Lot 4 · Tâche 0

- Fait (30/11/2026, Mac de l'auteur, Scriibe 0.16.0) : passage de Homebrew aux moteurs gérés par les deux boutons de la page Installation. Zips du manifeste signé de la v0.16.0 : `whisper-server-macos-arm64.zip` (2 Mo, exécutable 8,2 Mo, Metal embarqué) puis `llama-server-macos-arm64.zip` (16 Mo, essai passé).
- **Versions en service sur le Mac** : whisper `b5907-metal`, llama `b12859-metal` ; `~/Library/Application Support/Scriibe/engines/actuels.json` = `{"llama":"b12859-metal","whisper":"b5907-metal"}`, dossiers `engines/whisper/b5907-metal` et `engines/llama/b12859-metal`. Page Installation : les deux « géré par Scriibe » après redémarrage.
- Dictée réelle (Notes, `scriibe.log`) avec les processus gérés (vérifiés par `ps`) : transcription 6,09 s au premier appui (démarrage à froid de whisper) puis 0,46 s ; mise au propre 0,49 à 0,56 s (llama.cpp, gemma-4-E4B) ; texte juste, « euh » retiré.
- Piège : **les boutons n'échangent pas les serveurs déjà lancés**. Juste après l'installation, la dictée est passée par les serveurs Homebrew encore en cours (`ps` : `/opt/homebrew/bin/…`) ; il faut quitter et relancer Scriibe pour que les moteurs gérés servent. À dire dans l'aide ou le texte du bouton (idée pour la tâche 2 ou le carnet).
- Retour à Homebrew : case « Utiliser d'abord les moteurs du système » (page Installation, effet au prochain lancement), ou suppression de `~/Library/Application Support/Scriibe/engines/` puis relance. Homebrew n'a pas été touché (`/opt/homebrew/bin/whisper-server` et `llama-server` toujours là).

## Lot 4 · Tâche 1

- Fait (30/11/2026, session B) : **M1 et M2** de la relecture du lot 3. Les boutons de programmes de la page Installation passent par le même chemin que la mise à jour : `engines_step::installer` → `engine_update::install_chosen` (téléchargement vérifié, essai par cycle de vie avec les modèles configurés, puis seulement bascule, `record_switch` et nettoyage). Le moteur n'est arrêté qu'au moment de l'essai et jamais pendant une dictée (l'ancien arrêt de llama à la demande est retiré de `api/downloads/start`).
- **M1, réception du zip** (`downloads::fetch_engine_zip`) : `update::open_https` (nouveau, partagé avec `update::download`) refuse toute adresse non https, au départ et à chaque redirection (suivies à la main, 3 au plus) ; plafond = taille du manifeste (une source qui annonce plus, ou qui envoie plus, est arrêtée tout de suite, sans reprise, `.part` supprimé) ; le `.part` (`.<zip>.<4 octets du SHA-256>.part`, jamais le reste d'une autre version) est gardé après une coupure et repris au clic suivant, supprimé dès que le zip est entier ou refusé (taille, SHA-256).
- **M2, essai avant bascule** : un essai raté ne bascule rien (`actuels.json` et `etat.json` intacts), le dossier d'essai disparaît, la page dit la version et l'étape. Réussi : `actuels.json` réécrit, `previous` = ancien en service (plus de `previous` périmé), `clean` supprime les dossiers au-delà du précédent (plus d'accumulation). Un clic sur une version « quittée par un retour automatique » est un choix explicite : l'essai décide (la mise à jour, elle, l'écarte toujours).
- **Dossier jugé bon par son contenu** : `engine_update::mark_verified` écrit `.scriibe-verifie.json` (SHA-256 du zip du manifeste + SHA-256 du programme décompressé) ; `is_verified` exige les deux. Un dossier du bon nom sans marque, ou dont le programme a changé, est retéléchargé et remplacé (mise à jour comprise : `prepare` l'utilise aussi). Conséquence : les dossiers installés par la 0.16.0 (sans marque, dont ceux du Mac de l'auteur) sont retéléchargés s'ils doivent être repris ; le moteur déjà en service n'est pas touché.
- Tests (un par point) : `cli` `a_button_zip_*` (entier et vérifié sans `.part` ; plafond, source qui annonce plus et source qui ment ; coupure définitive → `.part` gardé puis repris à l'octet ; zip refusé → `.part` supprimé ; http refusé) ; `engines` `a_button_that_passes_its_trial_*` (bascule, `previous`, nettoyage, déjà en service), `a_button_whose_trial_fails_switches_nothing_*` (essai raté → rien de basculé, dossier d'essai supprimé), `a_folder_is_trusted_by_its_verified_content_*`, `a_chosen_engine_is_tried_even_if_a_return_*` ; `going_back_*` adapté (dossier gardé = dossier marqué). `cargo fmt`, `clippy -D warnings` et `cargo test --workspace` sans erreur.
- À voir à l'essai (tâche 6) : les boutons sur la page (progression à 100 % pendant l'essai, message d'échec affiché tel quel), un clic réel avec essai du vrai serveur, la reprise d'un `.part` réel. Les messages Rust d'échec sont ceux déjà utilisés par la mise à jour (aucun texte nouveau à traduire, sauf « fichier plus gros qu'annoncé (plus de {n} Mo) » : à ajouter à `en-server.ts` en tâche 2 avec M10).
- Piège : le serveur en marche n'est pas échangé par un bouton (déjà noté à la tâche 0) ; la bascule joue à la prochaine dictée.

## Lot 4 · Tâche 2

- Fait (30/11/2026, session B) : **M3 à M8, M10** de la relecture du lot 3 et la phrase d'erreur d'un essai whisper. Un test par point ; `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` et `vitest` (i18n) sans erreur.
- **M3, ports de réserve** : `trial::free_port(8278|8279)` (essai de `bind` sur 127.0.0.1) rend le port de réserve s'il est libre, sinon un port donné par le système ; `engines_step::try_program` le prend à chaque essai (mise à jour, boutons, veilleur). Test : port occupé par un vrai `TcpListener` → autre port libre ; libre → gardé ; `pick_port` sans réseau.
- **M4, sortie du moteur d'essai** : le lanceur d'essai garde la sortie du serveur dans `essai-<moteur>.log` (dossier de données ; `WhisperLauncher::with_log_file`, llama via son paramètre) ; un essai raté (`server_trial`) en reporte les 4 000 derniers octets au journal avec l'étape. Le message « voir llama-server.log » vient maintenant du fichier de ce lanceur (`server::start_failed_message`) : `essai-llama.log` à l'essai, `llama-server.log` pour le serveur normal. Test : essai raté avec une sortie écrite → ligne au journal et message au bon nom ; essai réussi → rien d'ajouté.
- **Phrase whisper (et llama)** : `Launcher::start_failed(model)` ; `FileSystem::readable` (ouvre et lit un octet). Modèle lisible : « … s'est arrêté au démarrage alors que le modèle est lisible : c'est le moteur qui ne démarre pas (voir …) » ; illisible : « … n'a pas pu démarrer (modèle illisible ? …) » (inchangé). Tests : `a_failed_start_blames_the_model_only_when_it_cannot_be_read` ; `a_server_that_never_gets_ready_*` mis à jour.
- **M5, nettoyage limité** : `engine_update::is_engine_folder` (version `b<chiffres>` ou `v<n.n.n>`, variante `cpu|vulkan|metal|cuda`) et `is_trial_folder` (`.essai-` + un tel nom). `modeles-fr`, `b9-autre`, `.essai-perso`, `b7`… ne sont plus touchés. Test `the_cleaning_removes_only_folders_scriibe_made` ; le test de D5 reste vert.
- **M6, verrou** : `managed::files_lock()` (un verrou pour `actuels.json` et `etat.json`) pris par `write_current`, `rollback::write_state`, `record_switch`, `engine_update::switch` et `undo` (variantes `_locked` pour ne pas le prendre deux fois). Tests : deux fils × 60 bascules sans perte ; une écriture attend tant que le verrou est tenu. Limite : le veilleur relit puis réécrit son état autour d'un essai long sans tenir le verrou (le verrou protège les autres moteurs et `actuels.json`, pas un recouvrement sur le même moteur, rare).
- **M7, renommage** : `managed::rename_dir_retried` (8 essais de 250 ms à 4 s sous Windows, 1 ailleurs) pour le dossier d'essai ; `managed::retry` testé avec un temps simulé.
- **M8, version installée** : `update::installed_once()` (lue chez GitHub une fois par lancement, échec non gardé) pour les boutons ; « Réinstaller » relit toujours. Test `the_installed_release_is_read_once_and_a_failure_is_not_kept`.
- **M10, retour automatique** : `rollback::RETURN_NOTICE` (« {engine} {failed} n'a pas démarré, retour à {previous} ») rempli par `return_notice`, traduit par la page d'après son modèle (`en-server.ts`, même texte, contrôlé par un test Rust qui lit le fichier). Traductions ajoutées à `en-server.ts` : ce modèle, « fichier plus gros qu'annoncé (plus de {n} Mo) : téléchargement arrêté » (tâche 1), les quatre messages de démarrage raté. Test vitest de ces traductions.
- Non fait / à voir : clippy ciblé Windows non lancé (le code ajouté n'a que des `cfg!(windows)` simples) ; l'essai réel d'un port occupé et d'un renommage tenu par un antivirus reste à la tâche 6 si le cas se présente.

### Relais (fin de la session B, 30/11/2026, contexte à 29 %)

- **Fait** : tâche 1 (commit `01aaf62`) et tâche 2 (commit `568040e`), détail dans leurs sections ; tests, fmt et clippy verts à ce commit ; rien poussé.
- **En cours** : rien (arrêt à un point stable).
- **Prochain pas** : tâche 3 du découpage (mise en service des moteurs au premier démarrage après 0.15 → 0.16), puis tâche 4 (retour manuel d'un moteur). Même session de reprise : B2.
- **Pièges et outils à réutiliser** :
  - `engine_update::install_chosen` (essai + bascule + `record_switch` + nettoyage) et `prepare` (sans bascule) ; `Io { fetch, extract, stop_running, trial, log }` se construit comme dans `engines_step::step` / `installer` ; `engines_step::stop_if_idle` refuse pendant une dictée. La tâche 3 peut appeler `step`-like avec `switch` ; la tâche 4 (retour manuel) doit essayer **le dossier précédent déjà gardé** : `prepare` ne convient pas tel quel (il télécharge depuis le manifeste), utiliser `is_verified` pour juger le dossier et `try_program` pour l'essai avec les modèles configurés.
  - Un dossier versionné n'est repris que s'il porte `.scriibe-verifie.json` valide : les dossiers installés par la 0.16.0 (dont ceux du Mac de l'auteur) n'en ont pas. Pour le retour manuel, un dossier précédent sans marque est essayé mais pas « vérifié » : décider s'il est accepté (essai raté = pas de retour) ou retéléchargé.
  - Verrou `managed::files_lock()` : ne jamais le reprendre dans une fonction qui le tient déjà (variantes `_locked`).
  - Mac : le serveur lancé n'est pas échangé par la bascule, elle joue à la prochaine dictée.
  - `fmt` puis `clippy --workspace --all-targets -- -D warnings` puis `cargo test --workspace` (≈ 2 min) ; `cd ui && npx vitest run src/lib/i18n.test.ts` pour les textes (nouveaux textes Rust à traduire dans `en-server.ts`, textes de la page dans `en.ts`, Aide : `Help.svelte` et `HelpEn.svelte`).
  - Commits à faire avec `git add <chemins>` de ses seuls fichiers ; ne pas pousser.

## Lot 4 · Tâche 3

- Fait (30/11/2026, session B2) : **mise en service des moteurs au premier démarrage** d'une version venue d'une mise à jour sans étape des moteurs (0.15 ou avant). `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` et `vitest` (i18n) sans erreur.
- **Déclencheur** : `announce_started` (au premier « démarrée » après un échange) lit `de` dans `mise-a-jour.json` ; si la version qui s'en va est d'avant 0.16.0 (`engine_update::lacked_engine_step`, numéro illisible = oui), `expect_first_start` écrit `engines/premier-demarrage.json` = `{"version", "etat": "attente"}`. Venue d'une 0.16.x (étape des moteurs déjà faite) : rien d'écrit. Une installation à la main sans mise à jour n'est pas concernée (les boutons de la page servent).
- **Exécution** : `web::spawn_first_start` (fil lancé avec la page) attend 1 min, puis appelle `engines_step::first_start` ; dictée en cours (`Busy`) : nouvel essai chaque minute, 15 fois au plus. `first_start` lit le manifeste de la version installée (`update::installed_once`, signé et vérifié), prend les seuls moteurs en service (`in_service`, variante par `variant_for`), puis `engine_update::first_start` : `prepare` par moteur (téléchargement `fetch_engine_zip` plafonné en https avec reprise du `.part`, taille et SHA-256, essai par cycle de vie avec les modèles configurés), puis bascule de tous ensemble (`switch`, `record_switch`, `clean`) seulement si tous passent, comme la mise à jour. Un moteur déjà en service n'est ni téléchargé ni touché.
- **Résultats** : `Done` → état `fait`. Essai raté → `Failed` : moteurs actuels gardés, rien de basculé, dossier d'essai supprimé, état `rate` + message ; la page Installation affiche `FIRST_START_NOTICE` (« Au premier démarrage, les moteurs n'ont pas pu être mis en service ({why}) … », traduit par `en-server.ts`) pour cette version seulement ; pas de nouvel essai. Hors ligne (manifeste ou zip injoignable, manifeste pas encore vérifiable) → `Offline` : rien d'écrit, nouvel essai au démarrage suivant. Dictée en cours (le moteur ne s'arrête pas) → `Busy`, rien d'écrit. Une seule fois par version : `fait` et `rate` ne se rejouent pas.
- Tests (`crates/engines/tests/managed_engines.rs`) : réussi (bascule, `previous` gardé, essai avant rangement), raté (actuels intacts, message pour la page, pas de rejeu), hors ligne (rien changé, réessai réussi au démarrage suivant), dictée en cours, déjà en service (rien de téléchargé, une seule fois), déclencheur selon la version d'origine, modèle du message dans `en-server.ts`.
- Limites : une erreur de réseau en cours de zip (coupure, fichier plus gros qu'annoncé) compte comme « hors ligne » et se réessaie à chaque démarrage (zip plafonné à sa taille, `.part` repris). Le déclencheur et le fil ne se voient qu'à l'essai (tâche 6 : mise à jour réelle venue de 0.15 ; `clean` ne touche pas un moteur sans dossier en service). Aide (`Help.svelte`) non modifiée (la tâche 4 y ajoute la carte du retour manuel).

## Lot 4 · Tâche 4

- Fait (30/11/2026, session B2) : **retour manuel d'un moteur** vers sa version précédente gardée, page Installation. `fmt`, `clippy -D warnings`, `cargo test --workspace`, `vitest` (205) et `svelte-check` sans erreur.
- **Moteur** (`engine_update::go_back`, `previous_folder`, `BackIo`) : le dossier offert est `previous` d'`etat.json`, s'il diffère de celui en service, porte un nom de dossier de Scriibe et a encore son programme. Le retour arrête le moteur (jamais pendant une dictée : `stop_if_idle`), **essaie le programme précédent avec les modèles réellement configurés** (`try_program`, mêmes étapes que la bascule), puis, sous le verrou des fichiers, vérifie que le moteur en service n'a pas changé pendant l'essai, réécrit `actuels.json` et fait `record_switch` avec la version quittée comme nouvelle « précédente » (on peut revenir en avant de la même façon). Aucun dossier supprimé. Le programme du lanceur est changé (`shared_binary().set`) : le moteur arrêté se relance à la prochaine dictée avec la version rétablie.
- **Refus** : essai raté → rien d'écrit (`actuels.json`, `etat.json` intacts), message « {engine} {previous} ne passe pas l'essai ({why}) : pas de retour, {current} reste en service » (la raison est celle de l'essai, par exemple le modèle qui ne se charge pas) ; aucune version précédente ; dictée en cours ; moteur changé pendant l'essai. Modèles de messages en `en-server.ts`.
- **Décision** : le dossier précédent est accepté **sans** la marque `.scriibe-verifie.json` (les dossiers installés par la 0.16.0, dont ceux du Mac de l'auteur, n'en ont pas) : il a déjà servi, et l'essai décide ; un retéléchargement serait inutile hors ligne, quand on veut justement revenir.
- **Page** : route `POST api/engines/back` (409 + message en cas de refus) ; `status` donne `previous` par moteur (seulement si le moteur géré est celui qui sert) ; dans la carte « État de l'installation », une ligne par moteur concerné (« {version} est en service ; la version précédente {previous} est gardée. ») et le bouton « Revenir à la version précédente ({version}) », avec confirmation, « Essai en cours… » pendant l'essai, message de réussite ou de refus. Textes FR et `en.ts` ; Aide : paragraphe « Revenir à la version précédente d'un programme » sous « Quelle version des programmes ? » dans `Help.svelte` et `HelpEn.svelte`.
- Tests (`managed_engines.rs`) : retour réussi (arrêt, essai du précédent, `actuels.json`, `previous` échangé, rien supprimé) ; refusé (modèle illisible : rien changé ; dictée en cours : rien essayé) ; sans version précédente (4 cas : aucun noté, dossier supprimé, précédent = en service, nom étranger) ; moteur changé pendant l'essai ; modèles de messages dans `en-server.ts`.
- Aussi : doublon de la clé « … n'a pas démarré, retour à … » retiré de `en-server.ts` (laissé par la tâche 2, `svelte-check` le refusait).
- À voir à l'essai (tâche 6) : le bouton et sa confirmation à l'écran, un retour réel avec essai du vrai serveur (deux versions réelles de llama.cpp après la tâche 5), le refus par un modèle que la version précédente ne lit pas.

## Lot 4 · Tâche 5

- Fait (30/11/2026, session C) : **llama.cpp monté de `b12859` à `b12864`** dans `engines.lock.json` (Windows CPU et Vulkan, Linux, Mac Metal ; tailles et SHA-256 lus dans l'API GitHub, `source` des archives Linux et Mac mis à jour) ; whisper.cpp reste à `b5907`. Commit `dd068c5` (verrou seul). `cargo test -p scriibe-engines --test lock` : 3 passés (options du verrou = `REQUIRED_OPTIONS`).
- **Pourquoi b12864** : c'est la **seule** étiquette après `b12859` qui existe avec les quatre fichiers (`b12860` à `b12863` n'ont jamais été publiées) ; elle date de 3 h au moment du choix (13:59 UTC) : une montée plus « mûre » n'était pas possible, `b12859` étant elle-même du jour. Le risque est couvert par l'essai de démarrage avant bascule (§ 4.3), qui est le vrai garde-fou, et par les essais ci-dessous.
- **Options** : `llama-server --help` de `b12864` (Mac, exécutable décompressé de l'archive officielle, SHA-256 identique au verrou) contient les 10 options de `REQUIRED_OPTIONS`. Les mêmes contrôles ont passé à la CI sur les trois systèmes (Windows, Linux, Mac : zips décompressés comme Scriibe, `--help` cherché).
- **Modèles** (§ 5, Mac, serveur lancé avec les options de `llama::arguments`) : `gemma-4-E4B_q4_0-it` + assistant MTP (celui de Scriibe : prêt en 4 à 12 s, acceptation du brouillon 42 %, réponse), le même sans assistant, `chocolatine-3b` Q4_K_M (réponse juste), `Qwen3.5-2B` Q4_K_M (prêt, réponse). Refait avec **le programme du zip Mac de la Release d'essai** (rangé par `ditto`) : gemma-4 + MTP répond. **Non essayés : les trois Qwen 2.5 proposés par `downloads.rs`** (0,5, 1,5 et 3 B ne sont pas sur le Mac, rien n'a été téléchargé sans accord ; architecture `qwen2` inchangée dans llama.cpp, et l'essai avant bascule les essaie chez qui les a configurés). Windows et Linux : seulement `--help` (CI), pas de chargement de modèle (tâche 6).
- Piège (ancien, pas une régression) : `latouchecarre-gemma-4…` lancé avec l'assistant MTP de gemma-4-E4B plante (`GGML_ASSERT … ops.cpp:5424`) **aussi avec `b12859`** : Scriibe ne marie un assistant qu'au modèle du même nom (`mtp-<modèle>-<quantification>`), donc ce cas n'arrive pas par Scriibe.
- **Release d'essai `v0.16.90`** sur `scarou/scriibe-essai` (« Latest » du dépôt d'essai ; jamais poussée vers `origin`, étiquette locale supprimée). Numéro choisi : **0.16.90** (entre 0.16.0 et la cible 0.16.1 il n'y a pas de numéro à trois chiffres libre ; 0.16.90 reste au-dessus des essais 0.15.9x, et ne gêne pas la vraie 0.16.1 puisque les dépôts sont distincts). Commit d'essai `ebd2c40` (numéro seul), fusion « ours » `ad1ec2a`, branche locale **`essai-maj-lot4`** (jamais poussée vers `origin`). Trois workflows verts (moteurs, Windows, Linux), 12 fichiers : application des 3 systèmes, 7 zips de moteurs (whisper `b5907` ×3 ; llama `b12864` Windows CPU, Windows Vulkan, Linux, Mac), manifeste et signature. Signataire : attestations vérifiées (application Windows et Linux, 7 zips de moteurs), manifeste signé par la clé d'essai, `engines` = whisper `b5907` et llama `b12864` pour les 3 systèmes. Vérifié : `gh release view`, SHA-256 du zip llama Mac = celui du manifeste, `scriibe verifier-mise-a-jour` (compilé avec `depot-essai`) liste les deux moteurs Mac « dans la Release ».
- **Pour la tâche 6** : départ possible = `v0.15.96` (llama `b12859`, essai déjà publié) ; cible = `v0.16.90` (llama `b12864`) : la mise à jour 0.15.96 → 0.16.90 monte llama. Une version d'essai avec le moteur cassé ou un autre numéro se refait depuis la branche `essai-maj-lot4` (`git worktree add`, nouveau numéro, fusion `-s ours` de `essai/main`, `publier_macos.sh`, `signer_manifeste.sh` depuis le commit de l'étiquette). Le dossier de travail d'essai a été supprimé ; `target/release/scriibe` du dépôt principal n'a pas été touché (compilation dans le dossier d'essai).

## Lot 4 · Tâche 6

## Lot 4 · Tâche 7

## Lot 4 · Orchestration

Essai du 30/11/2026 (4ᵉ orchestration) : une session Opus · Élevé (« Orch · lot 4 · tâches 1 à 5 ») lance B, B2 et C sur Sonnet · Élevé, vérifie chaque tâche en lecture seule (commit et fichiers, tests du code touché relancés, note, critère du tableau) et enchaîne. Tâche 0 vérifiée avant le lancement (`4ceb2fe`, CLAUDE.md pointe sur le découpage, § Tâche 0 remplie).

| Tâche | Session | Vérification | Retours envoyés | Contexte en fin de tâche |
|---|---|---|---|---|
| 1 | B | juste du premier coup (`01aaf62` ; cli + engines 312) | — (rappel : traduire le message de plafond en tâche 2, prévu par la session) | 22 % |
| 2 | B | juste du premier coup (`568040e` ; cli + engines 321, i18n 10) ; clippy Windows impossible sur le Mac (pas de mingw) : à la CI Windows au push | relais demandé : 29 % ≥ 25 % (`5524a58`, § Relais) | 29 % |
| 3 | B2 (relais de B) | juste du premier coup (`6b52246` ; cli + engines 328, i18n 10) | — | 17 % |
| 4 | B2 | juste du premier coup (`505c4cd` ; cli + engines 333, Vitest 205, svelte-check 0 erreur) ; la session a retiré un doublon de clé de `en-server.ts` laissé par la tâche 2, que ma vérification de la tâche 2 n'avait pas vu (svelte-check non lancé) | — | 23 % |
| 5 | C | juste du premier coup (`dd068c5` verrou, `8d181ba` note ; test `lock` 3) ; `gh release view` : `v0.16.90` sur `scarou/scriibe-essai`, 12 fichiers, manifeste signé avec `engines` = whisper `b5907`, llama `b12864` pour Windows CPU/Vulkan, Linux, Mac (tailles = fichiers de la Release) ; rien poussé vers `origin` (8 commits locaux, seule étiquette distante `v0.16.0`) | — | non relevé |

À voir à l'essai (tâche 6) : boutons et retour manuel à l'écran, déclencheur du premier démarrage (mise à jour réelle venue de 0.15), retour automatique avec deux versions réelles, chargement des modèles sous Windows et Linux avec `b12864`, les trois Qwen 2.5 non essayés.

**Bilan**
- Tâches justes sans retour : 5 / 5 ; un seul message hors « tâche N » : la demande de relais.
- Interventions de l'auteur : 0 (archivage de B, B2 et C par l'orchestrateur, sans refus ; aucune autorisation ni signature demandée).
- Sessions : B (1-2), B2 (3-4, relais), C (5). Orchestrateur : 15 % de contexte à la fin, aucun relais. Quota de 5 heures monté à 90 % pendant la tâche 4, sans blocage (remise à zéro juste après).
- Choix de llama `b12864` : seule étiquette publiée après `b12859`, du jour même ; « pas de la veille » n'était pas tenable, l'essai avant bascule reste le garde-fou.

**À changer à la consigne**
1. Vérification de l'interface : lancer `svelte-check` et Vitest entier dès qu'une tâche touche `ui/` ou `en-server.ts`, pas seulement `i18n.test.ts`.
2. Clippy ciblé Windows : impossible sur le Mac sans `gcc-mingw-w64` ; le confier à la CI Windows de la tâche 6 (ou installer mingw par Homebrew, avec accord).
3. Relever le taux de contexte de la dernière session avant de l'archiver (ici perdu pour C).
4. Consigne de la tâche 5 : remplacer « pas de la veille » par « au moins un jour d'ancienneté si possible, sinon dire pourquoi ».
