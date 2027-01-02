# Installer Scriibe sur Linux — pas à pas, pour débutants

🇬🇧 [English version](INSTALLATION_LINUX.en.md)

Autres systèmes : [Windows](INSTALLATION_WINDOWS.md) · [macOS](INSTALLATION_MACOS.md)

**Vous êtes à l'aise avec le terminal, ou vous voulez Xfce/X11, l'installation à la main, les moteurs en ligne, la compilation ou la mise à jour à la main ?** Voir le [guide pour connaisseurs](INSTALLATION_LINUX_EXPERT.md). Ce guide-ci n'en a pas besoin.

Ce guide est écrit pour une personne qui n'a jamais installé ce genre de programme. Aucune connaissance en informatique n'est nécessaire, mais il faut **copier une commande dans un terminal** : c'est expliqué. Faites les étapes **dans l'ordre**, une à la fois. Chaque étape se termine par une phrase « **C'est réussi quand…** » : si ce n'est pas le cas, ne passez pas à la suivante, allez à la rubrique « Si ça ne marche pas » à la fin.

**Ce qu'il faut** : un PC 64 bits (x86-64) sous **Ubuntu 25.04 ou plus récent avec le bureau GNOME** (c'est le cas d'Ubuntu 26.04), une connexion Internet, un micro. **Durée** : environ 15 minutes, dont une grande partie d'attente pendant les téléchargements. Aucun compte n'est nécessaire.

