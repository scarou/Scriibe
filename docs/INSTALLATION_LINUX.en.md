# Installing Scriibe on Linux — step by step, for beginners

🇫🇷 [Version française](INSTALLATION_LINUX.md)

Other systems: [Windows](INSTALLATION_WINDOWS.en.md) · [macOS](INSTALLATION_MACOS.en.md)

**Comfortable with the terminal, or want Xfce/X11, installing by hand, online engines, compiling or updating by hand?** See the [guide for experienced users](INSTALLATION_LINUX_EXPERT.en.md). This guide does not need any of that.

This guide is written for someone who has never installed this kind of program. No computer knowledge is needed, but you must **copy one command into a terminal**: it is explained. Do the steps **in order**, one at a time. Each step ends with a sentence “**It worked when…**”: if that is not the case, do not go on to the next one, go to the “If it does not work” section at the end.

**What you need**: a 64-bit PC (x86-64) running **Ubuntu 25.04 or later with the GNOME desktop** (Ubuntu 26.04 is), an Internet connection, a microphone. **Time**: about 15 minutes, much of it waiting for downloads. No account is needed.

> **State of this guide**: written from the path designed for the first launch (Ubuntu 26.04). The Linux program remains **experimental**, and this guide has **not yet been followed to the letter by a beginner on a new PC**. If a step does not go as written, note which one and the message shown, and report it on [Scriibe’s GitHub page](https://github.com/scarou/Scriibe/issues) (free account required, the issue is public).

**How to copy a command into the terminal**: select the command in this guide, copy it (Ctrl+C), click in the terminal, paste it with **Ctrl+Shift+V** (not Ctrl+V), then press **Enter**.

## Step 0 — Check your PC

1. Open a **terminal**: press **Ctrl+Alt+T**.
2. Copy this command into it, then Enter:

```bash
echo $XDG_SESSION_TYPE; uname -m
```

**It worked when** the answer is **`wayland`** or **`x11`**, then **`x86_64`** (on two lines). If the second line is something else (for example `aarch64`), Scriibe does not work on this PC: stop here. If you use a desktop other than GNOME on Wayland (KDE, for example), see the [guide for experienced users](INSTALLATION_LINUX_EXPERT.en.md) (X11 session).

## Step 1 — Download the installer

Scriibe is downloaded **from a single address, its author’s**: `https://github.com/scarou/Scriibe`. Do not get it anywhere else.

1. Open your browser and go to `https://github.com/scarou/Scriibe`. It is a public page: you need no account.
2. Click **Download for Linux**. The file **`installer-scriibe-linux.sh`** arrives in your **Downloads** folder. (Direct link: `https://github.com/scarou/Scriibe/releases/latest/download/installer-scriibe-linux.sh`.)

**It worked when** the file `installer-scriibe-linux.sh` is in your **Downloads** folder. It is a small script: a list of commands, which you can read before running it.

## Step 2 — Install Scriibe

The script asks for **no administrator right**: it puts Scriibe in your home, in `~/.local/opt/Scriibe/`.

1. **Recommended**: right-click the file, **Open With Text Editor**, and read it. It is under 150 lines, commented in French: what it downloads, from where, and the checksum it verifies before unpacking.
2. Open a terminal (**Ctrl+Alt+T**) and copy this command, then Enter:

```bash
bash ~/Downloads/installer-scriibe-linux.sh
```

   If the terminal says the file does not exist, your folder is probably called `Téléchargements`: replace `Downloads` with `Téléchargements`.
3. The script announces what it is going to do. Answer **`o`** (yes, in French) when it asks whether you want to continue.
4. If it shows a command starting with `sudo apt install …`, some system programs (libraries) are missing. The script **stops without installing anything**: copy that command, run it yourself (the PC asks for your password; it does not show while you type it, this is normal), then redo step 2.

**It worked when** the script says Scriibe is installed.

## Step 3 — Open Scriibe for the first time

1. At the end, the script starts Scriibe. Later, to open it: **Activities** button at the top left, type **Scriibe**, Enter. You no longer need the terminal.
2. Closing the Scriibe window does not quit the program: it keeps listening for the shortcut. To really quit it: icon menu in the top bar → quit.

**It worked when** the Scriibe window opens **and** a small icon appears in the top bar, near the sound and the battery. Without the “AppIndicator” extension (Fedora, for example), the icon does not appear: the window is enough.

## Step 4 — Install everything

The first time, Scriibe opens on **Home**. The programs that do the work (one transcribes your voice, the other cleans up the text) and the “models” (the big files that learned to hear and to write) are not there yet: Scriibe puts them in place for you, **after your agreement**.

1. Read the list: for each item, its name, its size and its source. Check the interface language and the dictation language. Without a graphics card, the list says the clean-up is not installed (transcription alone works); the **Choose differently** link lets you take a small clean-up model.
2. Click **Install everything** (the total size is in the button, once the list is shown; it depends on the chain Scriibe chooses for your computer: about 270 MB here without a graphics card, 3.8 GB on a Mac): this is your agreement for the whole list. Each file is checked on arrival.
3. The bars move, one per item. **You can go on to step 5 in the meantime.** If an item fails, the line says why: click **Try again**.

**It worked when** every bar is full and every line shows **✔ installed**.

## Step 5 — The GNOME windows, the microphone, then the test

**On GNOME with Wayland (the general case of recent Ubuntu)**, Scriibe explains on screen the windows GNOME is about to open, **only once**, before they open:

- windows to choose a **keyboard shortcut** to dictate, a second to dictate and translate, a third to dictate a command (the spoken sentence becomes a command, never pasted text; suggested: **Ctrl + ↓**). GNOME does not accept a single key such as right Ctrl: choose a combination with an ordinary key (for example **Ctrl + ←** to dictate and **Ctrl + →** to translate), then click **Add**;
- a request to allow **keyboard control**: this is what lets Scriibe paste the text. Accept.

On X11, there is nothing to allow.

**At the first dictation**, GNOME asks for access to the **microphone** (a “Share” window). Scriibe waits for your answer before transcribing: click **Share**. Until you answer, the dictation stays on hold (about 30 seconds in testing).

1. Check that your microphone is the right one: **Settings → Sound → Input**, speak, and the bar should move.
2. When everything is installed, click **Go to the test**. Click in the window’s **text area**.
3. **Hold the dictation shortcut** you chose (on X11, it is **right Ctrl** by default). A small pill appears: wait until it shows “Listening…”.
4. Say “Hello, I am testing Scriibe.”, then **release**. After a few seconds, the text appears in the area (on a computer without a graphics card, about 9 seconds for a 10 to 25 second dictation, measured: a short sentence is faster).
5. Click **Finish**.

**It worked when** the window shows “It worked!”. You can now dictate wherever you like.

## If it does not work

| What you see | What to do |
|---|---|
| The script shows a `sudo apt install …` command and stops | Copy that command, run it yourself, then run the script again (step 2). |
| The window does not open | Icon menu in the top bar → open Scriibe, or the **Activities** button → **Scriibe**. |
| Nothing happens when you hold the shortcut | Check that Scriibe is running and that the shortcut is the one chosen in step 5. To change it: **Settings → Apps → Scriibe → Keyboard shortcuts**. |
| The pill shows, but the text does not appear | Click in the page where you want to write before holding the shortcut, and check that you accepted the keyboard control permission (step 5). |
| In a **terminal**, the text does not appear | This is normal: a terminal pastes with **Ctrl+Shift+V**. The dictated text stays in the clipboard. |
| The pill stays stuck waiting although you released the key | Press the shortcut again, then release it: the pill unlocks. |
| The text is empty or wrong | Check the microphone (step 5) and that the installation is finished (step 4). |
| A download fails | Click **Try again**: a passing failure of GitHub or Hugging Face happens, and what is already received is kept. |
| The script says Scriibe is already installed in `~/scriibe` | You installed it by hand: update it from Scriibe (**Data and system → Scriibe version**) rather than reinstalling. |
| Something else | In Scriibe: **Measurements and trials**, **Report to paste to me** card, **Copy the report** button (page shown with “Show everything (advanced view)” in the menu). Paste it into an issue on [Scriibe’s GitHub page](https://github.com/scarou/Scriibe/issues) (free account required, the issue is public): the report does not contain the text of your dictations. |

## Uninstalling

In a terminal: `bash ~/Downloads/installer-scriibe-linux.sh --desinstaller`. The script asks whether to also delete your settings, history, models and engines: the default answer is **No**.

## Later: installing an update

In Scriibe: **Data and system → Scriibe version** → **Check for a new version** → **Install and restart**, then confirm. Scriibe relaunches by itself. Settings, history and dictionary are kept. If it fails, see the [guide for experienced users](INSTALLATION_LINUX_EXPERT.en.md) (updating by hand).
