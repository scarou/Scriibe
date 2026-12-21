# Installer Scriibe sur un Mac — pas à pas, pour débutants

🇬🇧 [English version](INSTALLATION_MACOS.en.md)

Autres systèmes : [Windows](INSTALLATION_WINDOWS.md) · [Linux](INSTALLATION_LINUX.md)

**Vous êtes à l'aise avec le Terminal, ou vous voulez Homebrew, l'installation à la main, les moteurs en ligne, la compilation ou la mise à jour à la main ?** Voir le [guide pour connaisseurs](INSTALLATION_MACOS_EXPERT.md). Ce guide-ci n'en a pas besoin : **aucune commande à taper, pas de Terminal**.

Ce guide est écrit pour une personne qui n'a jamais installé ce genre de programme. Aucune connaissance en informatique n'est nécessaire. Faites les étapes **dans l'ordre**, une à la fois. Chaque étape se termine par une phrase « **C'est réussi quand…** » : si ce n'est pas le cas, ne passez pas à la suivante, allez à la rubrique « Si ça ne marche pas » à la fin.

**Ce qu'il faut** : un Mac à puce Apple (M1 ou plus récent), macOS 14 ou plus récent, une connexion Internet, un micro (celui du Mac suffit). **Durée** : environ 15 minutes, dont une grande partie d'attente pendant les téléchargements.

> **État de ce guide** : écrit d'après le parcours conçu pour le premier lancement. Il n'a **pas encore été suivi à la lettre par une personne débutante sur un Mac neuf**. Si une étape ne se passe pas comme écrit, notez laquelle et le message affiché, et signalez-le sur la [page GitHub de Scriibe](https://github.com/scarou/Scriibe/issues) (compte gratuit nécessaire, signalement public).

## Étape 0 — Vérifier votre Mac

1. Cliquez sur la pomme  en haut à gauche de l'écran, puis sur **À propos de ce Mac**.
2. Regardez la ligne **Puce** : elle doit commencer par **Apple M** (par exemple « Apple M1 »). Regardez aussi la version de **macOS** : 14 ou plus.

**C'est réussi quand** la puce est une « Apple M… » et que macOS est en version 14 ou plus. Si la puce est « Intel », Scriibe ne fonctionne pas encore sur ce Mac : arrêtez-vous là.

## Étape 1 — Télécharger l'installateur

Scriibe se télécharge **depuis une seule adresse, celle de son auteur** : `https://github.com/scarou/Scriibe`. Ne le prenez nulle part ailleurs.

1. Ouvrez votre navigateur (Safari, par exemple) et allez à l'adresse `https://github.com/scarou/Scriibe`. C'est une page publique : vous n'avez besoin d'aucun compte.
2. Cliquez sur **Télécharger pour Mac**. Le fichier **`Scriibe-macos.dmg`** arrive dans le dossier **Téléchargements**. (Lien direct : `https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-macos.dmg`.)

**C'est réussi quand** le fichier `Scriibe-macos.dmg` est dans votre dossier **Téléchargements**. Un fichier « .dmg » est une image de disque : une sorte de clé USB virtuelle qui contient l'application.

## Étape 2 — Installer Scriibe

1. Ouvrez le **Finder** (l'icône en forme de visage bleu et blanc, dans le Dock en bas de l'écran), puis cliquez sur **Téléchargements** dans la colonne de gauche.
2. Double-cliquez sur **`Scriibe-macos.dmg`** : une fenêtre s'ouvre, avec **Scriibe** et le dossier **Applications**, et une flèche entre les deux.
3. Faites glisser **Scriibe** sur **Applications** (maintenez le clic, déplacez, relâchez).

**C'est réussi quand** vous voyez **Scriibe** en ouvrant le dossier **Applications**.

## Étape 3 — Ouvrir Scriibe pour la première fois

macOS affiche un avertissement au premier lancement, parce que Scriibe n'est pas signé par un compte Apple payant. C'est normal, cela n'arrive qu'une seule fois, et **seulement si le fichier vient bien de l'adresse de l'étape 1**.

1. Dans **Applications**, double-cliquez sur **Scriibe**. macOS affiche un message qui dit qu'il ne peut pas vérifier le développeur. Cliquez sur **Terminé**. Scriibe ne s'ouvre pas : c'est attendu.
2. Cliquez sur la pomme , puis **Réglages Système**. Dans la colonne de gauche, cliquez sur **Confidentialité et sécurité**.
3. Faites défiler la page vers le bas jusqu'à la rubrique **Sécurité**. Une ligne dit que « Scriibe » a été bloqué. Cliquez sur **Ouvrir quand même**.
4. Si le Mac demande votre mot de passe (celui de votre session), saisissez-le. Confirmez en cliquant sur **Ouvrir**.

**C'est réussi quand** la fenêtre de Scriibe s'ouvre **et** qu'une petite icône apparaît en haut à droite de l'écran, près de l'horloge (c'est la « barre des menus »). Il n'y a pas d'icône de Scriibe dans le Dock : c'est voulu.

## Étape 4 — Tout installer

La première fois, Scriibe s'ouvre sur l'**Accueil**. Les programmes qui font le travail et les « modèles » (les gros fichiers qui ont appris à entendre et à écrire) ne sont pas encore là : Scriibe les pose pour vous, **après votre accord**.

