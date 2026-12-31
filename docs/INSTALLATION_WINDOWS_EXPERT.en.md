# Scriibe on Windows — guide for experienced users

🇫🇷 [Version française](INSTALLATION_WINDOWS_EXPERT.md)

Other guides: [step-by-step installation for beginners](INSTALLATION_WINDOWS.en.md) · [macOS](INSTALLATION_MACOS_EXPERT.en.md) · [Linux](INSTALLATION_LINUX.en.md)

This guide gathers what is not in the beginners' guide: the version built by the CI (route B), online engines, the engines in detail, the manual update, building from source and publishing a release.

## Installing by hand (zip archive)

The path from before the installer, kept for those who want a folder of their own (USB stick, another drive): download `scriibe-windows-x64.zip` (an attachment of the Release at `https://github.com/scarou/Scriibe/releases`, not “Source code”), right-click → **Extract All…** to `C:\scriibe`, then double-click `scriibe.exe` (SmartScreen: **More info** → **Run anyway**). Started this way, the program keeps a console window, which is its log. This archive is also the one the built-in update downloads: it stays published under this name. The installer (`Scriibe-windows-setup.exe`) refuses to install over an existing `C:\scriibe`: update it from Scriibe.

## Route B: latest version built by GitHub

Useful between two releases, or if the zip is not yet attached to the latest one (the `release-windows.yml` workflow adds it a few minutes after publication).

1. Sign in to GitHub (free account: `https://github.com/signup` if needed; GitHub only lets signed-in people download these files).
2. Open `https://github.com/scarou/Scriibe/actions/workflows/ci.yml`.
3. Click the first run marked with a **green tick**, scroll down to **Artifacts**, click **`scriibe-windows-x64`**. The zip lands in **Downloads**. GitHub deletes these files after 90 days: if the list is empty, ask for a new version.

## The two local engines

Scriibe calls two external programs over HTTP, like Scribe: `whisper-server` (transcription) and `llama-server` (cleanup). The **Programs** card in **Engines and models** downloads them one by one, with size and source shown before you agree:

- `whisper-server`: whisper.cpp with its DLLs;
- `llama-server (CPU)` or `llama-server (Vulkan graphics card)`. The Vulkan version replaces the CPU version: cleanup runs on the graphics card (compare with the CPU timings; to go back, download the CPU version again). The **Dashboard** wizard measures the machine and suggests the matching chain with measured timings.

Both programs take `msvcp140.dll` (Microsoft Visual C++) from Windows: version **14.40 or later** is needed, otherwise they crash at startup (code -1073741819). Scriibe reports it but does not ship it: `https://aka.ms/vc14/vc_redist.x64.exe`. Do not copy the DLL into an engine's folder: Scriibe would refuse that engine as modified.

Models are downloaded from the **Recommended models** and **Add a model from Hugging Face** cards, or dropped by hand into Scriibe's models folder. GGUF files are for cleanup, `ggml-….bin` files for Whisper (**Engines and models → Choose a file…** to point at a file elsewhere). Cleanup can also go through LM Studio or Ollama (list of the server's models, adjustable address).

## Online engines (fallback)

Quicker to set up, or useful on a modest machine, but paid by use (a few cents per dictation): the voice goes to Deepgram, the text to OpenRouter to be cleaned up. You need an account and a key for each: paste each key in **Engines and models → Cloud keys (fallback)**. Keys are stored in the Windows Credential Manager and never displayed.

## Manual update

The built-in installer (**Settings → Update → Check for a new version → Install and restart**) downloads `scriibe-windows-x64.zip` from the latest Release (no account or token), replaces `scriibe.exe` and relaunches Scriibe; the old program stays alongside as `scriibe.exe.old`: it is the previous version, kept for going back; do not delete it. By hand, if it fails or from an older version:

1. Quit Scriibe: right-click the icon near the clock → **Quit**.
2. Download the zip of the latest version (Releases, or route B above).
3. Extract it **into the same folder** (`C:\scriibe`), agreeing to **replace** `scriibe.exe`.
4. Relaunch `scriibe.exe`. Settings, history and dictionary are kept (stored separately).

## SmartScreen warning

Scriibe is not signed (code-signing certificates are paid): SmartScreen announces it on first launch (**More info → Run anyway**). If that button is missing: right-click `scriibe.exe` → **Properties** → **Unblock**.

## Dictation key

By default the **right Ctrl** key held (**Shift** added: translation; another key: cancel), changeable in **Settings → Dictation** (up to three keys). The Windows keyboard hook receives nothing while Scriibe's own window has focus: the page then relays its keys; “Test my key” is done in another window.

## Building from source

Prerequisites: Rust (`x86_64-pc-windows-msvc` target), Node.js, Git. In a working folder (for example `C:\scriibe-dev`):

```powershell
git pull
cd ui; npm ci; npm run build; cd ..
cargo build --release
```

The executable is `target\release\scriibe.exe`. Build `ui\dist` **before** `cargo build`: otherwise the interface is replaced by an “Interface absente” message. Close the running version before rebuilding. `C:\scriibe` keeps the `scriibe.exe` installed by the in-window update.

## For the maintainer: publishing a release

Set the number in `Cargo.toml`, then `tools/publier_macos.sh x.y.z` (on the Mac) publishes the Release; the `release-windows.yml` workflow then adds `scriibe-windows-x64.zip`. Wait for it to finish before asking a PC to update.
