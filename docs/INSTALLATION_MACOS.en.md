# Installing Scriibe on a Mac — step by step, for beginners

🇫🇷 [Version française](INSTALLATION_MACOS.md)

Other systems: [Windows](INSTALLATION_WINDOWS.en.md) · [Linux](INSTALLATION_LINUX.en.md)

**Comfortable with the Terminal, or want Homebrew, installing by hand, online engines, compiling or updating by hand?** See the [guide for experienced users](INSTALLATION_MACOS_EXPERT.en.md). This guide does not need any of that: **no command to type, no Terminal**.

This guide is written for someone who has never installed this kind of program. No computer knowledge is needed. Do the steps **in order**, one at a time. Each step ends with a sentence “**It worked when…**”: if that is not the case, do not go on to the next one, go to the “If it does not work” section at the end.

**What you need**: a Mac with an Apple chip (M1 or later), macOS 14 or later, an Internet connection, a microphone (the Mac’s is enough). **Time**: about 15 minutes, much of it waiting for downloads.

> **State of this guide**: written from the path designed for the first launch. It has **not yet been followed to the letter by a beginner on a new Mac**. If a step does not go as written, note which one and the message shown, and report it on [Scriibe’s GitHub page](https://github.com/scarou/Scriibe/issues) (free account required, the issue is public).

## Step 0 — Check your Mac

1. Click the apple  at the top left of the screen, then **About This Mac**.
2. Look at the **Chip** line: it must start with **Apple M** (for example “Apple M1”). Also look at the **macOS** version: 14 or later.

**It worked when** the chip is an “Apple M…” and macOS is version 14 or later. If the chip is “Intel”, Scriibe does not yet work on this Mac: stop here.

## Step 1 — Download the installer

Scriibe is downloaded **from a single address, its author’s**: `https://github.com/scarou/Scriibe`. Do not get it anywhere else.

1. Open your browser (Safari, for example) and go to `https://github.com/scarou/Scriibe`. It is a public page: you need no account.
2. Click **Download for Mac**. The file **`Scriibe-macos.dmg`** arrives in the **Downloads** folder. (Direct link: `https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-macos.dmg`.)

**It worked when** the file `Scriibe-macos.dmg` is in your **Downloads** folder. A “.dmg” file is a disk image: a kind of virtual USB stick that holds the application.

## Step 2 — Install Scriibe

1. Open the **Finder** (the blue and white face icon, in the Dock at the bottom of the screen), then click **Downloads** in the left column.
2. Double-click **`Scriibe-macos.dmg`**: a window opens, with **Scriibe** and the **Applications** folder, and an arrow between them.
3. Drag **Scriibe** onto **Applications** (hold the click, move, release).

**It worked when** you see **Scriibe** when you open the **Applications** folder.

## Step 3 — Open Scriibe for the first time

macOS shows a warning at the first launch, because Scriibe is not signed by a paid Apple account. This is normal, it happens only once, and **only if the file really came from the address in step 1**.

1. In **Applications**, double-click **Scriibe**. macOS shows a message saying it cannot verify the developer. Click **Done**. Scriibe does not open: this is expected.
2. Click the apple , then **System Settings**. In the left column, click **Privacy & Security**.
3. Scroll down to the **Security** section. A line says “Scriibe” was blocked. Click **Open Anyway**.
4. If the Mac asks for your password (your session’s), type it. Confirm by clicking **Open**.

**It worked when** the Scriibe window opens **and** a small icon appears at the top right of the screen, near the clock (this is the “menu bar”). There is no Scriibe icon in the Dock: this is intended.

## Step 4 — Install everything

The first time, Scriibe opens on **Home**. The programs that do the work and the “models” (the big files that learned to hear and to write) are not there yet: Scriibe puts them in place for you, **after your agreement**.

1. Read the list: for each item, its name, its size and its source. Check the interface language and the dictation language.
2. Click **Install everything** (the total size is in the button, once the list is shown; it depends on the chain chosen for your Mac: about 3.8 GB here, against 150 MB on a PC without a graphics card): this is your agreement for the whole list. Scriibe chooses what suits your Mac (smaller models with 8 GB of memory; bigger ones from 16 GB). Each file is checked on arrival.
3. The bars move, one per item. **You can go on to step 5 in the meantime.** If an item fails, the line says why: click **Try again**.

**It worked when** every bar is full and every line shows **✔ installed**.

## Step 5 — Give the three permissions, then try

Under the bars, the **Permissions** block lists the three permissions Scriibe needs. For **each** one:

1. Click **Open the setting**: System Settings opens on the right panel.
2. **Turn Scriibe’s switch on** in the list. If macOS shows a request itself, click **Allow**.
3. Come back to Scriibe: the **✔** next to the line lights up by itself (Scriibe re-reads the state every 2 seconds).

| Permission | What it is for |
|---|---|
| **Microphone** | Hearing your voice. |
| **Input monitoring** | Knowing when you hold the dictation key (the **right Option** key). |
| **Accessibility** | Pasting the text where you write. |

If the **Relaunch Scriibe** button appears, click it: macOS takes some permissions into account only at startup. Scriibe reopens by itself; if the installation was not finished, click **Install everything** again: what is already received is kept.

When everything is installed and allowed, click **Go to the test**:

1. Click in the window’s **text area**.
2. **Hold the right Option key** (bottom right of the keyboard, to the right of the space bar). A small pill appears: wait until it shows “Listening…”.
3. Say “Hello, I am testing Scriibe.”, then **release**. After a second or two, the text appears in the area.
4. Click **Finish**.

**It worked when** the three ✔ are lit and the window shows “It worked!”. You can now dictate wherever you like: Notes, Mail, Word…

## If it does not work

| What you see | What to do |
|---|---|
| macOS says Scriibe “is damaged” or does not offer “Open Anyway” | Check that the file comes from `https://github.com/scarou/Scriibe`, then redo step 3: the option appears in **Privacy & Security** only after you have tried to open Scriibe once. |
| A download fails | Click **Try again**: a passing failure of GitHub or Hugging Face happens, and what is already received is kept. |
| A permission line has no ✔ although the switch is on | Click **Relaunch Scriibe** if it is offered; otherwise quit Scriibe (menu bar icon → **Quit Scriibe**) and reopen it. |
| Nothing happens when you hold the key | Check the **Input monitoring** permission, then relaunch Scriibe. |
| The pill shows, but the text does not appear | Check the **Accessibility** permission. Meanwhile, the text is ready to paste: press **⌘V**. |
| The pill stays stuck waiting although you released the key | Press the key again, then release it: the pill unlocks. |
| The text is empty or wrong | Check the **Microphone** permission and that the installation is finished (step 4). |
| Something else | In Scriibe: **Measurements and trials**, **Report to paste to me** card, **Copy the report** button (page shown with “Show everything (advanced view)” in the menu). Paste it into an issue on [Scriibe’s GitHub page](https://github.com/scarou/Scriibe/issues) (free account required, the issue is public): the report does not contain the text of your dictations. |

## Later: installing an update

In Scriibe: **Data and system → Scriibe version** → **Check for a new version** → **Install and restart**, then confirm. Scriibe reopens by itself. Settings, history and dictionary are kept. If it fails, see the [guide for experienced users](INSTALLATION_MACOS_EXPERT.en.md) (updating by hand).
