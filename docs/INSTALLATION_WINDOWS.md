# Installer Scriibe sur Windows — pas à pas, pour débutants

🇬🇧 [English version](INSTALLATION_WINDOWS.en.md)

Autres systèmes : [macOS](INSTALLATION_MACOS.md) · [Linux](INSTALLATION_LINUX.md)

**Vous êtes à l'aise avec les lignes de commande, ou vous voulez l'installation à la main, les moteurs en ligne, la compilation ou la mise à jour à la main ?** Voir le [guide pour connaisseurs](INSTALLATION_WINDOWS_EXPERT.md). Ce guide-ci n'en a pas besoin.

Ce guide est écrit pour une personne qui n'a jamais installé ce genre de programme. Aucune connaissance en informatique n'est nécessaire. Faites les étapes **dans l'ordre**, une à la fois. Chaque étape se termine par une phrase « **C'est réussi quand…** » : si ce n'est pas le cas, ne passez pas à la suivante, allez à la rubrique « Si ça ne marche pas » à la fin.

**Ce qu'il faut** : un PC sous Windows 10 ou 11 (64 bits), une connexion Internet, un micro. **Durée** : environ 10 minutes, dont une grande partie d'attente pendant les téléchargements. Aucun compte ni droit d'administrateur n'est nécessaire.

> **État de ce guide** : écrit d'après le parcours conçu pour le premier lancement. Il n'a **pas encore été suivi à la lettre par une personne débutante sur un PC neuf**. Si une étape ne se passe pas comme écrit, notez laquelle et le message affiché, et signalez-le sur la [page GitHub de Scriibe](https://github.com/scarou/Scriibe/issues) (compte gratuit nécessaire, signalement public).

## Étape 0 — Vérifier votre PC

1. Appuyez sur la touche **Windows** du clavier, tapez **À propos de votre PC**, puis cliquez sur le résultat.
2. Regardez la ligne **Type du système** : elle doit dire **système d'exploitation 64 bits**. Regardez aussi la ligne **Édition** : Windows 10 ou Windows 11.

**C'est réussi quand** le système est en 64 bits et que c'est Windows 10 ou 11. Sinon, Scriibe ne fonctionne pas sur ce PC : arrêtez-vous là.

## Étape 1 — Télécharger l'installateur

Scriibe se télécharge **depuis une seule adresse, celle de son auteur** : `https://github.com/scarou/Scriibe`. Ne le prenez nulle part ailleurs.

1. Ouvrez votre navigateur (Edge, Chrome…) et allez à l'adresse `https://github.com/scarou/Scriibe`. C'est une page publique : vous n'avez besoin d'aucun compte.
2. Cliquez sur **Télécharger pour Windows**. Le fichier **`Scriibe-windows-setup.exe`** est téléchargé. (Lien direct : `https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-windows-setup.exe`.)
3. Si le navigateur demande de confirmer le téléchargement (**Conserver**, parfois derrière les trois points **…**), acceptez.

**C'est réussi quand** le fichier `Scriibe-windows-setup` est dans votre dossier **Téléchargements**. Windows cache souvent la fin des noms : le fichier peut s'appeler seulement « Scriibe-windows-setup » (type « Application »).

## Étape 2 — Installer Scriibe

1. Ouvrez l'**Explorateur de fichiers** (l'icône de dossier jaune dans la barre des tâches), cliquez sur **Téléchargements** dans la colonne de gauche, puis double-cliquez sur **Scriibe-windows-setup**.
2. Windows affiche un avertissement, parce que Scriibe n'a pas de signature payante (cela coûte cher). C'est normal, et cela n'arrive qu'une seule fois. Si une fenêtre bleue **« Windows a protégé votre ordinateur »** apparaît : cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**.
3. Cliquez sur **Suivant** quand l'installateur le propose (il n'y a pas de bouton « Installer »). L'installation se fait **pour votre compte seulement** : aucun mot de passe ni droit d'administrateur n'est demandé.
4. Laissez cochée la case **Lancer Scriibe**, puis cliquez sur **Terminer**.

**C'est réussi quand** la dernière fenêtre de l'installateur se ferme et que Scriibe s'ouvre.

## Étape 3 — Ouvrir Scriibe pour la première fois

L'installateur a ouvert Scriibe. **Aucune fenêtre noire** n'apparaît. Plus tard, pour l'ouvrir : touche **Windows**, tapez **Scriibe**, Entrée.

Fermer la fenêtre de Scriibe ne quitte pas le programme : pour le quitter vraiment, faites un clic droit sur son icône près de l'horloge, puis **Quitter**. Pour la rouvrir : clic droit sur l'icône, puis **Ouvrir Scriibe**.

**C'est réussi quand** la fenêtre de Scriibe s'ouvre **et** qu'une petite icône ronde grise apparaît près de l'horloge, en bas à droite de l'écran. Si l'icône est cachée, cliquez sur la petite flèche **^** à gauche de l'horloge.

## Étape 4 — Tout installer

La première fois, Scriibe s'ouvre sur l'**Accueil**. Les programmes qui font le travail (l'un transcrit votre voix, l'autre met le texte au propre) et les « modèles » (les gros fichiers qui ont appris à entendre et à écrire) ne sont pas encore là : Scriibe les pose pour vous, **après votre accord**.