> **État de ce guide** : écrit d'après le parcours conçu pour le premier lancement (Ubuntu 26.04). Le programme Linux reste **expérimental**, et ce guide n'a **pas encore été suivi à la lettre par une personne débutante sur un PC neuf**. Si une étape ne se passe pas comme écrit, notez laquelle et le message affiché, et signalez-le sur la [page GitHub de Scriibe](https://github.com/scarou/Scriibe/issues) (compte gratuit nécessaire, signalement public).

**Comment copier une commande dans le terminal** : sélectionnez la commande dans ce guide, copiez-la (Ctrl+C), cliquez dans le terminal, collez-la avec **Ctrl+Maj+V** (et non Ctrl+V), puis appuyez sur **Entrée**.

## Étape 0 — Vérifier votre PC

1. Ouvrez un **terminal** : appuyez sur **Ctrl+Alt+T**.
2. Copiez-y cette commande, puis Entrée :

```bash
echo $XDG_SESSION_TYPE; uname -m
```

**C'est réussi quand** la réponse est **`wayland`** ou **`x11`**, puis **`x86_64`** (sur deux lignes). Si la seconde ligne est autre chose (par exemple `aarch64`), Scriibe ne fonctionne pas sur ce PC : arrêtez-vous là. Si vous utilisez un autre bureau que GNOME en Wayland (KDE, par exemple), voir le [guide pour connaisseurs](INSTALLATION_LINUX_EXPERT.md) (session X11).

## Étape 1 — Télécharger l'installateur

Scriibe se télécharge **depuis une seule adresse, celle de son auteur** : `https://github.com/scarou/Scriibe`. Ne le prenez nulle part ailleurs.

1. Ouvrez votre navigateur et allez à l'adresse `https://github.com/scarou/Scriibe`. C'est une page publique : vous n'avez besoin d'aucun compte.
2. Cliquez sur **Télécharger pour Linux**. Le fichier **`installer-scriibe-linux.sh`** arrive dans votre dossier **Téléchargements**. (Lien direct : `https://github.com/scarou/Scriibe/releases/latest/download/installer-scriibe-linux.sh`.)

**C'est réussi quand** le fichier `installer-scriibe-linux.sh` est dans votre dossier **Téléchargements**. C'est un petit script : une liste de commandes, que vous pouvez lire avant de la lancer.

## Étape 2 — Installer Scriibe

Le script ne demande **aucun droit d'administrateur** : il range Scriibe chez vous, dans `~/.local/opt/Scriibe/`.

1. **Conseillé** : faites un clic droit sur le fichier, **Ouvrir avec l'Éditeur de texte**, et lisez-le. Il fait moins de 150 lignes, commentées en français : ce qu'il télécharge, d'où, et la somme qu'il vérifie avant de décompresser.
2. Ouvrez un terminal (**Ctrl+Alt+T**) et copiez cette commande, puis Entrée :

```bash
bash ~/Téléchargements/installer-scriibe-linux.sh
```

   Si le terminal répond que le fichier n'existe pas, votre dossier s'appelle sans doute `Downloads` : remplacez `Téléchargements` par `Downloads`.
3. Le script annonce ce qu'il va faire. Répondez **`o`** (oui) quand il demande si vous voulez continuer.
4. S'il affiche une commande qui commence par `sudo apt install …`, c'est qu'il manque des programmes du système (des bibliothèques). Le script **s'arrête sans rien installer** : copiez cette commande, lancez-la vous-même (le PC demande votre mot de passe ; il ne s'affiche pas quand vous le tapez, c'est normal), puis relancez l'étape 2.

**C'est réussi quand** le script dit que Scriibe est installé.

## Étape 3 — Ouvrir Scriibe pour la première fois

1. À la fin, le script lance Scriibe. Plus tard, pour l'ouvrir : bouton **Activités** en haut à gauche, tapez **Scriibe**, Entrée. Vous n'avez plus besoin du terminal.
2. Fermer la fenêtre de Scriibe ne quitte pas le programme : il continue d'écouter le raccourci. Pour le quitter vraiment : menu de l'icône dans la barre du haut → quitter.

**C'est réussi quand** la fenêtre de Scriibe s'ouvre **et** qu'une petite icône apparaît dans la barre du haut, près du son et de la batterie. Sans l'extension « AppIndicator » (cas de Fedora, par exemple), l'icône n'apparaît pas : la fenêtre suffit.

## Étape 4 — Tout installer

La première fois, Scriibe s'ouvre sur l'**Accueil**. Les programmes qui font le travail (l'un transcrit votre voix, l'autre met le texte au propre) et les « modèles » (les gros fichiers qui ont appris à entendre et à écrire) ne sont pas encore là : Scriibe les pose pour vous, **après votre accord**.

1. Lisez la liste : pour chaque élément, son nom, sa taille et sa source. Vérifiez la langue de l'interface et la langue dictée. Sans carte graphique, la liste dit que la mise au propre n'est pas installée (la transcription seule fonctionne) ; le lien **Choisir autrement** permet de prendre un petit modèle de mise au propre.
2. Cliquez sur **Tout installer** (la taille totale est dans le bouton, une fois la liste affichée ; elle dépend de la chaîne que Scriibe choisit pour votre ordinateur : environ 270 Mo ici sans carte graphique, 3,8 Go sur un Mac) : c'est votre accord pour toute la liste. Chaque fichier est vérifié à la réception.
3. Les barres avancent, une par élément. **Vous pouvez passer à l'étape 5 pendant ce temps.** Si un élément échoue, la ligne dit pourquoi : cliquez sur **Réessayer**.

**C'est réussi quand** chaque barre est pleine et que chaque ligne affiche **✔ installé**.

## Étape 5 — Les fenêtres de GNOME, le micro, puis l'essai

**Sous GNOME en Wayland (le cas général d'Ubuntu récent)**, Scriibe vous explique à l'écran les fenêtres que GNOME va ouvrir, **une seule fois**, avant qu'elles s'ouvrent :

- des fenêtres pour choisir un **raccourci clavier** pour dicter, un second pour dicter et traduire, un troisième pour dicter une commande (la phrase dite devient une commande, jamais du texte collé ; proposé : **Ctrl + ↓**). GNOME n'accepte pas une touche seule comme Ctrl droit : choisissez une combinaison avec une touche ordinaire (par exemple **Ctrl + ←** pour dicter et **Ctrl + →** pour traduire), puis cliquez sur **Add** (Ajouter) ;
- une demande d'autorisation de **contrôler le clavier** : c'est ce qui permet à Scriibe de coller le texte. Acceptez.

Sous X11, il n'y a rien à autoriser.

**À la première dictée**, GNOME demande l'accès au **micro** (une fenêtre « Partager »). Scriibe attend votre réponse avant de transcrire : cliquez sur **Partager**. Tant que vous n'avez pas répondu, la dictée reste en attente (30 secondes environ à l'essai).

1. Vérifiez que votre micro est le bon : **Paramètres → Son → Entrée**, parlez, et la barre doit bouger.
2. Quand tout est installé, cliquez sur **Passer à l'essai**. Cliquez dans la **zone de texte** de la fenêtre.
3. **Maintenez le raccourci de dictée** choisi (sous X11, c'est **Ctrl droit** par défaut). Une petite pastille apparaît : attendez qu'elle affiche « J'écoute… ».
4. Dites « Bonjour, je teste Scriibe. », puis **relâchez**. Au bout de quelques secondes, le texte apparaît dans la zone (sur un ordinateur sans carte graphique, environ 9 secondes pour une dictée de 10 à 25 secondes, mesuré : une phrase courte est plus rapide).
5. Cliquez sur **Terminer**.

**C'est réussi quand** la fenêtre affiche « C'est réussi ! ». Vous pouvez maintenant dicter où vous voulez.

## Si ça ne marche pas

| Ce que vous voyez | Ce qu'il faut faire |
|---|---|
| Le script affiche une commande `sudo apt install …` et s'arrête | Copiez cette commande, lancez-la vous-même, puis relancez le script (étape 2). |
| La fenêtre ne s'ouvre pas | Menu de l'icône dans la barre du haut → ouvrir Scriibe, ou bouton **Activités** → **Scriibe**. |
| Rien ne se passe quand vous maintenez le raccourci | Vérifiez que Scriibe tourne et que le raccourci est bien celui choisi à l'étape 5. Pour le changer : **Paramètres → Applications → Scriibe → Raccourcis clavier**. |
| La pastille s'affiche, mais le texte n'apparaît pas | Cliquez dans la page où écrire avant de maintenir le raccourci, et vérifiez que vous avez accepté l'autorisation de contrôler le clavier (étape 5). |
| Dans un **terminal**, le texte n'apparaît pas | C'est normal : un terminal colle avec **Ctrl+Maj+V**. Le texte dicté reste dans le presse-papiers. |
| La pastille reste bloquée en attente alors que vous avez relâché la touche | Appuyez de nouveau sur le raccourci, puis relâchez-le : la pastille se débloque. |
| Le texte est vide ou faux | Vérifiez le micro (étape 5) et que l'installation est terminée (étape 4). |
| Un téléchargement échoue | Cliquez sur **Réessayer** : un échec passager de GitHub ou d'Hugging Face arrive, et ce qui est déjà reçu est conservé. |
| Le script dit que Scriibe est déjà installé dans `~/scriibe` | Vous l'aviez installé à la main : mettez-le à jour depuis Scriibe (**Données et système → Version de Scriibe**) plutôt que de le réinstaller. |
| Autre chose | Dans Scriibe : **Mesures et essais**, carte **Rapport à me coller**, bouton **Copier le rapport** (page visible avec « Afficher tout (affichage avancé) » dans le menu). Collez-le dans un signalement sur la [page GitHub de Scriibe](https://github.com/scarou/Scriibe/issues) (compte gratuit nécessaire, signalement public) : le rapport ne contient pas le texte de vos dictées. |

## Désinstaller

Dans un terminal : `bash ~/Téléchargements/installer-scriibe-linux.sh --desinstaller`. Le script demande s'il doit supprimer aussi vos réglages, votre historique, vos modèles et vos moteurs : la réponse par défaut est **Non**.

## Plus tard : installer une mise à jour

Dans Scriibe : **Données et système → Version de Scriibe** → **Chercher une nouvelle version** → **Installer et redémarrer**, puis confirmez. Scriibe se relance tout seul. Réglages, historique et dictionnaire sont conservés. Si cela échoue, voir le [guide pour connaisseurs](INSTALLATION_LINUX_EXPERT.md) (mise à jour à la main).
