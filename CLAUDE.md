# CLAUDE.md — Scriibe

Dictée vocale multiplateforme (Windows, macOS, Linux), suite de Scribe (macOS, Swift). Maintenir une touche, parler, relâcher → texte transcrit, mis au propre, collé dans l'appli ouverte.

## Référence

- Le comportement de référence est celui de **Scribe** : dépôt `scarou/scribe` (Swift), à ne **jamais modifier** depuis ce projet. Son `README.md` et son `CLAUDE.md` décrivent le comportement attendu.
- En cas de doute sur un comportement, lire le code Swift de Scribe, ne pas l'inventer. Les écarts voulus se notent dans `docs/ECARTS.md`.
- Ne jamais lire ni commiter de `.env` ni de clé d'API.
- Rien n'est téléchargé (modèle, binaire) sans l'accord de l'auteur : taille et source annoncées d'abord.
- Ne jamais écrire le nom ni l'adresse courriel de l'auteur dans les fichiers du dépôt (code, documentation, journal, tests, interface) : dire « l'auteur ». Seuls `LICENSE`, `Cargo.toml` (champ auteur), `fixtures/media_pause.json` (identifiant réel de Scribe) et `ui/src/lib/about.ts` (rubrique « À propos » de l'Aide, accord de l'auteur du 17/11/2026) les contiennent, voulu.

## Stack visée

- Rust (workspace Cargo) + Tauri 2 (fenêtre WebView2 sous Windows) ; interface web Svelte 5 + TypeScript dans `ui/`, servie par le serveur local de `crates/cli` et embarquée dans l'exécutable (`rust-embed` : construire `ui/dist` **avant** `cargo build`, sinon l'interface est remplacée par un message « Interface absente »).
- `crates/core` : logique de texte pure, sans dépendance système. `crates/engines` : moteurs (processus et clients HTTP). `crates/platform` : interface par système (touche, collage, micro, médias, secrets). `crates/pipeline` : le chef d'orchestre (port de `DictationController`). `crates/cli` : l'exécutable `scriibe` (icône, serveur local de l'interface, fenêtre Tauri) et ses sous-commandes de diagnostic.
- Moteurs de modèles : processus externes `whisper-server` et `llama-server` appelés en HTTP, comme dans Scribe.
- Voir `docs/ARCHITECTURE.md`.

## Règles

- Chaque comportement du cœur est couvert par un cas de `fixtures/` (entrée → sortie attendue, issu de Scribe). Pas de logique de texte sans cas de référence.
- Tout code propre à un système vit derrière l'interface de `crates/platform`, jamais dans le cœur.
- `cargo fmt`, `cargo clippy -- -D warnings` et `cargo test` sans erreur avant tout commit.
- Le prompt envoyé au modèle doit rester identique d'une dictée à l'autre jusqu'à la dictée elle-même (mémoire du serveur) : rien de variable avant elle.
- Textes de l'interface et documentation en français ; identifiants du code en anglais. **Interface en packs de langue** (depuis la tâche 1 du chantier packs) : tout texte de la page passe par `t('texte français')` et a sa traduction dans `langues/en/interface.json` (le même fichier porte les textes venus de Rust) ; `i18n.test.ts` échoue sinon. **Lire `docs/I18N.md`** avant de modifier un texte de l'interface, l'Aide (`langues/fr/aide.md`, à reporter dans `langues/en/aide.md`) ou un guide d'installation (à reporter dans son `.en.md`).
- Pièges déjà rencontrés : `docs/PIEGES.md` (à consulter quand quelque chose résiste).
- Ne jamais lancer `pkill -f` ni `pgrep -f` avec un motif présent dans la commande elle-même (le shell se tue) : utiliser `pgrep -x nom | xargs -r kill`.

## Ce qui part sur Git

- Part sur Git ce qui sert à **utiliser, compiler, tester ou faire évoluer** Scriibe : code, tests, fixtures, packs de langue, outils, CI, guides d'installation, docs de contributeur (ARCHITECTURE, ECARTS, TESTS, I18N, LANGUES, PIEGES), README, CHANGELOG, ROADMAP, LICENSE.
- Reste hors du dépôt, dans `../prive/` (dossier frère, voir ci-dessous), ce qui dit **comment l'auteur travaille** : cadrages, notes et journaux de chantier, journaux d'essai, enquêtes, analyses de dictées, relais, état de reprise (`REPRISE.md`), procédés de clôture et de publication, consignes de session.
- Jamais sur Git : nom de l'auteur (hors les exceptions de « Référence »), adresse, chemins personnels, noms de machines ou de comptes, IP réelles.
- Le code, les fixtures et les docs publiques ne citent jamais une note privée : ce qui doit rester se dit dans le commentaire lui-même, ou dans `docs/ECARTS.md`.
- `.gitignore` porte des filets (`REPRISE.md`, `CLAUDE.local.md`, `*.local.md`, `/prive/`) ; ne pas les retirer.

## Tests

- `cargo test --workspace` rejoue les cas de `fixtures/` (`crates/core/tests/fixtures.rs`, `crates/engines/tests/fixtures.rs`) plus les tests écrits à la main.
- Un cas `invariant` ou `history_scenario` n'a pas de paire entrée → sortie : un test écrit à la main doit **citer son identifiant** (`prompts_005_…` pour `prompts-005`). Le banc d'essai échoue si un cas n'est cité nulle part.
- Un cas de `fixtures/` ne se modifie jamais pour faire passer un test : on corrige le code, ou on note l'écart dans `docs/ECARTS.md`.
- Les moteurs (`crates/engines`) se testent avec `testing::FakeWorld` (horloge, réseau et processus simulés : le temps ne passe que quand on dort). Ne jamais écrire un test qui lance un vrai `whisper-server`/`llama-server` ou touche au réseau, sauf `real_spawner_*` et `http.rs` (processus et serveur locaux inoffensifs).
- Les fausses listes de fichiers des tests se construisent avec `Path::join` (sous Windows, `"/a/b"` et `"/a".join("b")` ne sont pas égaux).
- **Lire `docs/TESTS.md`** avant de tester l'interface (npm, Playwright), de compiler pour Windows (clippy `x86_64-pc-windows-gnu`), ou en touchant aux touches et au crochet clavier, aux prompts (empreinte `4ed86f0c1c154918`), aux fixtures (scripts de vérification) ou au banc de dictée.

## Dépôt

- `scarou/scriibe` (public depuis le 02/11/2026), branche `main`, licence MIT.
- Commit : message court en français, identité Git de l'auteur, déjà réglée sur chaque machine (`git config user.name` et `user.email`, adresse masquée de GitHub) ; ne jamais l'écrire dans un fichier du dépôt.

## Consignes de travail de l'auteur

Hors Git, importées si le dossier existe (sinon ignorées) : @../prive/CLAUDE_PRIVE.md
