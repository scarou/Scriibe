# Installing Scriibe on Windows — step by step, for beginners

🇫🇷 [Version française](INSTALLATION_WINDOWS.md)

Other systems: [macOS](INSTALLATION_MACOS.en.md) · [Linux](INSTALLATION_LINUX.en.md)

**Comfortable with the command line, or want installing by hand, online engines, compiling or updating by hand?** See the [guide for experienced users](INSTALLATION_WINDOWS_EXPERT.en.md). This guide does not need any of that.

This guide is written for someone who has never installed this kind of program. No computer knowledge is needed. Do the steps **in order**, one at a time. Each step ends with a sentence “**It worked when…**”: if that is not the case, do not go on to the next one, go to the “If it does not work” section at the end.

**What you need**: a PC with Windows 10 or 11 (64-bit), an Internet connection, a microphone. **Time**: about 10 minutes, much of it waiting for downloads. No account or administrator right is needed.

> **State of this guide**: written from the path designed for the first launch. It has **not yet been followed to the letter by a beginner on a new PC**. If a step does not go as written, note which one and the message shown, and report it on [Scriibe’s GitHub page](https://github.com/scarou/Scriibe/issues) (free account required, the issue is public).

## Step 0 — Check your PC

1. Press the **Windows** key, type **About your PC**, then click the result.
2. Look at the **System type** line: it must say **64-bit operating system**. Also look at the **Edition** line: Windows 10 or Windows 11.

**It worked when** the system is 64-bit and is Windows 10 or 11. Otherwise Scriibe does not work on this PC: stop here.

## Step 1 — Download the installer

Scriibe is downloaded **from a single address, its author’s**: `https://github.com/scarou/Scriibe`. Do not get it anywhere else.

1. Open your browser (Edge, Chrome…) and go to `https://github.com/scarou/Scriibe`. It is a public page: you need no account.
2. Click **Download for Windows**. The file **`Scriibe-windows-setup.exe`** is downloaded. (Direct link: `https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-windows-setup.exe`.)
3. If the browser asks you to confirm the download (**Keep**, sometimes behind the three dots **…**), accept.

**It worked when** the file `Scriibe-windows-setup` is in your **Downloads** folder. Windows often hides the end of file names: the file may show as just “Scriibe-windows-setup” (type “Application”).

## Step 2 — Install Scriibe

1. Open **File Explorer** (the yellow folder icon in the taskbar), click **Downloads** in the left column, then double-click **Scriibe-windows-setup**.
2. Windows shows a warning, because Scriibe has no paid signature (it is expensive). This is normal, and it happens only once. If a blue **“Windows protected your PC”** window appears: click **More info**, then **Run anyway**.
3. Click **Next** when the installer offers it (there is no “Install” button). The installation is **for your account only**: no password or administrator right is asked.
4. Leave the **Run Scriibe** box checked, then click **Finish**.

**It worked when** the installer’s last window closes and Scriibe opens.

## Step 3 — Open Scriibe for the first time

The installer opened Scriibe. **No black window** appears. Later, to open it: **Windows** key, type **Scriibe**, Enter.

Closing the Scriibe window does not quit the program: to really quit it, right-click its icon near the clock, then **Quit**. To reopen the window: right-click the icon, then **Open Scriibe**.

**It worked when** the Scriibe window opens **and** a small round grey icon appears near the clock, at the bottom right of the screen. If the icon is hidden, click the small arrow **^** to the left of the clock.

## Step 4 — Install everything

The first time, Scriibe opens on **Home**. The programs that do the work (one transcribes your voice, the other cleans up the text) and the “models” (the big files that learned to hear and to write) are not there yet: Scriibe puts them in place for you, **after your agreement**.

1. Read the list: for each item, its name, its size and its source. Check the interface language and the dictation language. Without a graphics card, the list says the clean-up is not installed (transcription alone works); the **Choose differently** link lets you take a small clean-up model.
2. Click **Install everything** (the total size is in the button, once the list is shown; it depends on the chain Scriibe chooses for your computer: about 270 MB here without a graphics card, 3.8 GB on a Mac): this is your agreement for the whole list. Each file is checked on arrival.
3. The bars move, one per item. **You can go on to step 5 in the meantime.** If an item fails, the line says why: click **Try again**.

**It worked when** every bar is full and every line shows **✔ installed**.

## Step 5 — Allow the microphone, then try

1. If Windows asks for access to the microphone, click **Yes**.
2. Otherwise, nothing to do: if the microphone is blocked, a **Permissions** line appears under the bars with an **Open Privacy → Microphone** button. Click it, then turn on **Microphone access** and **Let desktop apps access your microphone**. The line disappears by itself.
3. If your antivirus asks for approval for the microphone, allow Scriibe.
3. When everything is installed, click **Go to the test**. Click in the window’s **text area**.
4. **Hold the right Ctrl key** (bottom right of the keyboard, to the right of the space bar). A small pill appears: wait until it shows “Listening…”.
5. Say “Hello, I am testing Scriibe.”, then **release**. After a few seconds, the text appears in the area (on a computer without a graphics card, about 9 seconds for a 10 to 25 second dictation, measured: a short sentence is faster).
6. Click **Finish**.

**It worked when** the window shows “It worked!”. Windows asks for no other permission. You can now dictate wherever you like: Notepad, Word…

## If it does not work

| What you see | What to do |
|---|---|
| The Scriibe window does not open | Right-click the icon near the clock (click the arrow **^** if it is hidden), then **Open Scriibe**. |
| Windows blocks the installer without offering “Run anyway” | Right-click `Scriibe-windows-setup` → **Properties** → tick **Unblock** at the bottom → **OK**, then run it again. |
| The installer says Scriibe is already installed in `C:\scriibe` | You installed it by hand: update it from Scriibe (**Data and system → Scriibe version**) rather than reinstalling. |
| A download fails | Click **Try again**: a passing failure of GitHub or Hugging Face happens, and what is already received is kept. |
| Nothing happens when you hold the key | Dictate in a window other than Scriibe’s (Notepad). Check that Scriibe is running (icon near the clock) and that the microphone is allowed (step 5). |
| A message mentions **Visual C++** | Windows lacks a free Microsoft component, or has too old a version. Download it from Microsoft (`https://aka.ms/vc14/vc_redist.x64.exe`, 19 MB), open it (administrator rights are required, for this step only), restart the PC, then start Scriibe again. |
| “The microphone did not open in time” | Your antivirus may be waiting for your approval: look for its window, allow Scriibe, then try again. |
| The pill shows, but the text does not appear | Click in the page where you want to write before holding the key. |
| The pill stays stuck waiting although you released the key | Press the key again, then release it: the pill unlocks. |
| The text is empty or wrong | Check the microphone (step 5) and that the installation is finished (step 4). |
| Something else | In Scriibe: **Measurements and trials**, **Report to paste to me** card, **Copy the report** button (page shown with “Show everything (advanced view)” in the menu). Paste it into an issue on [Scriibe’s GitHub page](https://github.com/scarou/Scriibe/issues) (free account required, the issue is public): the report does not contain the text of your dictations. |

## Uninstalling

Windows Settings → **Apps** → **Installed apps** → Scriibe → **Uninstall**. The uninstaller asks whether to also delete your settings, history, models and engines: the default answer is **No**.

## Later: installing an update

In Scriibe: **Data and system → Scriibe version** → **Check for a new version** → **Install and restart**, then confirm. Scriibe reopens by itself. Settings, history and dictionary are kept. If it fails, see the [guide for experienced users](INSTALLATION_WINDOWS_EXPERT.en.md) (updating by hand).
