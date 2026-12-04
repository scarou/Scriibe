# Lecture de la sélection sous Linux — sonde de la tâche 0 (04/12/2026)

Question (ROADMAP n°3, « reste Linux » ; carnet Scriibe · Linux, lignes du 06/11 et du 16/11) : sous GNOME Wayland, Scriibe peut-il lire le texte sélectionné dans une autre appli, alors que cette appli a le focus ? Réponse : **oui, par Ctrl+C d'essai puis lecture du presse-papiers par `arboard`**, comme sous Windows. L'hypothèse du découpage est vérifiée.

## Machine et méthode

- PC Linux : HP ProBook 450 G6, Ubuntu 26.04.1, GNOME Shell 50.1, session Wayland (`wayland-0`, XWayland `:0`). Absents : `wl-clipboard`, `xdotool`, `xclip`. Présents : `libatspi`, `libXtst`, Rust, gcc.
- Sondes jetables : `essais/selection-linux/` (hors workspace, son propre `Cargo.lock`), branche `essai-selection-linux` envoyée par `git bundle` (bundle complet : le `main` du PC, à `2034c90a`, est en retard sur celui du Mac, donc un bundle « depuis `main` » est refusé). Construites dans un worktree du PC (`~/essai-selection`), `main` du PC intact.
  - `sonde-selection copie N` : sauve le presse-papiers (texte), y écrit une **sentinelle**, attend N s, envoie Ctrl+C (portail `RemoteDesktop` sous Wayland, XTest sous X11), relit par `arboard` à 150, 400 et 1000 ms, puis remet l'original et vérifie.
  - `sonde-selection primaire N` : lit la sélection primaire par `arboard` (rien n'est écrit).
  - `atspi.py N` : texte sélectionné dans la fenêtre active par AT-SPI (`python3-gi`, `Atspi`).
  - `sonde-selection proprio` : propriétaire des sélections PRIMARY et CLIPBOARD du serveur X11 courant.
  - `lance.sh`, `lance-x11.sh`, `lance-xw.sh` (sur le PC, hors dépôt) : lancent une sonde dans la session graphique depuis SSH.
- Jeu d'essai : « ORIGINE » copié d'abord (presse-papiers à retrouver), puis la ligne « Bonjour ceci est un test de sélection » (37 caractères) sélectionnée par Maj+Début, la personne ne touchant plus à rien.

## Résultats

Verdict : ✅ lu (les 37 caractères, texte exact) · ❌ rien · — non testé. « Remis » : « ORIGINE » retrouvé à l'identique après chaque essai (7 essais sur 7).

| Route | Appli | Wayland (GNOME) | X11 (serveur Xephyr) |
|---|---|---|---|
| (a) Ctrl+C d'essai + presse-papiers (`arboard`) | Éditeur de texte | ✅ portail, remis | ✅ XTest, remis |
| | LibreOffice Writer | ✅ portail, remis | ✅ XTest, remis (moteur `gen`, voir pièges) |
| | Firefox (zone de texte) | ✅ portail, remis | — (refuse de s'ouvrir, voir pièges) |
| (b) Sélection primaire (`arboard`) | Éditeur de texte | ✅ | ✅ |
| | LibreOffice Writer | ✅ | ✅ (moteur `gen`) |
| | Firefox | ✅ | — |
| (c) AT-SPI (texte sélectionné) | Éditeur de texte | ✅ | ✅ |
| | LibreOffice Writer | ✅ (paragraphe, `focus=False`) | ❌ (le moteur `gen` n'expose pas l'accessibilité) |
| | Firefox | ❌ (Firefox absent de la liste des applis AT-SPI : accessibilité du bureau désactivée) | — |

Sans sélection (flèche → après la sélection, Éditeur sous Wayland) : les trois routes disent « rien » — (a) sentinelle **inchangée**, (b) « presse-papiers vide », (c) « aucune sélection ». Le texte déselectionné n'est donc pas relu comme une sélection.

## Route recommandée : (a) Ctrl+C d'essai, sentinelle, lecture, remise

Même principe que Windows (commit `7515317`) et macOS, donc **un seul comportement sur les trois systèmes** :

1. Sauver le texte du presse-papiers ; y écrire une sentinelle (marquée « ne pas garder » : `exclude_from_history`, que `paste.rs` utilise déjà pour les extraits).
2. Attendre Maj/Ctrl/Alt relâchés (le raccourci de dictée vient d'être lâché), envoyer Ctrl+C : portail `RemoteDesktop` sous Wayland (généraliser `send_ctrl_v` de `wayland.rs`, mêmes keysyms, `c` = `0x63`), XTest sous X11 (généraliser `send_ctrl_v` de `paste.rs`).
3. Relire par `arboard`. **Sentinelle inchangée = pas de sélection** ; sinon texte lu = sélection. La lecture à 150 ms suffit sur cet essai, prévoir une relance à 400 puis 1000 ms (une appli lente, un gros texte).
4. Remettre l'original (texte seulement, comme `paste.rs`), sauf si autre chose a été copié entre-temps.

Pourquoi pas les autres :

- **(b) Sélection primaire** : sans effet de bord (aucune touche, presse-papiers intact), et elle a marché partout où elle a été essayée. Mais elle dépend de l'appli (les terminaux et les applis Qt ne se comportent pas comme GTK) et garde parfois un texte resté en mémoire ; une seule appli (l'Éditeur) a été vérifiée pour ce cas. À réserver à un contrôle ou à un repli, pas à la décision « remplacer ou non ».
- **(c) AT-SPI** : propre, mais Firefox (et Chromium) ne s'exposent que si l'accessibilité du bureau est activée, un réglage système que Scriibe ne doit pas changer ; et toute appli sans accessibilité reste muette. Pas de pré-contrôle pour la sélection.

## Pièges

- **GNOME 50 / Ubuntu 26.04 : plus de session X11 GNOME.** GDM 50 n'affiche pas Xfce (X11) ; se reconnecter ramène à GNOME Wayland. `lightdm` est installé mais inactif (le changer demande l'admin : non fait). La série « X11 » a donc été jouée dans **Xephyr** (serveur X11 imbriqué, `DISPLAY=:2`) : XTest, presse-papiers et sélections y sont de l'X11 pur. Une vraie session Xorg n'a pas été essayée (c'est l'essai de la tâche 5 : Xephyr, `startx` depuis un terminal texte, ou `SCRIIBE_FORCE_X11` sous XWayland).
- **Applis snap (LibreOffice, Firefox)** : ignorent `GDK_BACKEND=x11` et passent par Wayland dès que le socket existe (premier essai « X11 » de Writer invalide : `xlsclients` ne le montrait pas sur `:2`). Writer n'est venu sur `:2` qu'avec `SAL_USE_VCLPLUGIN=gen` (moteur Xlib, pas gtk3, sans accessibilité). Firefox snap répond `cannot open display` sur `:2` et sur `:0`, même après `xhost +local:` : cause non trouvée, case laissée vide.
- **Ctrl+C dans un terminal** n'est pas Ctrl+Maj+C : à traiter comme le collage (limite connue de `paste.rs`), non essayé ici.
- **Portail `RemoteDesktop`** : exige un identifiant d'appli (`register_host_app`) et un fichier `.desktop`, et GNOME demande une fois l'autorisation (60 s) ; le jeton est gardé. Le portail marche pour un processus lancé depuis SSH, sans fenêtre.
- **Lecture du presse-papiers** : `arboard` sans `wayland-data-control` lit par XWayland le presse-papiers que détient une appli Wayland (GNOME ne propose pas `wlr-data-control`) : c'est ce qui a marché ici, sur 37 caractères, texte brut.
- **Sessions SSH** : `gnome-shell` n'a pas `WAYLAND_DISPLAY` dans son environnement ; prendre `systemctl --user show-environment`.
- **`pkill -f motif`** par SSH tue le shell qui porte le motif : utiliser `pgrep -x nom | xargs -r kill`.
- Non mesuré : texte long ou multiligne, mise en forme riche, Chromium, applis Qt, terminaux, latence avec un gros presse-papiers, présence d'un gestionnaire d'historique du presse-papiers.

## Réalisation (tâche 1, 04/12/2026)

- `crates/platform/src/selection_probe.rs` : la logique de la route (sentinelle, relances, remise), pure, testée sur tous les systèmes avec un faux presse-papiers (12 tests). `crates/platform/src/linux/paste.rs` : le monde réel (`arboard`, Ctrl+C par le portail ou XTest, `X11Foreground`) ; `wayland.rs` : `send_ctrl_c_blocking` (`CtrlKey`, même session et même autorisation que le collage).
- `selection()` : une lecture à 150 ms (appelée à chaque dictée). `selected_text()` : lectures à 150, 400 puis 1000 ms (commande vocale). `reads_selection()` : vrai.
- Remise : texte seulement ; presse-papiers d'origine vide ou non texte → vidé (jamais la sélection ni la sentinelle laissées dedans) ; rien n'est remis si autre chose a été copié depuis la lecture. Échec de la touche ou du presse-papiers : `Unreadable::Failed`.
- **Limite à connaître : terminaux.** Un Ctrl+C y interrompt le programme. Le refus ne joue que si la fenêtre active est vue (X11, processus de la liste `selection_probe.rs`). **Sous Wayland la fenêtre active est inconnue** : une dictée dans un terminal envoie un Ctrl+C d'essai (efface la ligne en cours, interrompt un programme en cours). Parade à décider (réglage, liste d'applis, AT-SPI) — non faite.
- Non détecté : un presse-papiers qui contient une image ou des fichiers (arboard sans `image-data` ne le distingue pas d'un presse-papiers vide) : il est vidé à la remise, comme le collage de Linux le remplace déjà.
- Non compilé ni essayé sur Linux à la fin de la tâche 1 (Mac sans cible Linux ; `maj` et `compiler` du PC demandent l'accord de l'auteur) : à compiler sur le PC avant de s'y fier.

## Restes sur le PC : nettoyés le 04/12 avec l'accord de l'auteur

Supprimés : worktree `~/essai-selection` et branche `essai-selection-linux` de `~/Scriibe`, fichier `.desktop` et jeton de la sonde, profil Firefox d'essai, journaux, bundle de `/tmp`, et l'autorisation « Sonde Scriibe (essai) » du magasin de permissions des portails (table `remote-desktop`, un seul jeton, celui de `fr.scriibe.Sonde` ; les deux de `fr.scriibe.Scriibe` sont intacts). `main` du PC (`2034c90a`, arbre propre) et le navigateur par défaut (Chrome) n'ont pas changé. La branche `essai-selection-linux` existe encore sur le Mac.

## Ajouts

Aucune nouvelle demande pendant la session.

## Raccourcis des commandes sur sélection (tâche 2, 04/12/2026)

- `press_shortcut` (gras, italique, souligné, « Mes commandes ») et `press_return` existent sous Linux : X11 par XTest, Wayland par le portail `RemoteDesktop` (même session et même autorisation que le collage). ⌘ se lit Ctrl, comme sous Windows ; Alt et Maj sont pris en charge.
- `crates/platform/src/chord.rs` (pur, testé partout) : suite d'appuis et de relâchements, modificateurs, symboles de la touche. `wayland.rs` : une seule commande `Chord` remplace l'envoi de Ctrl+V ; `linux/paste.rs` : `send_keys` sert collage, Ctrl+C d'essai, raccourcis et Entrée.
- Non compilé ni essayé sur Linux (voir plus haut). Le message d'échec (`SHORTCUT_NOT_SENT`) dit encore « macOS » : texte commun à Windows, à rendre général.
