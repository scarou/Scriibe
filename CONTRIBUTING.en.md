# Contributing to Scriibe

[Version française](CONTRIBUTING.md)

Thank you for your interest. Scriibe is developed in French; issues and pull requests are welcome in English or French.

## Reporting a bug

Open an [issue](https://github.com/scarou/Scriibe/issues) and include:

- the Scriibe version (“Update” tab) and your system (Windows, macOS, Linux with the desktop and Wayland or X11);
- what you did, what you expected, what happened (message shown, indicator, sound);
- if possible the report: “Log and report” tab, “Copy the report” button.

**Read the report before pasting it**: it contains the log, which may name applications or files. Never paste an API key (OpenRouter, Deepgram) or the text of a dictation you do not want to make public.

## Suggesting an idea

Open an issue that describes **the need** (what you want to dictate or do, in which application) before the solution. For a code change, open an issue first to discuss it: this avoids a pull request on something already planned or set aside (see [ROADMAP.md](ROADMAP.md), in French).

## Building

Prerequisites: [Rust](https://rustup.rs) (stable) and [Node.js](https://nodejs.org). On Linux, at least `libasound2-dev`; details per system are in the guides for experienced users ([Windows](docs/INSTALLATION_WINDOWS_EXPERT.en.md), [macOS](docs/INSTALLATION_MACOS_EXPERT.en.md), [Linux](docs/INSTALLATION_LINUX_EXPERT.en.md)).

The interface is embedded in the executable: build it **before** `cargo build`, otherwise the window shows “Interface absente”.

```bash
cd ui && npm ci && npm run build && cd ..
cargo build --release
```

The executable is `target/release/scriibe` (`scriibe.exe` on Windows). The engines (`whisper-server`, `llama-server`) and the models are not in the repository: Scriibe offers them on first launch.

## Running the tests

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cd ui && npm run check && npm test && npm run build
```

Everything must pass before a pull request; the CI runs the same steps. Windows code can also be checked from another system: see [docs/TESTS.md](docs/TESTS.md) (French).

## Code rules

- The code layout is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (French): pure text logic in `crates/core`, everything system-dependent behind the `crates/platform` interface.
- Scriibe follows the behaviour of Scribe (macOS): every text rule is covered by a case in `fixtures/`; a case is never changed to make a test pass. An intended difference from Scribe is recorded in [docs/ECARTS.md](docs/ECARTS.md) (French).
- The text sent to the clean-up model stays identical from one dictation to the next, up to the dictation itself.
- Every interface text goes through `t('texte français')` and has its English translation: see [docs/I18N.md](docs/I18N.md) (French). Adding a language: [docs/LANGUES.en.md](docs/LANGUES.en.md).
- No API key, personal path or machine name in the repository files.
- Known pitfalls are in [docs/PIEGES.md](docs/PIEGES.md) (French).

## Licence

By contributing, you agree that your contribution is published under the project's [MIT licence](LICENSE).
