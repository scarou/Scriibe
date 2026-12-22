# Adding a language to Scriibe

🇫🇷 [Version française](LANGUES.md)

A Scriibe language is a **folder of files** (a “pack”). The shipped languages (French, English, Spanish) are built in; you can add others **without compiling**, by dropping a folder into Scriibe's data folder. Detailed format: `docs/I18N.md` (French). In the app's Help: Appearance → “Add a language”.

## 1. Where to put the folder

In the `langues` subfolder of the data folder:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/Scriibe/langues/` |
| Windows | `%APPDATA%\Scriibe\langues\` |
| Linux | `~/.local/share/scriibe/langues/` (or `$XDG_DATA_HOME/scriibe/langues/`) |

Easiest: Settings → Appearance → “Languages” card → **Open the languages folder** (it is created if missing). `SCRIIBE_DATA` moves the whole data folder.

**The folder name is the language code**: 2 or 3 lowercase letters (`it`, `pt`, `de`…). Example: `…/Scriibe/langues/it/`.

## 2. The files

| File | Required? | Role |
|---|---|---|
| `langue.json` | **yes** | `code` (same as the folder name), `nom` (in the language itself), `nomFr` (in French), `dictee` settings (`multi`, `signesCommuns`, `listesDictees`, `aLaLigneSeul`, `motAMot`, `amorcesPartout`; missing key = false) and `typographie` (`espaceInsecableAvant`, `guillemets`, `signesOuvrants`). Copy one from a close language (`langues/es/langue.json`). |
| `interface.json` | **yes** | “French text” → translation, for the interface (`langues/en/interface.json` is the model; every `{value}` must stay identical). **`{}` is enough**: everything then shows in English. |
| `dictee.json` | no | What can be dictated: `signes` (spoken signs such as “comma”, “question mark”, with `dit`, a `motif` regex, `ecrit`, `nature`), `commandes` (the 13 voice commands → phrases), `sites` (search URLs, `{q}`), `amorcesRecherche`, `amorcesApplications` (opening words such as “open”, “launch” for the spoken app phrases, optional), `objetsCourriel`, `pivots`, `guillemets`, `mots`, and, for the Dictionary page's warning (optional), `motsLusEnContexte` (words a rule only reads in context) and `exemplesLusEnContexte` (an example sentence per word). |
| `consignes.json` | no | The clean-up instruction sent to the model, in your language (model: `langues/es/consignes.json`, 29 keys + `styles` + `exemples`; the `infinitif` key is French-only and optional). |
| `aide.md` | no | The Help in your language (format in `docs/I18N.md`). |

Other files in the folder are ignored (and reported). No symbolic link is followed; each file must be UTF-8 and at most 8 MB.

## 3. What happens when an optional file is missing

- **No `interface.json`**: the pack is refused (it is what makes it a language). A “dictation only” language is a pack whose `interface.json` is `{}`.
- **Untranslated interface text**: shown in English. The “Languages” card shows the percentage translated.
- **No `dictee.json`, or missing `commandes`**: no spoken signs, **no voice command** in that language (there is no default phrase). Each command without a phrase is reported.
- **No `consignes.json`**: the clean-up receives the **French instruction**, so the model writes in French for a dictation in your language. Write this file as soon as you can.
- **No `aide.md`**: the English Help is shown.
- `listesParDefaut` does not exist for an added pack (ignored): the default pack stays French.

## 4. Check before installing

```bash
scriibe langue verifier path/to/it
```

This is the **same check as at launch** (`scriibe_core::packs::check_folder`). The report has three parts:

- **Ce qui va** (✓): what was read and accepted;
- **Ce qui manque** (–): not blocking (translations, Help, commands, instruction);
- **Ce qui bloque** (✗): the pack would be **discarded entirely**; the exit code is then non-zero.

Blocking: a folder name that is not a code; `langue.json` missing, unreadable, of another code, without `nom` or `nomFr`; `interface.json` missing or unreadable; invalid `dictee.json` or `consignes.json` (pattern, nature…); a phrase given to two commands; a sign written two ways; and, for a `multi` pack, a sign or phrase that collides with French, English or Spanish.

(The report is in French, like the log.) `scriibe langue liste` shows what the launch would see in your data folder (shipped, added, accepted or discarded).

## 5. Install, restart, choose

1. Copy the folder into `langues/` (§ 1).
2. **Restart Scriibe**: packs are read **once, at launch**. A folder added or changed while Scriibe is running is not seen until the restart.
3. The language appears in “Interface language” (Appearance) and “Dictation language” (Dictate). The “Languages” card says whether the pack was accepted or discarded, with the reasons; so does the log (“langues: …” lines).

## 6. Pitfalls

- **A restart is needed** (see § 5).
- **`interface.json` is required**, even empty.
- **No `dictee.json`/`commandes` = no voice command**; **no `consignes.json` = French instruction**.
- **A folder named after a shipped language** (`fr`, `en`, `es`) replaces nothing: only `interface.json` fills in missing keys; the rest is ignored.
- **Custom phrases lost**: your own command phrases are stored in the settings per language code. If the pack disappears or becomes invalid, the language does not exist at launch: its phrases are lost the next time the settings are written, and the dictation language falls back to French.
- The check's reasons are written in French (like the log).
- `fixtures/packs_ajoutes/it` is a **starting model**, not an Italian translation to use.

## 7. Example: the repository's “it” pack

`fixtures/packs_ajoutes/it/` holds `langue.json`, `interface.json` (six texts), `dictee.json` (three signs, the 13 commands, search, mail subject). Check:

```bash
scriibe langue verifier fixtures/packs_ajoutes/it
```

Result: accepted, interface 0 %, remarks about the interface, the Help and the instruction. To improve it: translate `interface.json` (keys of `langues/en/interface.json`), add `consignes.json`, then `aide.md`.