1. Lisez la liste : pour chaque élément, son nom, sa taille et sa source. Vérifiez la langue de l'interface et la langue dictée. Sans carte graphique, la liste dit que la mise au propre n'est pas installée (la transcription seule fonctionne) ; le lien **Choisir autrement** permet de prendre un petit modèle de mise au propre.
2. Cliquez sur **Tout installer** (la taille totale est dans le bouton, une fois la liste affichée ; elle dépend de la chaîne que Scriibe choisit pour votre ordinateur : environ 270 Mo ici sans carte graphique, 3,8 Go sur un Mac) : c'est votre accord pour toute la liste. Chaque fichier est vérifié à la réception.
3. Les barres avancent, une par élément. **Vous pouvez passer à l'étape 5 pendant ce temps.** Si un élément échoue, la ligne dit pourquoi : cliquez sur **Réessayer**.

**C'est réussi quand** chaque barre est pleine et que chaque ligne affiche **✔ installé**.

## Étape 5 — Autoriser le micro, puis essayer

1. Si Windows demande l'accès au micro, cliquez sur **Oui**.
2. Sinon, rien à faire : si le micro est bloqué, une ligne **Autorisations** apparaît sous les barres avec un bouton **Ouvrir Confidentialité → Microphone**. Cliquez dessus, puis activez **Accès au microphone** et **Laisser les applications de bureau accéder à votre microphone**. La ligne disparaît toute seule.
3. Si votre antivirus demande l'accord pour le micro, autorisez Scriibe.
3. Quand tout est installé, cliquez sur **Passer à l'essai**. Cliquez dans la **zone de texte** de la fenêtre.
4. **Maintenez la touche Ctrl de droite** (en bas à droite du clavier, à droite de la barre d'espace). Une petite pastille apparaît : attendez qu'elle affiche « J'écoute… ».
5. Dites « Bonjour, je teste Scriibe. », puis **relâchez**. Au bout de quelques secondes, le texte apparaît dans la zone (sur un ordinateur sans carte graphique, environ 9 secondes pour une dictée de 10 à 25 secondes, mesuré : une phrase courte est plus rapide).
6. Cliquez sur **Terminer**.

**C'est réussi quand** la fenêtre affiche « C'est réussi ! ». Windows ne demande aucune autre autorisation. Vous pouvez maintenant dicter où vous voulez : Bloc-notes, Word…

## Si ça ne marche pas

| Ce que vous voyez | Ce qu'il faut faire |
|---|---|
| La fenêtre de Scriibe ne s'ouvre pas | Clic droit sur l'icône près de l'horloge (cliquez sur la flèche **^** si elle est cachée), puis **Ouvrir Scriibe**. |
| Windows bloque l'installateur sans proposer « Exécuter quand même » | Clic droit sur `Scriibe-windows-setup` → **Propriétés** → cochez **Débloquer** en bas → **OK**, puis relancez. |
| L'installateur dit que Scriibe est déjà installé dans `C:\scriibe` | Vous l'aviez installé à la main : mettez-le à jour depuis Scriibe (**Données et système → Version de Scriibe**) plutôt que de le réinstaller. |
| Un téléchargement échoue | Cliquez sur **Réessayer** : un échec passager de GitHub ou d'Hugging Face arrive, et ce qui est déjà reçu est conservé. |
| Rien ne se passe quand vous maintenez la touche | Dictez dans une autre fenêtre que celle de Scriibe (le Bloc-notes). Vérifiez que Scriibe tourne (icône près de l'horloge) et que le micro est autorisé (étape 5). |
| Un message parle de **Visual C++** | Il manque à Windows un composant gratuit de Microsoft, ou il est trop ancien. Téléchargez-le chez Microsoft (`https://aka.ms/vc14/vc_redist.x64.exe`, 19 Mo), ouvrez-le (les droits d'administrateur sont demandés, pour cette étape seulement), redémarrez le PC, puis relancez Scriibe. |
| « Le micro ne s'est pas ouvert à temps » | Votre antivirus attend peut-être votre accord : cherchez sa fenêtre, autorisez Scriibe, puis réessayez. |
| La pastille s'affiche, mais le texte n'apparaît pas | Cliquez dans la page où écrire avant de maintenir la touche. |
| La pastille reste bloquée en attente alors que vous avez relâché la touche | Appuyez de nouveau sur la touche, puis relâchez-la : la pastille se débloque. |
| Le texte est vide ou faux | Vérifiez le micro (étape 5) et que l'installation est terminée (étape 4). |
| Autre chose | Dans Scriibe : **Mesures et essais**, carte **Rapport à me coller**, bouton **Copier le rapport** (page visible avec « Afficher tout (affichage avancé) » dans le menu). Collez-le dans un signalement sur la [page GitHub de Scriibe](https://github.com/scarou/Scriibe/issues) (compte gratuit nécessaire, signalement public) : le rapport ne contient pas le texte de vos dictées. |

## Désinstaller

Paramètres Windows → **Applications** → **Applications installées** → Scriibe → **Désinstaller**. Le désinstalleur demande s'il doit supprimer aussi vos réglages, votre historique, vos modèles et vos moteurs : la réponse par défaut est **Non**.

## Plus tard : installer une mise à jour

Dans Scriibe : **Données et système → Version de Scriibe** → **Chercher une nouvelle version** → **Installer et redémarrer**, puis confirmez. Scriibe se rouvre tout seul. Réglages, historique et dictionnaire sont conservés. Si cela échoue, voir le [guide pour connaisseurs](INSTALLATION_WINDOWS_EXPERT.md) (mise à jour à la main).
