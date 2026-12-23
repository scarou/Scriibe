<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/scriibe-logotype-windows-sombre.svg">
    <img src="logo/scriibe-logotype-windows.svg" alt="Scriibe" width="420">
  </picture>
</p>

# Scriibe

🇫🇷 [Version française](README.md) · 💬 [Support page](https://scarou.github.io/scriibe-site/)

**Voice dictation for Windows, macOS and Linux.** Hold a key, speak, release: your speech is transcribed, cleaned up and pasted into whatever application is open — an email, a chat, a document, a search box.

<p align="center">
  <a href="docs/media/scriibe-film-a.mp4"><img src="docs/media/scriibe-film-a.gif" alt="Scriibe in one minute: you speak, it's written" width="100%"></a><br>
  <sub>Full film (68 s, with sound, in French): <a href="docs/media/scriibe-film-a.mp4">scriibe-film-a.mp4</a> · Made with <a href="https://github.com/alchaincyf/huashu-motion">huashu-motion</a></sub>
</p>

Scriibe is the cross-platform successor of [Scribe](https://github.com/scarou/scribe) (macOS, Swift), which remains the **reference for behaviour**. The goal is the same experience on all three systems, from a single code base (Rust + Tauri, with a Svelte interface).

> Most of the project's documentation (architecture, changelog, roadmap, notes on pitfalls) is written in French. The user interface and the in-app Help are available in French, English and Spanish; the installation guides in French and English.

## What it does

- **Hold, speak, release.** The default key is right Ctrl on Windows and right Option on a Mac; it can be changed (a single key or a combination such as Option + F9, on every system). A short sound confirms the start and the end, and an optional on-screen indicator shows the state and the microphone level.
- **Transcription** by [Whisper](https://github.com/ggml-org/whisper.cpp) running on your own computer, or by [Deepgram](https://deepgram.com) online.
- **Cleanup**: a language model removes the “uh”s, adds punctuation and, depending on the mode, rephrases. It runs locally with [llama.cpp](https://github.com/ggml-org/llama.cpp), [LM Studio](https://lmstudio.ai) or [Ollama](https://ollama.com), or online with [OpenRouter](https://openrouter.ai). [Unsloth Desktop](https://unsloth.ai) is supported too.
- **Engines and models** are chosen in the app, where you can also install other engine versions, compare them and go back.
- **Modes**: *Literal* (no model, only your dictated signs and your dictionary), *Simple*, style modes, and **modes of your own** (an instruction and a few examples given to the model).
- **Translation**: add a second key while you hold the dictation key (Shift or ⌘ by default) and the text is pasted translated into English, Spanish, German, Italian or Brazilian Portuguese.
- **Voice commands**: with text selected, say a command instead of dictating: add to the dictionary, surround with brackets or quotes, bold/italic/underline, your own commands that press an app shortcut, or rephrase the selection following a spoken instruction. Holding a dedicated command key also lets you search the web (optionally translated), open an application, start a new email or paste a snippet of your own.
- **Dictionary**: words to write exactly (names, brands, jargon) and “heard → written” corrections.
- **Dictated signs and lists**: say “open parenthesis”, “new line”, “new paragraph”, “dash”, “point one”… and get the sign (these signs are French-specific, as in Scribe).
- **Dictating over a selection** (macOS, Windows and Linux): if a word or group of words is selected, the dictated text replaces it without a capital letter at the start nor a final period, so it fits in the middle of a sentence.
- **History** kept only on your computer, with filters (text, app, period), and **privacy controls**: keep only the statistics, or only the last few days.
- **Dashboard**: words dictated, speed, time saved compared with typing, daily chart, where you dictate.
- **Bench** to measure the speed and quality of your engines and modes, with comparison between runs.
- Pauses music or video while you speak, restores your clipboard after pasting, light/dark/system appearance, French, English and Spanish interface, an in-app **Help** written for non-technical users.
- **Updates**: Scriibe tells you when a newer release exists, and on Windows and on a Mac it can install it for you — no account, no token.

## Install

<p align="center"><a href="https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-macos.dmg"><b>⬇️ Download for Mac</b></a><br><sub>Scriibe-macos.dmg, latest version (Apple silicon Mac, macOS 14 or later)</sub></p>

<p align="center"><a href="https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-windows-setup.exe"><b>⬇️ Download for Windows</b></a><br><sub>Scriibe-windows-setup.exe, latest version (no administrator rights needed)</sub></p>

<p align="center"><a href="https://github.com/scarou/Scriibe/releases/latest/download/installer-scriibe-linux.sh"><b>⬇️ Download for Linux</b></a><br><sub>installer-scriibe-linux.sh, a script to read before running it (Ubuntu 25.04 or later)</sub></p>

Download the latest version from [Releases](https://github.com/scarou/Scriibe/releases), then follow the step-by-step guide for your system:

- **Mac**: [guide](docs/INSTALLATION_MACOS.en.md)
- **Windows**: [guide](docs/INSTALLATION_WINDOWS.en.md)
- **Linux**: [guide](docs/INSTALLATION_LINUX.en.md)

All guides, for beginners and for experienced users:

- **Mac** (Apple silicon, macOS 14 or later): [step by step for beginners](docs/INSTALLATION_MACOS.en.md) · [français](docs/INSTALLATION_MACOS.md) · [guide for experienced users](docs/INSTALLATION_MACOS_EXPERT.en.md) · [français](docs/INSTALLATION_MACOS_EXPERT.md)
- **Windows** (10 or 11, 64-bit): [step by step for beginners](docs/INSTALLATION_WINDOWS.en.md) · [français](docs/INSTALLATION_WINDOWS.md) · [guide for experienced users](docs/INSTALLATION_WINDOWS_EXPERT.en.md) · [français](docs/INSTALLATION_WINDOWS_EXPERT.md)
- **Linux** (Ubuntu 25.04+ with GNOME, or an X11 session; experimental): [step by step for beginners](docs/INSTALLATION_LINUX.en.md) · [français](docs/INSTALLATION_LINUX.md) · [guide for experienced users](docs/INSTALLATION_LINUX_EXPERT.en.md) · [français](docs/INSTALLATION_LINUX_EXPERT.md); you can also build it yourself (see “For developers”).

The local engines (Whisper, llama.cpp) are installed or downloaded from within the application, with your consent for every download; the online engines (Deepgram, OpenRouter) need a personal key.

## Principles

- **Local first**: transcription by `whisper-server` (whisper.cpp) and cleanup by `llama-server`, LM Studio or Ollama. The cloud (Deepgram, OpenRouter) is a choice, never an obligation. Nothing is downloaded without your consent, and keys are stored in the system's credential store (Keychain, Credential Manager).
- **Behaviour is measured**: the text logic is checked against reference cases (`fixtures/`) taken from Scribe; deliberate differences are listed in [docs/ECARTS.md](docs/ECARTS.md) (French).
- **Open**: MIT licence; interface in French, English and Spanish.

## For developers

**Build it yourself.** Prerequisites: [Rust](https://rustup.rs) and [Node.js](https://nodejs.org). The order matters (the interface is embedded in the executable):

```bash
cd ui && npm ci && npm run build && cd ..
cargo build --release
```

The executable is `target/release/scriibe` (`scriibe.exe` on Windows). On a Mac, `tools/faire_app_macos.sh` turns it into a signed `Scriibe.app` (it expects a local code-signing certificate; see the script's header). On Linux the build needs at least `libasound2-dev`.

The workspace is split into `crates/core` (pure text logic), `crates/engines` (Whisper and model processes, HTTP clients), `crates/platform` (per-system layer: key, paste, microphone, sounds, secrets), `crates/pipeline` (the dictation controller) and `crates/cli` (the `scriibe` executable, local web server, Tauri window). The interface is in `ui/` (Svelte 5 + TypeScript). Before a commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and `cd ui && npm run check && npm test && npm run build`. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (French) for the plan, [ROADMAP.md](ROADMAP.md) for the steps and [CHANGELOG.md](CHANGELOG.md) for the history.

**Contributing**: reporting a bug, suggesting an idea, building and running the tests: [CONTRIBUTING.en.md](CONTRIBUTING.en.md).

## Licence

[MIT](LICENSE)