1. Lisez la liste : pour chaque élément, son nom, sa taille et sa source. Vérifiez la langue de l'interface et la langue dictée.
2. Cliquez sur **Tout installer** (la taille totale est dans le bouton, une fois la liste affichée ; elle dépend de la chaîne choisie pour votre Mac : environ 3,8 Go ici, contre 150 Mo sur un PC sans carte graphique) : c'est votre accord pour toute la liste. Scriibe choisit ce qui convient à votre Mac (sur 8 Go de mémoire, des modèles plus petits ; à partir de 16 Go, de plus gros). Chaque fichier est vérifié à la réception.
3. Les barres avancent, une par élément. **Vous pouvez passer à l'étape 5 pendant ce temps.** Si un élément échoue, la ligne dit pourquoi : cliquez sur **Réessayer**.

**C'est réussi quand** chaque barre est pleine et que chaque ligne affiche **✔ installé**.

## Étape 5 — Donner les trois autorisations, puis essayer

Sous les barres, le bloc **Autorisations** liste les trois autorisations dont Scriibe a besoin. Pour **chacune** :

1. Cliquez sur **Ouvrir le réglage** : Réglages Système s'ouvre sur le bon panneau.
2. **Activez l'interrupteur de Scriibe** dans la liste. Si macOS affiche lui-même une demande, cliquez sur **Autoriser**.
3. Revenez à Scriibe : le **✔** à côté de la ligne s'allume tout seul (Scriibe relit l'état toutes les 2 secondes).

| Autorisation | À quoi ça sert |
|---|---|
| **Micro** | Entendre votre voix. |
| **Surveillance de l'entrée** | Savoir quand vous maintenez la touche de dictée (la touche **Option de droite**). |
| **Accessibilité** | Coller le texte là où vous écrivez. |

Si le bouton **Relancer Scriibe** apparaît, cliquez dessus : macOS ne prend en compte certaines autorisations qu'au démarrage. Scriibe se rouvre tout seul ; si l'installation n'était pas finie, cliquez de nouveau sur **Tout installer** : ce qui est déjà reçu est conservé.

Quand tout est installé et autorisé, cliquez sur **Passer à l'essai** :

1. Cliquez dans la **zone de texte** de la fenêtre.
2. **Maintenez la touche Option de droite** (en bas à droite du clavier, à droite de la barre d'espace). Une petite pastille apparaît : attendez qu'elle affiche « J'écoute… ».
3. Dites « Bonjour, je teste Scriibe. », puis **relâchez**. Au bout d'une ou deux secondes, le texte apparaît dans la zone.
4. Cliquez sur **Terminer**.

**C'est réussi quand** les trois ✔ sont allumés et que la fenêtre affiche « C'est réussi ! ». Vous pouvez maintenant dicter où vous voulez : Notes, Mail, Word…

## Si ça ne marche pas

| Ce que vous voyez | Ce qu'il faut faire |
|---|---|
| macOS dit que Scriibe « est endommagé » ou ne propose pas « Ouvrir quand même » | Vérifiez que le fichier vient de `https://github.com/scarou/Scriibe`, puis recommencez l'étape 3 : l'option n'apparaît dans **Confidentialité et sécurité** qu'après avoir essayé d'ouvrir Scriibe une fois. |
| Un téléchargement échoue | Cliquez sur **Réessayer** : un échec passager de GitHub ou d'Hugging Face arrive, et ce qui est déjà reçu est conservé. |
| Une ligne d'autorisation n'a pas de ✔ alors que l'interrupteur est activé | Cliquez sur **Relancer Scriibe** s'il est proposé ; sinon quittez Scriibe (icône de la barre des menus → **Quitter Scriibe**) et rouvrez-le. |
| Rien ne se passe quand vous maintenez la touche | Vérifiez l'autorisation **Surveillance de l'entrée**, puis relancez Scriibe. |
| La pastille s'affiche, mais le texte n'apparaît pas | Vérifiez l'autorisation **Accessibilité**. En attendant, le texte est prêt à coller : appuyez sur **⌘V**. |
| La pastille reste bloquée en attente alors que vous avez relâché la touche | Appuyez de nouveau sur la touche, puis relâchez-la : la pastille se débloque. |
| Le texte est vide ou faux | Vérifiez l'autorisation **Micro** et que l'installation est terminée (étape 4). |
| Autre chose | Dans Scriibe : **Mesures et essais**, carte **Rapport à me coller**, bouton **Copier le rapport** (page visible avec « Afficher tout (affichage avancé) » dans le menu). Collez-le dans un signalement sur la [page GitHub de Scriibe](https://github.com/scarou/Scriibe/issues) (compte gratuit nécessaire, signalement public) : le rapport ne contient pas le texte de vos dictées. |

## Plus tard : installer une mise à jour

Dans Scriibe : **Données et système → Version de Scriibe** → **Chercher une nouvelle version** → **Installer et redémarrer**, puis confirmez. Scriibe se rouvre tout seul. Réglages, historique et dictionnaire sont conservés. Si cela échoue, voir le [guide pour connaisseurs](INSTALLATION_MACOS_EXPERT.md) (mise à jour à la main).
