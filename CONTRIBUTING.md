# Contribuer à Scriibe

[English version](CONTRIBUTING.en.md)

Merci de votre intérêt. Scriibe est développé en français ; les issues et les pull requests sont bienvenues en français comme en anglais.

## Signaler un bug

Ouvrez une [issue](https://github.com/scarou/Scriibe/issues) en indiquant :

- la version de Scriibe (onglet « Mise à jour ») et le système (Windows, macOS, Linux avec le bureau et Wayland ou X11) ;
- ce que vous avez fait, ce que vous attendiez, ce qui s'est passé (message affiché, pastille, son) ;
- si possible le rapport : onglet « Journal et rapport », bouton « Copier le rapport ».

**Relisez le rapport avant de le coller** : il contient le journal, qui peut citer des noms d'applications ou de fichiers. Ne collez jamais une clé d'API (OpenRouter, Deepgram) ni le texte d'une dictée que vous ne voulez pas rendre public.

## Proposer une idée

Ouvrez une issue qui décrit **le besoin** (ce que vous voulez dicter ou faire, dans quelle application) avant la solution. Pour une modification de code, ouvrez d'abord une issue pour en discuter : cela évite une pull request sur un point déjà prévu ou écarté (voir [ROADMAP.md](ROADMAP.md)).

## Compiler

Prérequis : [Rust](https://rustup.rs) (stable) et [Node.js](https://nodejs.org). Sous Linux, au moins `libasound2-dev` ; le détail par système est dans les guides pour connaisseurs ([Windows](docs/INSTALLATION_WINDOWS_EXPERT.md), [macOS](docs/INSTALLATION_MACOS_EXPERT.md), [Linux](docs/INSTALLATION_LINUX_EXPERT.md)).

L'interface est embarquée dans l'exécutable : la construire **avant** `cargo build`, sinon la fenêtre affiche « Interface absente ».

```bash
cd ui && npm ci && npm run build && cd ..
cargo build --release
```

L'exécutable est `target/release/scriibe` (`scriibe.exe` sous Windows). Les moteurs (`whisper-server`, `llama-server`) et les modèles ne sont pas dans le dépôt : Scriibe les propose au premier lancement.

## Lancer les tests

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cd ui && npm run check && npm test && npm run build
```

Tout doit passer avant une pull request ; la CI rejoue la même chose. Le code Windows se vérifie aussi depuis un autre système : voir [docs/TESTS.md](docs/TESTS.md).

## Règles du code

- Le plan du code est dans [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) : logique de texte pure dans `crates/core`, tout ce qui dépend du système derrière l'interface de `crates/platform`.
- Scriibe reprend le comportement de Scribe (macOS) : chaque règle de texte est couverte par un cas de `fixtures/` ; un cas ne se modifie jamais pour faire passer un test. Un écart voulu avec Scribe se note dans [docs/ECARTS.md](docs/ECARTS.md).
- Le texte envoyé au modèle de mise au propre reste identique d'une dictée à l'autre jusqu'à la dictée elle-même.
- Tout texte de l'interface passe par `t('texte français')` et a sa traduction anglaise : voir [docs/I18N.md](docs/I18N.md). Ajouter une langue : [docs/LANGUES.md](docs/LANGUES.md).
- Aucune clé d'API, aucun chemin personnel, aucun nom de machine dans les fichiers du dépôt.
- Les pièges déjà rencontrés sont dans [docs/PIEGES.md](docs/PIEGES.md).

## Licence

En contribuant, vous acceptez que votre contribution soit publiée sous la [licence MIT](LICENSE) du projet.
