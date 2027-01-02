# Aide

Comment se servir de Scriibe, et à quoi sert chaque chose. Les boutons **→** ouvrent le bon réglage ; le **?** de chaque carte ouvre l’explication qui la concerne.

## Premiers pas {#start}

Scriibe écrit à ta place dans n’importe quelle appli : tu maintiens une touche, tu parles, tu relâches, et le texte, propre et ponctué, se colle là où est ton curseur.

**Première fois ?** Suis plutôt « Installer Scriibe pas à pas », plus bas : chaque mot y est expliqué.

1. **Installe Scriibe, puis laisse-le tout poser.** Au premier lancement, l’Accueil mesure ton ordinateur et propose ce qui lui convient : le programme de transcription, celui de la mise au propre et leurs modèles, avec pour chacun sa taille et sa source. Un seul bouton, « Tout installer », vaut accord pour toute la liste : rien ne se télécharge sans lui, et chaque fichier est vérifié à la réception.
2. **Autorise et essaie.** Pendant le téléchargement, l’Accueil guide les autorisations du système{{if mac}} (micro, surveillance de l’entrée, accessibilité){{/if}}{{if windows}} (le micro){{/if}}{{if linux}} (les fenêtres de GNOME){{/if}}, puis te fait dicter une première phrase dans sa propre fenêtre.
3. **Dicte.** Clique dans un document, maintiens **{{dictate}}**, dis une phrase, relâche : elle s’écrit.

[→ Accueil](tab:dashboard) [→ Moteurs et modèles](tab:engines) [→ La touche et le micro](tab:dictate#dictee)

La fenêtre a onze pages, rangées en quatre groupes dans le menu de gauche : **Utiliser** (Accueil, Historique), **Ma dictée** (Dicter, Style d’écriture, Dictionnaire, Commandes vocales), **Configurer** (Moteurs et modèles, Profil, Apparence, Données et système) et **Avancé** (Mesures et essais) ; l’**Aide** est en bas. Au début, le menu n’en montre qu’une partie (l’affichage « Essentiel ») : « Afficher tout (affichage avancé) », au-dessus de « Aide », montre le reste. Chaque carte se replie d’un clic sur son titre (le pli est retenu) et son bouton « ? » ouvre la section de l’Aide qui la concerne. Apparence : thème clair, sombre ou automatique (celui du système), langue de l’interface, et cases « Logo animé » et « Onde animée de l’Accueil » (carte « Animations » : le curseur du logo clignote lentement, l’onde de l’Accueil ondule ; décochées, ou si le système réduit les animations, ils restent fixes). L’Accueil te salue par ton prénom : par défaut celui du compte de l’ordinateur (sous Windows, le nom de connexion), modifiable dans Profil, carte « Prénom et genre » (laisse vide pour reprendre celui du compte).

> Pour vérifier le micro et voir ce que Whisper entend, lis une phrase du banc de dictée (Mesures et essais) : elle montre le niveau du micro avant d’aller dicter dans une vraie appli.

[→ Relancer l’assistant de premier lancement](action:assistant)

### Installer Scriibe pas à pas

Ce parcours est écrit pour quelqu’un qui n’a jamais installé ce genre de programme : aucune connaissance en informatique n’est nécessaire. Fais les étapes dans l’ordre, une à la fois. Chaque étape finit par « **C’est réussi quand…** » : si ce n’est pas le cas, ne passe pas à la suivante et regarde la rubrique « Problèmes fréquents ». **Si tu lis ceci dans Scriibe, les étapes 1 à 3 sont déjà faites** : commence à l’étape 4.

{{if windows}}**Ce qu’il faut** : un PC sous Windows 10 ou 11, une connexion Internet et un micro. Compte un quart d’heure, surtout de l’attente pendant les téléchargements. Aucun compte ni droit d’administrateur n’est nécessaire. Le même parcours, avec plus de détails, est dans le guide « Installer Scriibe sur Windows », à l’adresse https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_WINDOWS.md{{/if}}{{if mac}}**Ce qu’il faut** : un Mac à puce Apple (M1 ou plus récent, voir menu Pomme → « À propos de ce Mac ») avec macOS 14 ou plus récent, une connexion Internet et un micro (celui du Mac suffit). Compte un quart d’heure, surtout de l’attente pendant les téléchargements. Le même parcours, avec plus de détails, est dans le guide « Installer Scriibe sur un Mac », à l’adresse https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_MACOS.md{{/if}}{{if linux}}**Ce qu’il faut** : un PC sous Ubuntu 25.04 ou plus récent, avec son bureau d’origine (GNOME), une connexion Internet et un micro. Compte un quart d’heure, surtout de l’attente pendant les téléchargements. Le même parcours, avec plus de détails et les messages d’erreur connus, est dans le guide « Installer Scriibe sur Linux », à l’adresse https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_LINUX.md{{/if}}

**Étape 1 — Télécharger l’installateur.** Scriibe se télécharge depuis une seule adresse, celle de son auteur : https://github.com/scarou/Scriibe. Ne le prends nulle part ailleurs.

{{if windows}}1. Ouvre ton navigateur (Edge, Chrome…) et tape cette adresse : https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-windows-setup.exe
2. Si le navigateur demande de confirmer le téléchargement (« Conserver », parfois derrière les trois points « … »), accepte.

**C’est réussi quand** le fichier « Scriibe-windows-setup » est dans ton dossier Téléchargements. Windows cache souvent la fin des noms : le fichier peut s’appeler seulement « Scriibe-windows-setup » (type « Application »).{{/if}}{{if mac}}1. Ouvre ton navigateur (Safari, par exemple) et tape cette adresse : https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-macos.dmg (une page publique, sans compte).
2. Le fichier arrive dans ton dossier Téléchargements.

**C’est réussi quand** le fichier « Scriibe-macos.dmg » est dans ton dossier Téléchargements. Un fichier « .dmg » est une image de disque : une sorte de clé USB virtuelle qui contient l’application.{{/if}}{{if linux}}1. Ouvre ton navigateur et tape cette adresse : https://github.com/scarou/Scriibe/releases/latest/download/installer-scriibe-linux.sh
2. Si le navigateur demande quoi faire du fichier, choisis de l’enregistrer.

**C’est réussi quand** le fichier « installer-scriibe-linux.sh » est dans ton dossier Téléchargements. C’est un petit script : une liste de commandes que tu peux lire avant de la lancer.{{/if}}

**Étape 2 — Installer Scriibe.**

{{if windows}}1. Ouvre l’Explorateur de fichiers (l’icône de dossier jaune dans la barre des tâches), clique sur « Téléchargements » à gauche, puis double-clique sur « Scriibe-windows-setup ».
2. Si une fenêtre bleue « Windows a protégé… » apparaît, clique sur « Informations complémentaires », puis sur « Exécuter quand même ». Windows prévient parce que Scriibe n’a pas de signature payante ; cela n’arrive qu’une fois.
3. Clique sur « Suivant » (il n’y a pas de bouton « Installer ») : aucun mot de passe ni droit d’administrateur n’est demandé.
4. Laisse cochée la case « Lancer Scriibe », puis clique sur « Terminer ».

**C’est réussi quand** la dernière fenêtre de l’installateur se ferme et que Scriibe s’ouvre.{{/if}}{{if mac}}1. Ouvre le Finder (l’icône en forme de visage bleu et blanc, en bas de l’écran), puis clique sur « Téléchargements » à gauche.
2. Double-clique sur le fichier « Scriibe-macos.dmg » : une fenêtre s’ouvre, avec Scriibe et le dossier « Applications ».
3. Fais glisser Scriibe sur « Applications » (maintiens le clic, déplace, relâche).

**C’est réussi quand** tu vois « Scriibe » en ouvrant le dossier « Applications ».{{/if}}{{if linux}}Sous Linux, l’installation passe par le **terminal** : une fenêtre où l’on tape des commandes. Tu n’as rien à comprendre, seulement à copier la commande et à la coller. Le script ne demande aucun droit d’administrateur.

1. Conseillé : fais un clic droit sur le fichier, « Ouvrir avec l’Éditeur de texte », et lis-le. Il fait moins de 150 lignes, commentées en français.
2. Ouvre un terminal avec les touches Ctrl + Alt + T.
3. Copie cette commande, colle-la dans le terminal avec Ctrl + Maj + V (et non Ctrl + V), puis appuie sur Entrée : `bash ~/Téléchargements/installer-scriibe-linux.sh`. Si le terminal dit que le dossier n’existe pas, remplace « Téléchargements » par « Downloads ».
4. Réponds « o » quand le script te demande si tu veux continuer. S’il affiche une commande `sudo apt install …` (des programmes du système qui manquent), il s’arrête : copie-la, lance-la toi-même, puis recommence.

**C’est réussi quand** le script dit que Scriibe est installé.{{/if}}

**Étape 3 — Ouvrir Scriibe pour la première fois.**

{{if windows}}1. L’installateur a ouvert Scriibe. Plus tard : touche Windows, tape « Scriibe », Entrée.
2. Aucune fenêtre noire n’apparaît : c’est voulu.

**C’est réussi quand** la fenêtre de Scriibe s’ouvre et qu’une petite icône ronde apparaît près de l’horloge, en bas à droite (si elle est cachée, clique sur la petite flèche ^ à gauche de l’horloge). Fermer la fenêtre ne quitte pas Scriibe : pour la rouvrir, clic droit sur l’icône, puis « Ouvrir Scriibe ».{{/if}}{{if mac}}1. Dans « Applications », double-clique sur « Scriibe ». macOS dit qu’il ne peut pas vérifier le développeur : clique sur « Terminé ». Scriibe ne s’ouvre pas, c’est attendu : Scriibe n’est pas signé par un compte Apple payant, et macOS prévient pour tout programme dans ce cas. Si le fichier vient bien de l’adresse de l’étape 1, tu peux continuer.
2. Menu Pomme → « Réglages Système » → « Confidentialité et sécurité ». Descends jusqu’à la partie « Sécurité » : une ligne dit que Scriibe a été bloqué. Clique sur « Ouvrir quand même ».
3. Si le Mac demande ton mot de passe (celui de ta session), tape-le, puis confirme avec « Ouvrir ».

**C’est réussi quand** la fenêtre de Scriibe s’ouvre et qu’une petite icône apparaît en haut à droite de l’écran, près de l’horloge (c’est la barre des menus). Il n’y a pas d’icône dans le Dock : c’est voulu. Cet avertissement n’arrive qu’une fois.{{/if}}{{if linux}}1. À la fin, le script lance Scriibe. Plus tard : bouton « Activités » en haut à gauche, tape « Scriibe », Entrée.
2. Tu n’as plus besoin du terminal : Scriibe a son lanceur dans la liste des applications.

**C’est réussi quand** la fenêtre de Scriibe s’ouvre ; une petite icône apparaît aussi dans la barre du haut, sauf sur certains bureaux où la fenêtre suffit.{{/if}}

**Étape 4 — Tout installer.** La première fois, Scriibe s’ouvre sur l’Accueil. Les moteurs (les programmes qui font le travail) et les modèles (les gros fichiers qui ont appris à entendre et à écrire) ne sont pas encore là : Scriibe les pose pour toi, après ton accord.

1. Lis la liste : pour chaque élément, son nom, sa taille et sa source. Vérifie la langue de l’interface et la langue dictée.
2. Clique sur « Tout installer » (la taille totale est dans le bouton, une fois la liste affichée ; elle dépend de la chaîne choisie pour ton ordinateur : environ 270 Mo sans carte graphique, 3,8 Go sur un Mac) : c’est ton accord pour toute la liste. Pour une autre configuration, le lien « Choisir autrement » ouvre les chaînes de l’assistant.
3. Les barres avancent, une par élément. Tu peux continuer l’étape suivante pendant ce temps. Si un élément échoue, la ligne dit pourquoi : clique sur « Réessayer ».

**C’est réussi quand** chaque barre est pleine et que chaque ligne affiche « ✔ installé ».

**Étape 5 — Autoriser, puis essayer.**

{{if windows}}1. Si Windows demande l’accès au micro, clique sur « Oui ». Sinon, rien à faire : si le micro est bloqué, une ligne « Autorisations » apparaît sous les barres avec un bouton « Ouvrir Confidentialité → Microphone » : clique dessus et active l’accès au microphone, y compris pour les applications de bureau.
2. Quand tout est installé, clique sur « Passer à l’essai ». Clique dans la zone de texte, maintiens **{{dictate}}**, dis « Bonjour, je teste Scriibe. », relâche.
3. Quand le texte arrive dans la zone, clique sur « Terminer ».

**C’est réussi quand** « C’est réussi ! » s’affiche dans la fenêtre. Windows ne demande aucune autre autorisation.{{/if}}{{if mac}}1. Sous les barres, le bloc « Autorisations » liste trois choses : **Micro** (entendre ta voix), **Surveillance de l’entrée** (savoir quand tu maintiens la touche de dictée) et **Accessibilité** (coller le texte là où tu écris). Pour chacune, clique sur « Ouvrir le réglage », puis active l’interrupteur de Scriibe dans la liste : le ✔ s’allume tout seul à côté. Si macOS affiche lui-même une demande, clique sur « Autoriser ».
2. Si le bouton « Relancer Scriibe » apparaît, clique dessus : macOS ne prend en compte certaines autorisations qu’au démarrage.
3. Quand tout est installé, clique sur « Passer à l’essai ». Clique dans la zone de texte, maintiens **{{dictate}}**, dis « Bonjour, je teste Scriibe. », relâche. Quand le texte arrive, clique sur « Terminer ».

**C’est réussi quand** les trois ✔ sont allumés et que « C’est réussi ! » s’affiche dans la fenêtre.{{/if}}{{if linux}}1. L’Accueil t’explique les fenêtres que GNOME va ouvrir, une seule fois : l’une pour choisir les **raccourcis clavier** (un pour dicter, un pour dicter et traduire, un pour dicter une commande), l’autre pour autoriser le **contrôle du clavier**, qui permet à Scriibe d’écrire dans tes applis. GNOME refuse une touche seule : choisis une combinaison, par exemple Ctrl + ← pour dicter, Ctrl + → pour traduire, Ctrl + ↓ pour une commande, puis clique sur « Add » (Ajouter), et accepte le contrôle du clavier.
2. Vérifie le micro : Paramètres → Son → Entrée, la barre doit bouger quand tu parles. À la première dictée, GNOME demande l’accès au micro (fenêtre « Partager ») : clique sur « Partager » ; Scriibe attend ta réponse avant de transcrire.
3. Quand tout est installé, clique sur « Passer à l’essai ». Clique dans la zone de texte, maintiens le raccourci de dictée choisi, dis « Bonjour, je teste Scriibe. », relâche. Quand le texte arrive, clique sur « Terminer ».

**C’est réussi quand** « C’est réussi ! » s’affiche dans la fenêtre.{{/if}}

> Si une étape bloque : la rubrique « Problèmes fréquents » répond aux cas connus. Sinon, Mesures et essais → carte « Rapport à me coller » → « Copier le rapport », et colle-le dans un signalement sur la page GitHub de Scriibe (https://github.com/scarou/Scriibe/issues, compte gratuit nécessaire). Le signalement est public ; le rapport ne contient pas le texte de tes dictées.

[→ Relancer l’assistant de premier lancement](action:assistant) [→ État de l’installation](tab:engines#install-etat-de-linstallation)

### Pour les connaisseurs

À l’aise avec les commandes ? Tu peux installer les moteurs toi-même{{if mac}} (Homebrew : « brew install whisper-cpp » puis « brew install llama.cpp », dans le Terminal){{/if}}{{if linux}} (gestionnaire de paquets ou compilation de whisper.cpp et llama.cpp){{/if}}{{if windows}} (whisper.cpp et llama.cpp compilés ou téléchargés à la main){{/if}}, puis cocher « Utiliser d’abord les moteurs du système » dans la carte « Les programmes » (pris en compte au prochain lancement). Les moteurs en ligne (Deepgram, OpenRouter) demandent une clé, enregistrée dans Profil. L’installation à la main (archive zip), la compilation de Scriibe, la mise à jour à la main et les cas particuliers{{if linux}} (bureau KDE, session X11){{/if}} sont dans le guide pour connaisseurs : https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_{{if windows}}WINDOWS{{/if}}{{if mac}}MACOS{{/if}}{{if linux}}LINUX{{/if}}_EXPERT.md

## Dicter {#dictate}

Maintiens **{{dictate}}** tout le temps où tu parles ; au relâchement, Scriibe transcrit, met au propre et colle. Parle naturellement : les « euh », les reprises et les répétitions sont retirés pour toi (sauf en mode Littéral, ou si le moteur de mise au propre est « Aucune »).

::: example
Tu dis :: *« euh, le rendez-vous est à dix heures, non pardon, à onze heures »*
Scriibe colle :: **Le rendez-vous est à 11 h.**
Une reprise (« non pardon », « enfin ») ne garde que la version corrigée.
:::

::: example
Tu dis :: *« est-ce que tu peux m’envoyer le devis avant vendredi midi »*
Scriibe colle :: **Est-ce que tu peux m’envoyer le devis avant vendredi midi ?**
Une question ou une demande reste une question : Scriibe l’écrit, il n’y répond pas (voir « Problèmes fréquents » si cela arrive).
:::

### Traduire en dictant

{{if translate}}Ajoute **{{translate}}** pendant la dictée{{/if}}{{if !translate}}Sur ce système, aucune touche de traduction n’est réglée d’office : choisis-la dans Dicter (« Touche tenue en plus pour traduire »), puis maintiens-la pendant la dictée{{/if}} : tu parles en français, le texte est collé en **{{language}}**. La langue se choisit dans Dicter (« Traduire vers »), la touche aussi (« Touche tenue en plus pour traduire »).

::: example
Tu dis :: *« tu peux me rappeler demain matin »*
Scriibe colle :: **Can you call me back tomorrow morning?**
Ici en anglais.
:::

La traduction passe toujours par le moteur de mise au propre, même en Littéral : avec OpenRouter, le texte part alors en ligne. Sans moteur (« Aucune »), {{if translate}}{{translate}} ne traduit pas{{/if}}{{if !translate}}la traduction ne marche pas{{/if}} : le texte reste en français. *Pourquoi :* c’est le modèle qui traduit, en un seul appel avec la mise au propre ; sans modèle, rien ne peut le faire.

> Langue de l’interface et langue dictée sont deux réglages différents. La première change les textes de Scriibe ; la seconde (Dicter → « Langue dictée ») dit en quelle langue tu parles : c’est celle que Whisper écoute, et celle des phrases du Banc d’essai et de l’essai d’un mode. Si tu dictes en français avec une interface en anglais, laisse « Français » ; pour essayer le banc en anglais, choisis « Anglais », puis remets « Français » ensuite, sinon Whisper transcrira ta voix en anglais. Si tu dictes en espagnol, choisis « Espagnol » : Whisper écoute l’espagnol et la mise au propre suit une consigne en espagnol (« ¿ » et « ¡ » compris) ; « Plusieurs langues » garde la consigne en français. Les phrases du banc restent en français.

### Mains libres

{{if gnome}}Sous GNOME (Wayland), le mode mains libres n’existe pas : la dictée suit le raccourci réglé dans GNOME.{{/if}}{{if !gnome}}Pour dicter sans tenir la touche : Dicter → « Mains libres » (coché, c’est coupé au départ). Un **appui court** sur **{{dictate}}** (moins de 0,4 s) lance l’écoute et tu peux relâcher ; un **second appui** l’arrête, et Scriibe transcrit, met au propre et colle comme d’habitude. **Échap** annule l’écoute en cours : rien n’est transcrit ni collé. L’appui maintenu marche comme avant, que le mode soit coché ou non.

Pendant l’écoute mains libres, tu peux taper ou changer de fenêtre : la dictée est collée là où tu es au second appui. Pour traduire, tiens la touche de traduction pendant le premier appui (court). Le mode ne s’applique pas à une combinaison de touches de modification seules (Maj gauche, Ctrl + Alt…), qui attend déjà un instant avant d’écouter pour ne pas gêner les raccourcis. *Pourquoi 0,4 s :* un appui maintenu de moins de 0,3 s est déjà ignoré comme un effleurement, donc un appui court ne coûte aucune dictée tenue.

> Une dictée mains libres n’a pas de fin toute seule : pense au second appui (ou à Échap) avant de t’éloigner du micro.{{/if}}

### Choisir ses touches

{{if gnome}}Sous GNOME (Wayland), les touches sont des **raccourcis réglés dans GNOME**, pas des touches tenues : **{{dictate}}** pour dicter{{if translate}}, **{{translate}}** pour dicter et traduire{{/if}}{{if command}}, **{{command}}** pour dicter une commande{{/if}}. Pour les changer : Paramètres de GNOME → Applications → Scriibe → Raccourcis clavier, puis relance Scriibe. GNOME refuse une touche seule : il faut une combinaison avec une touche ordinaire (une lettre, une flèche, Espace).{{/if}}{{if !gnome}}Par défaut : **{{if mac}}Option droite{{/if}}{{if linux,windows}}Ctrl droit{{/if}}** pour dicter, **{{if mac}}⌘{{/if}}{{if linux,windows}}Maj{{/if}}** en plus pour traduire. Pour changer : Dicter → « Changer… », puis **appuie directement** sur la touche ou la combinaison voulue (par exemple {{if mac}}Option gauche + F9{{/if}}{{if linux,windows}}Ctrl gauche + F9, ou la touche Windows{{/if}}) et relâche tout : Scriibe la retient, et « Tester ma touche » vérifie qu’elle est bien reconnue.

- {{if mac}}Possibles : Option, Commande (⌘), Fn, Ctrl, Maj, les touches de fonction (F1 à F20), Début, Fin, Page préc. et Page suiv. Pas possibles : les lettres, les chiffres, Espace, Entrée et les flèches. Sur la plupart des Mac, F1 à F12 demandent Fn en plus, sauf si les « touches de fonction standard » sont activées.{{/if}}{{if linux,windows}}Possibles : Ctrl, Alt gauche, Maj, la touche Windows, les touches de fonction, « < > » (à gauche de W), Pause, Inser… Pas possibles : les lettres, les chiffres, Espace et Entrée. Les flèches (sous Windows seulement : ailleurs elles défont la sélection visée par la commande) et AltGr (il sert à taper « @ » ou « € » sur un clavier AZERTY) sont possibles pour traduire et commander, pas pour lancer la dictée : on ne tape rien pendant une dictée. La touche de commande peut aussi être une combinaison de trois touches au plus (par exemple Ctrl droit + AltGr : la touche de dictée est déjà tenue, cela revient à AltGr).{{/if}}
- {{if keys}}**La liste complète sur cet ordinateur :** {{keys}}. Dans « Changer… », une touche absente de cette liste est refusée ; une touche déjà prise (la dictée, la traduction) l’est aussi, avec le motif.{{/if}}
- {{if mac}}**Des touches de modification seules** : Ctrl et Maj demandent de les tenir une fraction de seconde (0,3 s) avant que l’écoute commence ; Option, ⌘ et Fn écoutent tout de suite. *Pourquoi :* les raccourcis clavier (⌘C, Maj+lettre) appuient aussi sur Ctrl et Maj, et ne doivent pas ouvrir le micro.{{/if}}{{if linux,windows}}**Des touches de modification seules** (Maj gauche, Windows, Ctrl + Alt…) : il faut les tenir une fraction de seconde (0,3 s) avant que l’écoute commence. *Pourquoi :* les raccourcis clavier (Ctrl+C, Maj+lettre, Windows+E) les appuient aussi, et ne doivent pas ouvrir le micro.{{/if}}
- {{if linux,windows}}**Alt gauche et Windows** ouvriraient d’ordinaire le menu de l’appli ou le menu Démarrer au relâchement, et le collage perdrait le focus : Scriibe glisse une touche sans effet pendant l’appui pour l’éviter.{{/if}}
- Une touche ordinaire de la combinaison (F9, « < > ») n’écrit rien dans l’appli pendant la dictée.
- {{if mac}}**La touche Fn** est proposée sur Mac, mais n’a pas encore été essayée comme touche de dictée : si « Changer… » ne reçoit rien en l’appuyant, choisis une autre touche.{{/if}}{{if linux,windows}}**La touche Fn** n’est pas vue par {{if linux}}Linux{{/if}}{{if windows}}Windows{{/if}} sur la plupart des portables : le clavier la gère lui-même. Si « Changer… » ne reçoit rien en l’appuyant, c’est le cas ; choisis une autre touche.{{/if}}{{/if}}

### Bon à savoir

- Une **autre touche** pendant l’appui (par exemple {{dictate}} + une lettre) annule la dictée : c’est un raccourci, pas une dictée. *Pourquoi :* {{if mac}}⌘C{{/if}}{{if linux,windows}}Ctrl+C{{/if}} ne doit pas ouvrir le micro pour rien.
- Une dictée de **trois mots ou moins** est collée sans passer par le modèle, en mode Simple (hors traduction) : c’est plus rapide, mais un « euh » y reste.
- Ce que tu avais copié **revient dans le presse-papiers** après le collage (réglable). *Pourquoi :* Scriibe passe par le presse-papiers pour coller, et ne doit pas te le prendre. Seul le texte est remis : une image ou des fichiers copiés avant la dictée sont perdus.
- **« Mettre en pause la musique ou la vidéo »** (Dicter, coupé au départ) : une vidéo ou une musique qui joue s’arrête quand tu maintiens la touche et reprend quand tu relâches. Scriibe regarde quelles applis sortent du son. Un lecteur qui a sa fenêtre (VLC, Spotify…) reçoit la commande Lecture/Pause directement ; les navigateurs la reçoivent par la touche Lecture/Pause du clavier. {{if mac}}**Avec Chrome**, Chrome garde le son « ouvert » une dizaine de secondes après la pause d’une vidéo : pour ne pas relancer une vidéo déjà arrêtée, Scriibe demande à Chrome si une page lit vraiment quelque chose, puis arrête et relance lui-même la vidéo par la page (la touche du clavier n’arrête pas toujours YouTube). Pour cela, une fois : dans Chrome, menu Présentation → Développeur → « Autoriser JavaScript provenant d’Apple Events », puis accepter la demande de macOS « Scriibe veut contrôler Google Chrome ». Sans cela, une vidéo mise en pause depuis moins de dix secondes peut repartir pendant la dictée. {{/if}}Si cette touche lance une autre appli que celle qui jouait, Scriibe l’annule. Pendant un appel (Teams, Meet, Zoom…), Scriibe ne touche à rien, et si tu lances autre chose pendant la dictée, il ne relance pas l’ancien média. *Pourquoi :* interrompre un appel ou relancer le mauvais lecteur serait pire que de laisser jouer.
- Le **menu de l’icône**, {{if mac}}dans la barre des menus{{/if}}{{if windows}}près de l’horloge{{/if}}{{if linux}}dans la barre du haut{{/if}}, ouvre la fenêtre, le dossier des données et le journal, ou quitte Scriibe.{{if linux}} Certains bureaux n’affichent pas l’icône : la fenêtre suffit, avec « Quitter Scriibe » dans la page.{{/if}}
- **Une sélection** est remplacée par la dictée : si un mot ou un groupe de mots est sélectionné quand tu relâches la touche, le texte dicté prend sa place **sans majuscule au début ni point, virgule ou point-virgule à la fin**, puisqu’il s’insère au milieu d’une phrase (le « ? », le « ! » et les points de suspension restent ; les noms de ton dictionnaire et les sigles gardent leur majuscule). *Pourquoi :* Whisper met une majuscule et un point à chaque dictée, ce qui ne va pas au milieu d’une phrase. {{if mac}}Scriibe envoie un ⌘C pour savoir si un texte est sélectionné et remet aussitôt ton presse-papiers.{{/if}}{{if linux,windows}}Scriibe envoie un Ctrl+C pour savoir si un texte est sélectionné et remet aussitôt ton presse-papiers.{{/if}}
- **Une question sans mot interrogatif** (« Tu viens demain ») ne se reconnaît qu’à l’intonation, que Whisper n’entend pas : il peut mettre un point au lieu du « ? », ou l’inverse. Dis « point d’interrogation » à la fin pour être sûr du « ? ».

[→ Dicter](tab:dictate#dictee)

## Style d’écriture {#modes}

Le mode décide de ce que devient ton texte. Tous gardent tes informations et tes questions, et ne doivent jamais répondre à ce que tu dictes (un garde-fou y veille) ; les modes qui reformulent changent le ton, et Courrier vouvoie le destinataire.

::: example
Tu dis :: *« bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison »*
Scriibe colle :: **J’ai regardé le devis que tu m’as envoyé et franchement ça me va, sauf le prix de la livraison.**
Simple : retire les « euh », ponctue, garde tes mots.
:::

::: example
Tu dis :: *« bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison »*
Scriibe colle :: **J’ai examiné le devis que tu m’as adressé et, franchement, cela me convient, à l’exception du coût de la livraison.**
Soutenu : reformule dans un français soigné.
:::

::: example
Tu dis :: *« est-ce que tu as pensé à réserver le restaurant pour l’anniversaire de maman »*
Scriibe colle :: **Tu as pensé à réserver le resto pour l’anniv de maman ?**
Un mode personnel « SMS », avec trois exemples.
:::

- **Littéral** : aucun modèle, seulement les signes dictés, le dictionnaire et la typographie.
- **Simple** (par défaut), **Soutenu**, et quatre modes professionnels : sophrologie, informatique et IA, courrier administratif, commercial.
- **Apaisé (CNV)** : pour les échanges tendus (WhatsApp, réseaux sociaux). Il réécrit en communication non violente : les faits sans jugement, ton ressenti et ton besoin à la première personne, puis une demande claire posée comme une question. Il réécrit librement : relis le texte avant d’envoyer, et vérifie qu’il n’invente rien que tu n’as pas dit.

### La fidélité à ta dictée

Après la réponse du modèle, un garde-fou vérifie qu’il est resté fidèle à tes mots ; sinon, ton texte brut est collé et le message « Reformulation écartée » s’affiche. Chaque mode a un cran de fidélité, et tu peux le choisir pour Simple (Style d’écriture) et pour tes modes personnels :

- **Littéral** : au moins 90 % de tes mots gardés. Seules la ponctuation et de petites corrections passent.
- **Léger** (Simple par défaut) : au moins 75 % de tes mots gardés sur une dictée de huit mots ou plus. Les mots de commande dictés (« parenthèse », « deux points », « retour à la ligne ») ne comptent pas.
- **Reformulé** : le texte doit rester proche de ta dictée, mais les mots peuvent changer (modes Soutenu et professionnels). Pour Simple, ce cran desserre seulement le contrôle : la consigne reste « garde tes mots ».
- **Libre** : la part de mots gardés n’est plus contrôlée (mode Apaisé). La longueur, la question qui reste une question, les signes dictés et l’absence de « Oui, » ou « Voici » en tête restent contrôlés.

Pour que les modes qui réécrivent accordent ce qui te concerne (« je me sens délaissé » ou « délaissée »), indique ton genre dans Dicter : « Masculin » ou « Féminin ». Par défaut (« Non précisé »), rien n’est demandé au modèle, qui devine. Simple et Littéral gardent tes mots et n’en tiennent pas compte.

### Créer ton mode

1. Style d’écriture → « Mes modes » : un nom, une consigne (« Écris comme un SMS court et amical »).
2. Choisis la fidélité à ta dictée : Littéral et Léger gardent tes mots avec la consigne en plus ; Reformulé et Libre réécrivent dans le style, comme les modes métiers.
3. Ajoute deux ou trois **exemples** : une dictée telle que tu la dirais, et le texte que tu attends. Ce sont eux qui donnent vraiment le style.
4. Choisis-le dans la liste, puis dicte un texte pour vérifier que les questions restent des questions et que les reprises sont corrigées.

> Avec un petit modèle sur un ordinateur ordinaire, une consigne seule change peu le texte : mesuré sur Mac, un mode « SMS » sans exemples écrivait comme Simple, et avec trois exemples il écrivait « resto » et « anniv ». Les exemples comptent plus que la consigne.

### Exporter un mode

Pour sauvegarder un mode personnel ou le donner à quelqu’un : Style d’écriture → « Mes modes » → « Exporter » sur la ligne du mode. Scriibe montre ce qui va partir (le mode, sa consigne, son cran de fidélité, ses exemples), te laisse retirer les exemples en décochant « Inclure les exemples », puis ouvre la boîte « Enregistrer sous » du système pour que tu choisisses le dossier et le nom. {{if linux}}Sous Linux, c’est la boîte du bureau. Si ton bureau n’en offre pas, le fichier est placé dans le dossier Documents (ou à défaut ton dossier personnel), son emplacement est affiché et un fichier qui existe déjà n’est jamais écrasé.{{/if}}

Le fichier a l’extension **.scriibe.json**. C’est du texte lisible, que tu peux ouvrir dans un éditeur. **Il n’est pas chiffré** et la consigne ou les exemples peuvent contenir du texte personnel (noms, adresses, phrases réellement dictées) : relis-le avant de l’envoyer. Il ne contient jamais tes clés d’accès, ton historique ni tes autres réglages. Le nom du fichier ne reprend que le nom du mode et le jour, sans l’heure.

### Importer un mode

Pour reprendre un mode exporté (le tien, ou celui de quelqu’un d’autre) : Style d’écriture → « Mes modes » → « Importer un mode… », puis choisis le fichier **.scriibe.json** dans la boîte qui s’ouvre. Sous Linux, où cette boîte n’existe pas encore, Scriibe te demande d’écrire le chemin du fichier.

Scriibe contrôle le fichier avant tout : taille (1 Mo au plus), format, version, nombre de modes (50 au plus), longueur des textes, cran de fidélité valide. Un fichier refusé est expliqué par un message clair et **ne change rien**. Sinon, un aperçu liste les modes du fichier, avec leur cran et leur nombre d’exemples ; tu peux en décocher. **Rien n’est modifié tant que tu n’as pas cliqué sur « Importer ».**

Un import **ajoute** : il n’écrase jamais un de tes modes sans que tu le demandes. Si un mode porte déjà le même nom, l’aperçu te laisse choisir, mode par mode : « l’ajouter sous le nom… » (par défaut, avec un numéro : « SMS 2 », puis « SMS 3 »…) ou « remplacer le mode existant » (la consigne, le cran et les exemples actuels sont alors remplacés ; le mode garde sa place, et reste choisi s’il l’était). Les modes importés n’en changent aucun autre réglage, et ne deviennent jamais le mode en cours tout seuls.

> La consigne d’un mode importé n’est qu’un texte donné au modèle : elle n’exécute rien. Mais si le fichier vient de quelqu’un d’autre, relis la consigne et les exemples avant de t’en servir.

### Choisir les modes du menu de l’icône

Dans Style d’écriture, chaque mode a une case « Afficher dans le menu de l’icône ». Au départ, tous sont cochés. Décoche un mode pour le retirer du menu de l’icône, y compris s’il est en cours : il reste alors le mode utilisé, sans coche dans le menu, jusqu’à ce que tu en choisisses un autre. Le mode n’est ni supprimé ni caché ailleurs : tu le retrouves dans cette page et tu peux le choisir ici. Au moins un mode reste toujours affiché (la dernière case ne se décoche pas). Ce choix est gardé quand tu quittes Scriibe.

### Dictées longues

Plus tu parles longtemps, plus l’attente après le relâchement s’allonge : la transcription, puis la mise au propre par le modèle. Sur un ordinateur sans carte graphique, avec un petit modèle, une dictée d’une demi-minute peut mettre plus de dix secondes à se mettre au propre.

Trois leviers. Le **mode Littéral** colle ce que Whisper a entendu, sans appeler le modèle (le dictionnaire, les signes dictés et la typographie s’appliquent quand même). Le réglage **« Sauter la mise au propre au-delà de »** (Style d’écriture, sous « Sauter la mise au propre quand Whisper rend déjà un texte propre ») fait la même chose, mais seulement pour les prises plus longues que 20, 30, 45 ou 60 secondes, et jamais pour une traduction ; « Jamais » est le choix de départ. Enfin les moteurs (Moteurs et modèles) : llama.cpp avec Vulkan accélère la mise au propre, whisper.cpp avec CUDA (bêta) la transcription, quand la carte graphique le permet.

> Quand une mise au propre dure 8 secondes ou plus, la pastille te le dit une fois par lancement et indique où régler.

[→ Les modes](tab:style#modes-groupe-0)

## Dictionnaire {#dictionary}

Le dictionnaire apprend à Scriibe tes mots à toi, et les signes se dictent à voix haute.

### Signes dictés

::: example
Tu dis :: *« le colis ouvrez la parenthèse le gros fermez la parenthèse est arrivé point à la ligne merci encore »*
Scriibe colle :: **Le colis (le gros) est arrivé.\nMerci encore.**
Les variantes sont reconnues : « ouvre » ou « ouvrez », « ferme » ou « fermez », « retour à la ligne », « nouveau paragraphe »…
:::

« À la ligne » dit seul coupe aussi la ligne (« merci beaucoup, à la ligne, cordialement »), à condition d’être isolé par de la ponctuation : au début de la dictée, ou entre virgules ou points, ce que Whisper écrit quand tu marques une pause. Dans une phrase, il reste du texte : « aller à la ligne 5 », « arrivé à la ligne d’arrivée ». Devant un début de liste (« ma liste à la ligne tiret du lait »), « à la ligne » compte aussi sans ponctuation. Ailleurs, « retour à la ligne » est plus sûr : il marche même sans pause. *Pourquoi :* « à la ligne » est aussi une expression ordinaire ; sans ces règles, Scriibe couperait tes phrases au mauvais endroit.

> Les signes dépendent de ce que Whisper entend. Un modèle plus petit ou un micro faible entend parfois « ouvrait » à la place de « ouvrez » : la conversion ne se déclenche alors pas. Dis les signes distinctement, ou ajoute une correction automatique pour la variante entendue.

::: example
Tu dis :: *« El precio abre paréntesis sin IVA cierra paréntesis es bajo punto y aparte gracias »*
Scriibe colle :: **El precio (sin IVA) es bajo.\nGracias**
En espagnol (langue dictée « Espagnol » ou « Plusieurs langues »), les signes se disent en espagnol : « abre » et « cierra » paréntesis, comillas, corchete, llave, interrogación, exclamación ; « punto y aparte », « punto y seguido », « punto y coma », « dos puntos », « puntos suspensivos » ; « nueva línea », « nuevo párrafo » ; « arroba », « punto com », « barra diagonal », « guion bajo ».
:::

Les signes espagnols ne marchent qu’en dictée « Espagnol » ou « Plusieurs langues » ; la liste est dans Dictionnaire, carte « Signes dictés ». « guion » en début de ligne met une puce ; entre deux mots, c’est un trait d’union (« franco guion alemán » → franco-alemán) ; « el guion de la película » reste du texte. *Pourquoi :* « punto », « coma » ou « barra » seuls ne sont jamais des signes, car Whisper met la ponctuation lui-même.

### Listes

::: example
Tu dis :: *« les courses retour à la ligne tiret du lait retour à la ligne tiret du pain »*
Scriibe colle :: **Les courses\n- du lait\n- du pain**
« tiret » ou « puce » en début de ligne donne un tiret. Pour une liste numérotée : « point 1 », « point 2 »… (en lettres, « point un, » avec une pause) ou « numéro suivant » pour passer au numéro d’après.
:::

Ces mots ne comptent qu’au début d’une ligne, c’est-à-dire au début de la dictée ou après un saut de ligne (« retour à la ligne », « point à la ligne », « nouveau paragraphe ») : « il a mis un tiret entre les deux mots » reste une phrase ordinaire. Mais une ligne qui commence par « Point 3 du contrat » devient « 3. du contrat » : c’est le prix de la dictée à la voix. « Tirer », « tirez », « tiré » ou « tirée », que Whisper entend parfois à la place de « tiret », comptent aussi, mais seulement après un saut de ligne. Pas en dictée anglaise ni après une traduction.

### Mes mots

Noms, marques, jargon (« Claude Code », le nom d’un client) : ajoutés ici, ils sont donnés comme **indices** à la transcription et au modèle, et donc mieux reconnus. Pour une écriture certaine, ajoute aussi une correction automatique : un indice aide, il ne garantit rien. Whisper recopie parfois la liste elle-même dans une prise courte ou faite de souffle : un texte fait **seulement** de mots de ta liste (au moins deux différents, dans n’importe quel ordre, séparés par des virgules) est pris pour cet écho et n’est pas collé ; un mot seul de ta liste est toujours gardé.

### Corrections automatiques

Un mot entendu est remplacé par celui que tu choisis : utile pour un mot toujours mal entendu (« cloud code » → « Claude Code »), ou pour un signe à toi (« trois points d’exclamation » → !!!). La correction s’applique toujours, à chaque dictée.

### Ajouter une liste d’un coup

Carte « Mots à écrire exactement » → « Ajouter une liste de noms ou de termes… » : colle ta liste, un nom ou un terme par ligne (ou séparés par des points-virgules ; sur une seule ligne, des virgules suffisent). Les puces et les numéros de tête sont retirés. Scriibe compte ce qui va être ajouté et **ignore** les doublons (ceux de ta liste et ceux qui sont déjà dans ton dictionnaire, majuscules et espaces ignorés), les entrées de plus de 100 signes et ce qui dépasserait 1 000 mots. Rien n’est ajouté avant que tu cliques sur « Ajouter la liste ». *Pourquoi :* les mots sont donnés au modèle de mise au propre à chaque dictée, une liste trop longue l’alourdirait.

### Corriger aussi le mot d’origine

Sélectionne un mot dans n’importe quelle appli et dis « ajouter au dictionnaire » : la carte « Corrections » s’ouvre avec ce mot dans « Entendu ». La case « Corriger aussi le mot dans le texte d’origine » (cochée au départ) remplace aussi le mot là où tu l’avais sélectionné, dès que tu valides « Écrit ». Scriibe revient à cette appli, relit la sélection et ne colle que si c’est **toujours le même texte** : si tu as cliqué ailleurs, tapé, changé de sélection ou fermé l’appli, rien n’est collé et la raison s’affiche (la pastille la dit aussi). Le remplacement est un collage : un seul {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} le défait. Le mot reste dans le dictionnaire dans tous les cas, et la demande expire au bout de 10 minutes.
### Exporter et importer le dictionnaire

Pour sauvegarder ton vocabulaire, le reprendre sur un autre ordinateur ou le donner à quelqu’un : page Dictionnaire → carte « Exporter et importer le dictionnaire » → « Exporter… ». Scriibe montre ce qui va partir (tes mots et tes corrections, que tu peux relire et décocher par catégorie), puis ouvre la boîte « Enregistrer sous » du système. {{if linux}}Sous Linux, c’est la boîte du bureau. Si ton bureau n’en offre pas, le fichier est placé dans le dossier Documents (ou à défaut ton dossier personnel), sans jamais écraser un fichier qui existe déjà.{{/if}} Le fichier **.scriibe.json** n’est pas chiffré : relis-le avant de le partager.

Pour reprendre un fichier : « Importer… », puis choisis-le dans la boîte qui s’ouvre (sous Linux, écris son chemin). Scriibe refuse ce qui n’est pas un dictionnaire Scriibe ou qui est trop gros, puis montre un aperçu : ce qui est nouveau (coché), ce qui est déjà dans ton dictionnaire, et les corrections dont le « entendu » existe déjà avec un autre « écrit ». **Un import ajoute et ne remplace jamais** : tes mots et tes corrections en place restent tels quels, et rien n’est modifié avant que tu cliques sur « Importer ». Relis les corrections d’un fichier venu de quelqu’un d’autre : une correction remplace un mot par un autre dans toutes tes dictées.

### Corriger ou nettoyer le dictionnaire

Chaque mot et chaque correction se modifie sur place (clique dans la ligne, change le texte, un champ vidé retire l’entrée) ; le × retire la ligne. Les champs « Filtrer » cherchent dans la liste et les boutons de tri la rangent de A à Z. Pour travailler beaucoup d’entrées d’un coup (filtres, tris, regroupements), carte « Modifier dans un tableur » : « Exporter en CSV… » donne un fichier à ouvrir dans Excel, Numbers ou LibreOffice (colonnes Catégorie, Entendu, Écrit) ; une fois modifié et enregistré en CSV, « Reprendre le CSV modifié… » montre ce qui change (retiré, modifié, ajouté) et **remplace** ton dictionnaire seulement après ton accord.

### Adresses e-mail : règle ton dictionnaire

Whisper entend mal les adresses : il efface souvent « arobase » et « gmail », ou écrit ton nom autrement (« jean point dupont point com »). Les signes ne peuvent pas le deviner. Dicte en détachant bien chaque mot (« jean arobase gmail point com »), et pour **ta propre adresse**, ajoute une correction : « Entendu » ce que Whisper écrit (relis-le dans l’historique), « Écrit » ton adresse complète. Ajoute de la même façon plusieurs « Entendu » pour « @ » (« arobase », « aro base », « a rond »…) et, si Whisper écrit ton nom autrement, une correction pour ton nom : le dictionnaire se règle au fil de l’eau, avec tes propres erreurs d’écoute.

[→ Ouvrir le dictionnaire](tab:dictionary)

## Commandes vocales {#commands}

Quand du texte est sélectionné, une phrase dite seule (rien d’autre dans la dictée) agit sur lui au lieu d’être collée. Sans sélection, ou avec d’autres mots autour, la phrase reste du texte ordinaire. Chaque commande reconnue laisse une entrée dans l’Historique, marquée « Commande vocale » : la commande reconnue, réussie ou échec. Jamais le texte sélectionné ni le résultat de la commande. **La phrase entendue n’est gardée que si tu coches « Garder le texte des commandes vocales »** (carte « Confidentialité de l’historique », décoché par défaut) ; cochée, elle l’est aussi pour une recherche ou un nouveau mail avec objet, donc avec ce que tu as cherché ou l’objet. Cochée, les commandes refusées ou non reconnues (« Commande inconnue », « Commande non reconnue »…) laissent aussi une entrée avec ce que Whisper a entendu, pour comprendre pourquoi une commande n’a pas marché ; décochée, elles ne laissent rien. L’entrée suit la durée de conservation et ne compte dans aucune statistique.

**La touche de commande.** Tiens **{{if command}}{{command}}{{/if}}{{if !command}}une touche de commande (aucune n’est réglée : à choisir dans Dicter){{/if}}** en plus de la touche de dictée : ce que tu dis est alors une commande, **jamais du texte collé**. Elle marche même si l’interrupteur des commandes est coupé, et les commandes ci-dessous marchent aussi sous cette touche. Si ce que tu dis n’est pas une commande, Scriibe le dit sur la pastille et **ne colle rien** : « Commande inconnue », « Commande non reconnue » (la phrase ressemble à une commande : essaie de la redire), « Commande trop longue » (plus de 25 mots) ou « Aucune sélection ». Une dictée prise par mégarde sous cette touche n’est donc jamais collée, et rien n’en est gardé, sauf si tu as coché « Garder le texte des commandes vocales » (carte « Confidentialité de l’historique »). Si tu tiens aussi la touche de traduction, seule une recherche (« nouvelle recherche Google recette de pain ») en profite : les mots cherchés sont traduits dans la langue de traduction réglée (anglais par défaut), jamais le nom du site ; si la traduction échoue ou est refusée, rien ne s’ouvre et la pastille le dit. Toute autre commande se fait sans traduction, mais la pastille garde « A→ » tant que tu tiens la touche de traduction. Pour changer la touche : Commandes vocales, « Touche tenue en plus pour dicter une commande ».{{if gnome}} Sous GNOME (Wayland), c’est un troisième raccourci de GNOME, au même endroit que les deux autres.{{/if}} *Pourquoi :* une touche à part évite qu’une phrase dictée normalement déclenche une action par erreur.

- **Ajouter au dictionnaire** : « ajouter au dictionnaire » ouvre la page Dictionnaire avec le texte sélectionné (un mot ou une expression, sur une ligne, 80 signes au plus) dans « Entendu » ; la case « Corriger aussi le mot dans le texte d’origine » le remplace aussi dans l’appli où tu l’avais sélectionné (voir « Corriger aussi le mot d’origine » dans Dictionnaire).
- **Caractères autour** : « entre parenthèses », « entre guillemets » (« » en français, " " en anglais), « entre crochets » ou « entre accolades » entourent la sélection ; un seul ⌘Z l’annule (sur Mac, dans Chrome et ses dérivés, où le texte est tapé, il en faut plusieurs). Sans sélection lisible (l’appli ne la rend pas, ou elle a disparu après un ⌘Z), la commande porte sur la **dernière dictée collée** si elle date de moins de 2 minutes et que tu es dans la même appli : Scriibe l’annule d’un ⌘Z puis colle le texte entouré. N’annule donc pas toi-même avant, et sélectionne à la main si tu as tapé entre-temps.
- **Gras, italique, souligné** : « mettre en gras », « mettre en italique », « mettre en souligné » appuient le raccourci de l’appli (⌘B, ⌘I, ⌘U sur Mac, modifiables). Scriibe n’écrit pas de Markdown : il se sert de l’appli.
- **Mes commandes** : dans la page « Commandes vocales », donne un titre, une phrase et un raccourci de l’appli (par exemple ⌘⇧X) : dire la phrase appuie ce raccourci, avec ou sans texte sélectionné selon ton choix. « Exporter mes commandes… » les enregistre dans un fichier **.scriibe.json** (non chiffré) ; « Importer des commandes… » montre d’abord un aperçu et **ajoute sans jamais remplacer** : un titre déjà pris reçoit un numéro, une phrase déjà utilisée par une autre commande est écartée, et une commande au raccourci illisible n’est pas importée. Relis un fichier venu de quelqu’un d’autre : une commande appuie un raccourci de l’appli.
- **Recherches sur internet** : **sous la touche de commande seulement**, « nouvelle recherche Google », « … YouTube », « … Wikipédia » ou « … DuckDuckGo » suivi de ce que tu cherches ouvre la recherche dans ton navigateur (Wikipédia s’ouvre en français, en anglais ou en espagnol selon la langue de la phrase dite ; en espagnol : « nueva búsqueda en Google »…). Dite sans la touche, la phrase reste du texte collé. **Recherche traduite** : tiens ensemble la touche de dictée, la touche de traduction (« Touche tenue en plus pour traduire ») et la touche de commande (« Touche tenue en plus pour dicter une commande »), puis dis par exemple « nouvelle recherche Google recette de pain » : Google s’ouvre avec « bread recipe » si la langue de traduction est l’anglais. Seuls les mots cherchés sont traduits, jamais le nom du site. Ils sont envoyés au moteur de mise au propre que tu as choisi, même s’il est en ligne. Wikipédia s’ouvre dans la langue de la traduction (anglais ou espagnol ; anglais aussi pour l’allemand, l’italien et le portugais). Sans moteur de mise au propre, ou si la traduction échoue, rien ne s’ouvre et la pastille le dit ; pour choisir un moteur : Moteurs et modèles. Dans la page « Commandes vocales », carte « Commandes intégrées », tu peux changer les phrases et ajouter tes propres sites : une adresse en **https://** avec **{q}** à l’endroit où va le texte cherché ; le nom du site doit être fixe (pas de **{q}** avant le premier /). Scriibe n’envoie rien lui-même : l’adresse s’ouvre dans ton navigateur par défaut, et ce qui est dit n’y entre qu’encodé. Ni le texte cherché ni le nom du site ne sont gardés dans l’historique ni dans le journal. Si la phrase n’est pas comprise, la pastille dit « Site de recherche inconnu » ou « Rien à chercher ». Tes sites partent avec l’utilisateur (case « Sites de recherche vocale ») mais sont **décochés à l’import** : relis l’hôte de chacun, car un site importé s’ouvre quand tu dis sa phrase. {{if gnome}}Pour la recherche traduite sous GNOME Wayland : tiens le raccourci de commande, puis, sans rien lâcher, ajoute la touche propre au raccourci de traduction (par exemple Ctrl + ↓ puis →).{{/if}}
- **Extraits** : **sous la touche de commande seulement**, une phrase que tu as choisie (par exemple « insérer mon adresse email ») colle un texte que tu as écrit (plusieurs lignes permises, 5 000 signes au plus). Dans la page « Commandes vocales », carte « Mes extraits » : un nom, une ou plusieurs phrases, le texte. La phrase doit être **toute** ce que tu dis (un mot seul suffit). L’extrait est collé **tel quel** : ni modèle, ni dictionnaire, ni typographie ; il n’entre **jamais** dans l’historique ni dans les statistiques, et le journal n’en garde que le numéro et la longueur. Ton presse-papiers d’avant est **toujours remis** (même si « Remettre le presse-papiers d’avant après le collage » est décoché) et l’extrait est marqué « à ne pas garder » pour l’historique du presse-papiers de Windows (Win+V) et les gestionnaires de presse-papiers du Mac. Si le collage échoue (par exemple l’autorisation Accessibilité manque), l’extrait reste dans le presse-papiers et la pastille te le dit. Dite sans la touche, la phrase reste du texte collé. Tes extraits partent avec l’utilisateur (case « Extraits vocaux »), mais ils sont **décochés à l’export comme à l’import** : un extrait peut contenir une adresse ou un IBAN, et le fichier le contiendrait en clair ; à l’import, la page montre le texte de chacun avant que tu le coches.
- **Applications** : **sous la touche de commande seulement**, une phrase que tu as choisie (par exemple « ouvre le navigateur ») ouvre une application installée sur cet ordinateur. Dans la page « Commandes vocales », carte « Mes applications » : tu choisis l’application dans la liste de celles qui sont installées, et c’est tout : Scriibe **calcule** les phrases en combinant des **mots d’ouverture communs** (« ouvre », « lance », « charge »…, modifiables) avec les **noms à dire** de l’application (par défaut son nom ; tu peux en ajouter : « le traitement de texte »). « ouvre » + « Safari » donne « ouvre Safari », et changer la liste des mots d’ouverture vaut pour toutes les applications. En haut de la carte, « Mots d’ouverture communs » : « Ajouter » un mot, « × » pour en retirer un, « Rétablir les mots proposés » pour revenir à la liste de départ. Dans « Nouvelle application », choisis l’application puis « Ajouter l’application » : son nom est proposé d’office, avec des exemples de phrases. Sur la carte de chaque application, « Noms à dire » liste ses noms (un au moins), « Phrases obtenues » montre ce que tu peux dire, et « Phrases » garde les tiennes. Une application déjà dans la liste, ou un nom déjà pris par une autre, est refusé : le message dit par quoi. Tu peux aussi écrire tes propres phrases (un mot seul suffit ; elle doit être **toute** ce que tu dis). Une phrase déjà prise (autre application, commande, signe dicté) est écartée et la carte dit par quoi. **Seules les applications de cette liste** peuvent s’ouvrir, et rien d’autre : aucune commande, aucun script, aucune option. À chaque fois, Scriibe relit la liste des applications installées et n’ouvre que celle-là ; une application désinstallée depuis le choix donne « Application introuvable ». La pastille dit « Ouverture de l’application » ; le journal n’en garde que le numéro (jamais le nom). Cette liste **reste sur cet ordinateur** : elle n’est ni exportée avec l’utilisateur ni restaurée depuis une sauvegarde d’un autre système. Sous Windows, ce sont les raccourcis du menu Démarrer (les applications du Store sans raccourci n’y sont pas). Dite sans la touche, la phrase reste du texte collé.
- **Nouveau mail** : **sous la touche de commande seulement**, « nouveau mail » (ou « nouveau courriel », « new email ») ouvre un message vierge dans ta messagerie par défaut ; « nouveau mail réunion de lundi » préremplit l’**objet** (un « objet » ou « sujet » en tête est ôté). Rien n’est envoyé, et il n’y a **pas de destinataire** : Scriibe ne lit pas tes contacts, donc « nouveau mail à Marie » met « à Marie » en objet. L’objet fait 200 signes au plus, sur une seule ligne ; il n’entre jamais dans l’historique ni dans le journal. Dite sans la touche, la phrase reste du texte collé.
- **Reformuler** : **sous la touche de commande seulement**, sélectionne un texte puis dis « reformuler » (ou « reformule ») : les idées sont remises dans l’ordre, en phrases complètes et claires, sans les hésitations ni les répétitions, et **sans changer le tutoiement ou le vouvoiement, la personne (je, nous, on) ni le ton**. La phrase doit être **toute** la dictée : « reformule en plus court » reste une consigne libre (voir la puce suivante). Même canal, mêmes limites et mêmes accords que la consigne libre (moteur sur cet ordinateur ou accord donné, 3 000 signes au plus, un seul {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} rend l’original). Un contrôle après le modèle compare, avant et après, les pronoms de personne (« tu », « je », « nous », « on » et le vouvoiement, avec leurs formes : « ton », « mon », « notre »…) : si l’un apparaît ou disparaît, rien n’est remplacé et la pastille dit « Reformulation non faite : le tutoiement, le vouvoiement ou la personne changeait ». Ce contrôle est volontairement strict : il peut refuser une bonne reformulation, jamais en laisser passer une qui glisse le vouvoiement dans un message tutoyé. *Limites :* l’impératif sans pronom (« viens » → « venez ») n’est pas vu, et le ton n’est pas vérifié par le programme (seulement demandé au modèle). La phrase est modifiable dans « Commandes vocales ». Ni la sélection ni le texte produit n’entrent dans l’historique ou le journal.
- **Reformuler la sélection** : **sous la touche de commande seulement**, sélectionne un texte puis dis en quelques mots (25 au plus) ce que tu veux en faire : « cherche les fautes », « rends ça plus amical », « raccourcis », « traduis en anglais ». Une phrase qui n’est ni une commande ni proche d’une commande devient la **consigne** : le texte reformulé remplace la sélection, et un seul {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} rend l’original (il est collé, jamais tapé). La sélection ne part **que vers un moteur de mise au propre sur cet ordinateur** : llama.cpp, ou LM Studio et Ollama à l’adresse 127.0.0.1, localhost ou [::1]. Pour un moteur en ligne (OpenRouter) ou sur une autre machine (un LM Studio de la maison), coche « Autoriser l’envoi de la sélection à ce moteur » dans Commandes vocales, carte « Reformulation de la sélection » : cet accord vaut pour ce moteur, ce modèle et cette adresse, et **tombe dès que l’un des trois change**. Sans accord, rien n’est envoyé ni remplacé, et la pastille te renvoie au réglage. Si tu changes d’application avant que Scriibe ait lu la sélection, rien n’est lu ni envoyé. Si tu en changes pendant que le modèle travaille, le texte n’est pas collé dans la nouvelle : il est seulement copié (sans entrer dans l’historique du presse-papiers), et la pastille le dit. Reste dans la même fenêtre jusqu’au collage : Scriibe vérifie l’application, pas l’onglet ni le document. Si le modèle répond au lieu de réécrire (« Voici… », « Aucune faute », ou une adresse web, un courriel ou un numéro absents de ta sélection), rien n’est remplacé : « Reformulation impossible ». « Rien à changer » : le modèle a rendu le texte tel quel. La sélection fait 3 000 signes au plus. Ni la sélection, ni la consigne, ni le texte reformulé n’entrent dans l’historique ou le journal (seulement les longueurs, le moteur et la durée), et ton presse-papiers d’avant est remis, comme pour un extrait. Sans sélection, la consigne donne « Commande inconnue ». *Limite :* dans un éditeur de code, la copie sans sélection prend la ligne entière ; Scriibe la croit alors sélectionnée et la remplace.- **Désactiver une commande** : dans la page « Commandes vocales », chaque commande a son interrupteur « Active ». Décochée, elle n’est plus reconnue : **sans la touche de commande**, sa phrase redevient du texte collé ; **sous la touche**, la pastille dit « Commande désactivée » et rien n’est fait. Les phrases, les raccourcis et la commande elle-même restent là (tu peux toujours les modifier ou la supprimer) : il suffit de recocher pour la retrouver. L’interrupteur de toutes les commandes reste au-dessus et garde son rôle ; les interrupteurs de chaque commande sont conservés quand il est coupé. Ils suivent l’utilisateur (changer d’utilisateur change le jeu de commandes) et partent avec lui à l’export pour les commandes intégrées ; un ancien utilisateur sans ce réglage a toutes ses commandes actives.

> Les phrases se changent dans la page « Commandes vocales » : deux mots au moins, et une phrase ne peut pas servir à deux commandes. Un interrupteur coupe toutes les commandes. Sur Mac, Windows et Linux, elles agissent sur le texte sélectionné ; si une application ne laisse pas lire sa sélection, la pastille dit « Sélection illisible » et rien n’est changé.

[→ Ouvrir les commandes vocales](tab:commands)

## Moteurs et modèles {#engines}

### Ce qui se passe entre ta voix et le texte

Quand tu relâches la touche, ta phrase passe par plusieurs étapes, chacune faite par quelqu’un (ou quelque chose) de différent :

1. **Le micro** enregistre ce que tu dis pendant que tu maintiens la touche. Rien d’autre : c’est un simple fichier de son.
2. **La transcription** (Whisper, ou Deepgram en ligne) écoute ce son et écrit les mots. C’est comme un sous-titreur : il entend, il n’interprète pas. Il écrit ce qu’il croit entendre, avec une ponctuation approximative, et il peut se tromper sur un nom propre ou un mot rare.
3. **Les corrections de texte** appliquent des règles fixes, sans modèle et sans attente : les signes dictés (« point à la ligne », « ouvrez la parenthèse »), les listes, et ton dictionnaire (« cloud code » → « Claude Code »).
4. **La mise au propre** est faite par un **modèle de langage** (llama.cpp sur cet ordinateur, ou OpenRouter en ligne). Lui comprend le sens : il retire les « euh » et les reprises, corrige la ponctuation, reformule si le mode le demande, et traduit si tu tiens la touche de traduction. Il suit la consigne du mode choisi, et un garde-fou vérifie qu’il n’a pas répondu à ta place ou inventé du texte.
5. **La typographie française** met les espaces avant « ? » ou « : », les « » et les apostrophes comme il faut, puis Scriibe **colle** le résultat là où est ton curseur.

> Deux modèles différents travaillent donc l’un après l’autre : celui qui écoute (Whisper) et celui qui rédige (le modèle de mise au propre). Ils ne servent pas à la même chose, et on peut choisir l’un en local et l’autre en ligne.

> Deux mots à ne pas confondre : la « mise au propre » est le nettoyage automatique qui suit chaque dictée (l’étape ci-dessus, avec le mode choisi) ; la « reformulation » est la commande vocale sur une sélection, sous la touche de commande (« reformule en plus court »). Ce sont deux fonctions différentes.

### Un programme, un modèle : à quoi sert le choix ?

Chaque étape a deux morceaux. Le **programme** (*whisper-server*, *llama-server*) est le moteur : petit, il sait faire tourner un modèle. Le **modèle** est un gros fichier qui contient tout ce que l’intelligence artificielle a appris : c’est lui qui fait la qualité. Un même programme peut faire tourner des modèles très différents, d’où le choix.

Choisir un modèle, c’est choisir un compromis entre quatre choses :

- **La qualité.** Un gros modèle entend mieux (Whisper « small » plus que « base ») ou rédige mieux (un modèle de 3 milliards de paramètres plus qu’un de 0,5 milliard). Un petit modèle se trompe plus : un mot mal entendu, une phrase mal reformulée, une reprise « non pardon » non corrigée.
- **La vitesse.** Un gros modèle fait plus de calculs, donc il met plus longtemps. Sur un portable à 4 cœurs sans vraie carte graphique, Whisper « small » quantifié met environ 9 s à transcrire une dictée de 10 à 25 s (mesuré), contre environ 3 s pour « base » ; une dictée de 10 s ou moins va plus vite (environ 3 s mesurées avec « small » non quantifié, pas encore mesurées avec la version quantifiée). Un modèle de rédaction de 3 milliards de paramètres y ajoute une dizaine de secondes par phrase. Un service en ligne répond en deux secondes environ, parce qu’il tourne sur des machines puissantes.
- **La place et la mémoire.** Un modèle prend de quelques centaines de Mo à plusieurs Go sur le disque, et autant en mémoire quand il travaille. Une carte graphique de 2 Go ne tient pas un modèle de 2 Go : Scriibe bascule alors tout seul sur le processeur.
- **La confidentialité et le coût.** En local, ta voix et ton texte restent sur l’ordinateur, et c’est gratuit. En ligne (Deepgram, OpenRouter), c’est rapide, mais ta voix ou ton texte part chez le service, et il faut une clé (souvent payante).

Sans idée précise, laisse l’assistant choisir : il mesure ton ordinateur et propose la combinaison qui convient, avec les temps qu’on a vraiment mesurés. Tu peux le **relancer quand tu veux** (bouton ci-dessus, ou Moteurs et modèles) si tu changes d’ordinateur, de carte graphique ou d’avis. L’assistant ne se termine pas tant qu’un moteur et un modèle de transcription ne sont pas installés (sauf moteur en ligne avec sa clé) : il te dit ce qui manque. Si ton système est en espagnol, la langue de dictée est réglée sur « Espagnol » ; s’il n’est ni en français, ni en anglais, ni en espagnol, sur « multi » ; sur une machine puissante (carte graphique, 12 Go de mémoire), il propose le modèle Whisper « turbo ».

### Choisir la transcription : sur cet ordinateur ou en ligne

La carte « Transcription et mise au propre » (Moteurs et modèles) a un champ « Transcription : ». Il liste les moteurs de transcription que Scriibe connaît. Chacun dit où passe ta voix :

- **« Whisper (sur cet ordinateur) »** (« Local ») : ta voix reste sur l’ordinateur, sans Internet et sans clé. Il faut le programme et un modèle installés, et c’est plus lent sur un ordinateur peu puissant.
- **« Deepgram (cloud) »** (« Cloud ») : le son de chaque dictée part chez Deepgram, un service en ligne. C’est rapide, mais il faut une clé (Profil), Internet, et c’est souvent payant. L’écran le rappelle : « Ta voix part chez Deepgram, un service en ligne. »

Un moteur qui ne peut pas servir est grisé avec « — indisponible », et la raison s’affiche dessous (une clé manquante, par exemple). Celui que tu as déjà choisi reste sélectionnable pour que tu le voies. En « Hors ligne strict », le moteur en ligne est grisé : la dictée serait refusée. Changer de moteur n’efface rien et ne touche pas à la mise au propre, qui se règle à part : tu peux transcrire en local et mettre au propre en ligne, ou l’inverse. Le choix joue à la prochaine dictée.

### À quoi sert le champ « Carte graphique » ?

Il ne concerne que la **mise au propre avec llama.cpp** (il n’apparaît pas pour les autres moteurs, et ne change rien à la transcription de Whisper). Il dit à *llama-server* sur quel matériel faire tourner le modèle. **Automatique** laisse llama.cpp décider, et Scriibe repasse seul sur le processeur si le modèle ne tient pas dans la mémoire de la carte. **Processeur seulement** force le processeur. « Lister les cartes » montre celles que *llama-server* sait utiliser. C’est utile sur un portable qui a deux cartes (une intégrée, une dédiée) quand le choix automatique tombe mal, ou quand le modèle est trop gros pour la carte.{{if mac}} Sur Mac, llama.cpp utilise la carte du Mac (Metal) de lui-même : le réglage Automatique suffit presque toujours.{{/if}}{{if linux}} Sous Linux, le programme proposé par Scriibe est la version processeur : le champ n’a d’effet qu’avec un *llama-server* compilé pour une carte.{{/if}}

### Quelle version des programmes ?

Les programmes que Scriibe installe lui-même sont **gérés** : chaque version de Scriibe fixe la version de *whisper-server* et de *llama-server* qu’elle a essayée, vérifiée par la signature de l’auteur. La carte « État de l’installation » (Moteurs et modèles) montre cette version (« b8123 (vulkan), géré par Scriibe »). Un programme installé autrement (Homebrew, gestionnaire de paquets) est un **moteur du système** : Scriibe ne le prend que s’il n’a pas de moteur géré, sauf si tu coches « Utiliser d’abord les moteurs du système » dans la carte « Les programmes » (réglage avancé, pour qui compile llama.cpp lui-même ; pris en compte au prochain lancement).

**Revenir à la version précédente d’un programme.** Scriibe garde la version qui servait avant la dernière installation d’un programme (celle de la mise à jour, d’un bouton ou du premier démarrage). Si la nouvelle te pose problème, la carte « État de l’installation » propose « Revenir à la version précédente » à côté du programme concerné. Avant de rien changer, Scriibe *essaie* la version précédente avec tes modèles, comme il l’a fait pour la nouvelle : si elle ne les lit plus (un modèle récent peut demander un programme récent), elle n’est pas rétablie, la page dit pourquoi et rien ne change. Si elle passe l’essai, elle sert dès la prochaine dictée, jamais au milieu d’une, et la version quittée devient la « précédente » : tu peux y retourner de la même façon. Ce retour ne concerne qu’un programme géré par Scriibe ; le retour de Scriibe lui-même (carte « Version de Scriibe » de Données et système) est un autre bouton.

**Versions des moteurs (Installation).** La carte « Versions des moteurs » liste les versions de whisper.cpp et de llama.cpp que cette version de Scriibe a essayées. « Installer » en range une à côté de celle qui sert, jamais par-dessus (la taille et la source te sont montrées avant). « Tester » compare la version installée à celle en service sur ton ordinateur : pour llama.cpp, les phrases types de l’essai des modes ; pour whisper.cpp, trois phrases que tu lis au micro (l’enregistrement reste en mémoire, n’est jamais écrit ni envoyé). Tu vois le temps, le texte et la mémoire occupée par chaque version, sans verdict : c’est à toi de juger. « Mettre en service » essaie la version avec tes modèles avant de la faire servir ; « Revenir à la version par défaut » remet celle de Scriibe. Un moteur du système (Homebrew, PATH) n’apparaît pas ici : Scriibe ne le vérifie pas. En bas de la carte, « Chercher les nouvelles versions » interroge GitHub quand tu cliques (jamais tout seul, et pas du tout en hors ligne strict) pour dire ce qui est sorti chez llama.cpp, whisper.cpp et Unsloth ; la recherche ne télécharge rien. « Installer » sur une ligne prend la version directement chez son auteur, sans attendre une version de Scriibe : elle n’est pas au manifeste signé, seule la somme SHA-256 publiée par GitHub est contrôlée, et elle reste marquée « non vérifiée par Scriibe ». Sa ligne disparaît de la liste quand elle n’est plus sur l’ordinateur. Elle s’installe à côté de celle qui sert ; teste-la avant de la mettre en service. whisper.cpp ne publie rien pour le Mac. Après une mise à jour de Scriibe, la version par défaut reprend. Parmi les versions de llama.cpp figure une build d’Unsloth (« b13171 (Unsloth) ») : Scriibe a vérifié sa somme SHA-256 et sa source (GitHub, `unslothai/llama.cpp`), mais elle contient du code que l’équipe de llama.cpp n’a pas relu ; elle n’est jamais celle par défaut, à toi de la choisir. Le whisper.cpp d’Unsloth n’est pas proposé : il est publié sans ses bibliothèques et dépend d’une build précise de leur llama.cpp, donc Scriibe ne pourrait pas en vérifier un fichier complet.

**Désinstaller une version.** Sur une ligne « installée » ou « précédente, gardée », le bouton « Désinstaller » supprime cette version. Avant, Scriibe te dit la version et la place libérée, et que la suppression est **définitive** : pas de corbeille, pas d’archive, il faudra la retélécharger pour la retrouver. Deux versions sont **protégées** : celle « en service » (elle n’a pas de bouton) et celle que la mise à jour de Scriibe a mise de côté pour son propre « Revenir » (le bouton est grisé, avec la raison). Le bouton refuse aussi pendant une dictée, un test ou une installation ; réessaie à la fin. Si un fichier est tenu ouvert, la version n’est pas supprimée et la page le dit. Si tu désinstalles la version « précédente », « Revenir » et le retour automatique en cas de panne ne seront plus possibles : si le moteur en service tombe en panne, Scriibe ne reviendra plus tout seul à l’ancienne version.

**Ne pas dicter pendant un test.** Tant qu’un test ou un essai de version tourne, un bandeau s’affiche en haut de toutes les pages : « Ne dicte pas pendant le test, cela l’interrompt. » (ou, pour l’essai avant une mise en service : « Ne dicte pas pendant l’essai de la version, cela le perturbe. »). Une dictée arrête le test après la phrase en cours (le résultat est alors partiel) ; pendant l’essai, elle charge un second moteur et peut le faire échouer. La dictée n’est pas bloquée : c’est à toi d’attendre. Le bandeau disparaît tout seul à la fin, et revient si tu recharges la page pendant que ça tourne. Pour whisper.cpp, il n’apparaît pas pendant que tu lis les trois phrases avec « Enregistrer ma voix » : seulement une fois « Lancer le test » cliqué.

**Un programme refusé.** Si Scriibe dit qu’un programme « a été modifié depuis son installation », il ne le lance pas, par sécurité. Le bouton « Réinstaller », sur la pastille d’erreur et dans la carte « État de l’installation », retélécharge la version vérifiée et la remet en service ; rien n’est téléchargé sans ce clic. En « Hors ligne strict », décoche la case le temps de réinstaller.

### Cartes verrouillées

Une carte dont l’étape d’avant manque garde son titre mais ne montre qu’une phrase, « Il faut d’abord… », et **un** bouton qui mène à cette étape : par exemple « Il faut d’abord installer les programmes » pour les versions des moteurs, « Aucun modèle pour l’instant » pour les modèles installés, « Il faut d’abord une mise au propre en service » pour le banc d’essai de la mise au propre, « Il faut d’abord pouvoir dicter » pour le banc de dictée, ou « Reformuler a besoin d’un modèle de mise au propre » pour la reformulation. Le verrou n’est jamais mémorisé : il se lève tout seul dès que l’étape est faite.

### Carte « Les programmes »

**À quoi elle sert.** Elle installe les deux programmes qui font tourner les modèles sur cet ordinateur : *whisper-server* pour la transcription, *llama-server* pour la mise au propre. Un modèle seul ne fait rien : il lui faut son programme.

**Quand t’en servir.** Quand la carte « État de l’installation », juste au-dessus, montre un ✘ devant *whisper-server* ou *llama-server* (d’habitude, l’assistant de départ les installe pour toi). Si tu dictes seulement en ligne (Deepgram et OpenRouter), tu n’en as pas besoin.

1. Clique sur « Voir la taille et la source » sous le programme qui manque.
2. Relis le nom du fichier, sa taille et l’adresse d’où il vient, puis clique sur « Télécharger ».
3. Confirme dans la fenêtre qui s’ouvre : rien n’est téléchargé avant ton accord.
4. Attends que la barre arrive au bout : « ✔ installé » s’affiche, et le ✘ de « État de l’installation » devient ✔.

{{if mac}}Sur Mac, ces programmes sont ceux de Scriibe, vérifiés par la signature de l’auteur, et chaque mise à jour de Scriibe les renouvelle ; Homebrew est une autre façon de les installer. {{/if}}{{if windows}}Avec une carte graphique, deux versions plus rapides sont proposées : « llama-server (carte graphique Vulkan) » pour la mise au propre et « whisper-server (carte NVIDIA, CUDA — bêta) » pour la transcription. Chacune remplace la version processeur ; pour revenir en arrière, retélécharge la version processeur. {{/if}}Laisse décochée la case « Utiliser d’abord les moteurs du système » si tu n’installes pas ces programmes toi-même.

La carte ne montre que les programmes de ton système ({{if mac}}Mac{{/if}}{{if windows}}Windows{{/if}}{{if linux}}Linux{{/if}}) : ceux que Scriibe lance, rien d’autre. Tu as déjà LM Studio ? Pas besoin d’autre programme : choisis son dossier dans la carte « Dossier des modèles » pour que llama-server lise ses modèles, ou choisis le moteur LM Studio pour la mise au propre (Moteurs, en haut de la page).

### Carte « Dossier des modèles »

**À quoi elle sert.** Scriibe range ses modèles dans son propre dossier, et ses téléchargements vont toujours là. Cette carte lui indique un dossier **en plus**, celui de LM Studio par exemple : ses modèles sont lus sur place, sans copie, et apparaissent dans « Modèles installés » et dans le choix du modèle. Scriibe n’y écrit, n’y déplace ni n’y supprime jamais rien, et ne ferme aucun programme qui s’en sert.

**Quand t’en servir.** Quand tu as déjà des modèles ailleurs (LM Studio, un disque externe) : tu évites d’en garder deux copies de plusieurs Go.

1. Clique sur « Dossier de LM Studio » (le bouton n’apparaît que si LM Studio est trouvé), ou sur « Choisir un dossier… » et désigne le dossier qui contient les modèles.
2. Lis la ligne sous le chemin : combien de modèles sont trouvés et combien sont adaptés à Scriibe, ou pourquoi le dossier ne se lit pas.
3. Choisis le modèle dans la partie Moteurs, en haut de la page : les modèles essayés, puis les adaptés, viennent d’abord.
4. Pour revenir au seul dossier de Scriibe, clique sur « Aucun (dossier de Scriibe seul) ».

Le choix est gardé après un redémarrage. Si le dossier disparaît (disque débranché, dossier renommé), Scriibe continue avec ses propres modèles et garde le réglage : tout revient quand le dossier revient. Un modèle de mise au propre de plus de 6 Go est « non adapté » : trop lent pour une dictée. Seuls les modèles GGUF et Whisper (ggml) sont lus ; les autres formats (MLX, ONNX) sont ignorés. {{if mac}}Si macOS refuse l’accès (Documents, Bureau, iCloud Drive, disque externe), autorise Scriibe dans Réglages Système → Confidentialité et sécurité → Fichiers et dossiers.{{/if}}

### Carte « Modèles installés »

**À quoi elle sert.** Elle liste les modèles rangés dans le dossier de Scriibe : leur nom, leur rôle (transcription ou mise au propre), leur taille, et « utilisé » pour ceux qui servent en ce moment. Un « téléchargement interrompu » est un fichier incomplet : tu peux le supprimer.

**Quand t’en servir.** Pour voir ce que tu as déjà avant d’en télécharger un autre, ou pour faire de la place : un modèle pèse de quelques centaines de Mo à plusieurs Go.

1. Repère le modèle dont tu n’as plus besoin (la taille est à côté du nom).
2. Clique sur « Supprimer », relis le nom et l’emplacement, puis confirme.
3. Si c’était le modèle « utilisé », choisis-en un autre dans la partie Moteurs, en haut de la page, ou installe-en un.

Les modèles du dossier choisi (carte « Dossier des modèles ») y figurent aussi, marqués « dans le dossier choisi (lecture seule) » : pas de bouton « Supprimer », Scriibe ne les supprime jamais.

### Carte « Modèles recommandés »

**À quoi elle sert.** Des modèles essayés avec Scriibe, pour démarrer sans chercher : trois modèles Whisper pour la transcription (« large-v3-turbo » recommandé) et un seul modèle de mise au propre, Gemma 4 E4B, le seul passé au banc avec un bon résultat. Plus un modèle est gros, mieux il entend ou rédige, et plus il est lent ; au-delà de 6 Go, un modèle de mise au propre est trop lent pour une dictée.

**Quand t’en servir.** Au premier démarrage si l’assistant ne l’a pas fait, ou quand tu veux un modèle plus précis ou plus rapide que le tien. Sans idée précise, l’assistant de l’Accueil choisit pour toi.

1. Lis la ligne sous chaque modèle : ce qu’il vaut et sa taille approximative.
2. Clique sur « Voir la taille et la source », relis, puis « Télécharger » et confirme.
3. Une fois « ✔ installé », vérifie dans la partie Moteurs, en haut de la page, que c’est bien lui qui est choisi.
4. Pour juger le changement, fais un passage du banc de dictée (Mesures et essais) avant et après.

Tu as déjà ce modèle dans LM Studio ? Ne le télécharge pas une deuxième fois : choisis le dossier de LM Studio dans la carte « Dossier des modèles ».

### Carte « Ajouter un modèle depuis Hugging Face »

**À quoi elle sert.** Hugging Face est le grand site où les modèles sont publiés. La carte y cherche un modèle qui n’est pas dans la liste recommandée, par exemple un modèle sorti récemment.

**Quand t’en servir.** Quand tu sais quel modèle tu veux essayer. Pour un premier réglage, préfère les modèles recommandés : eux ont été essayés avec Scriibe.

1. Choisis le genre de modèle : « Mise au propre (GGUF) » ou « Transcription (Whisper) ».
2. Tape des mots à chercher (« qwen3 instruct », « gemma »), le nom d’un dépôt (« propriétaire/nom ») ou son adresse, puis clique sur « Chercher ». Les résultats se classent par « les plus téléchargés », « tendance » ou « les plus récents ».
3. Clique sur un dépôt : ses fichiers s’affichent avec leur vraie taille.
4. Pour la mise au propre, prends un fichier dont le nom contient « Q4_K_M » : un bon compromis entre taille et qualité. Plus le fichier est gros, plus il est lent.
5. Clique sur « Télécharger », relis le nom, la taille et la source, puis confirme.
6. Une fois « ✔ installé », choisis le modèle dans la partie Moteurs, en haut de la page.

> Un modèle trouvé ainsi n’a pas été essayé avec Scriibe : il peut être lent, trop gros pour ta mémoire, ou mal suivre les consignes. Compare-le d’abord avec le banc d’essai de la mise au propre (Mesures et essais). La recherche va sur Internet, seulement quand tu cliques.

[→ Choisir les moteurs](tab:engines#moteurs) [→ Installer un modèle](tab:engines#install-modeles-recommandes) [→ Comparer avec le banc de dictée](tab:measures#bench-banc-de-dictee-les-17-phrases-de-scribe)

## Sur cet ordinateur ou en ligne {#privacy}

{{if settings}}Avec tes réglages actuels, {{if whisper}}ta voix reste sur cet ordinateur{{/if}}{{if deepgram}}l’enregistrement de chaque dictée part chez Deepgram{{/if}}, et {{if cleanup-none}}aucun modèle ne met le texte au propre (la traduction est alors indisponible){{/if}}{{if cleanup-local}}le texte est mis au propre sur cet ordinateur{{/if}}{{if cleanup-online}}le texte part chez OpenRouter pour être mis au propre{{/if}}.{{if all-local}} Ta voix et ton texte restent sur cet ordinateur.{{/if}}{{/if}}

- **Whisper** (transcription) et **llama.cpp** (mise au propre) tournent sur cet ordinateur : ta voix et ton texte restent sur l’ordinateur.
- **Deepgram** reçoit l’enregistrement de chaque dictée, une fois la touche relâchée (rien en dehors de tes dictées) ; **OpenRouter** reçoit le texte transcrit pour le mettre au propre.
- **Mémoire** : Whisper s’arrête après 10 minutes sans dictée et revient à l’appui de la touche, pendant que tu parles ; le modèle de mise au propre de llama.cpp se libère après 30 minutes par défaut (réglable, pour l’un comme pour l’autre : de 1 minute à 1 heure, ou « Jamais »). *Pourquoi :* ils occupent plusieurs Go de mémoire. Après une libération, la première dictée est plus lente : sur un ordinateur sans carte graphique, compte 15 à 45 s pour le modèle local ; le préchargement au lancement l’évite pour la première.
- Les mots de « Mes mots » accompagnent la dictée : vers Deepgram et OpenRouter si tu les utilises.
- La traduction passe toujours par le moteur de mise au propre, même en Littéral.
- Choisis « Aucune » comme mise au propre pour ne charger aucun modèle : le texte est transcrit tel quel (signes dictés, dictionnaire, typographie). Les modes et la traduction sont alors indisponibles.
- L’historique, le dictionnaire, les réglages et les passages du banc restent sur cet ordinateur, dans le dossier de données (Données et système).
- Historique, carte « Confidentialité de l’historique » : décoche « Garder le texte des dictées » pour ne garder que les statistiques (date, appli, mots, durée, temps) ; « Garder le texte des commandes vocales » (décoché par défaut) règle à part la phrase entendue des commandes ; ou « Ne garder que les derniers jours » : les dictées plus anciennes sont supprimées, il n’en reste que des totaux par jour, sans texte, pour l’Accueil. Un aperçu du nombre de dictées touchées s’affiche avant toute suppression. Cela ne change pas ce que reçoivent Deepgram ou OpenRouter pendant la dictée.
- Les clés de Deepgram et d’OpenRouter ne sont jamais affichées ni écrites dans le journal ; {{if mac}}elles sont rangées dans le trousseau du Mac.{{/if}}{{if linux}}sous Linux, elles sont rangées dans le trousseau du bureau (Secret Service, paquet libsecret-tools) ; sans trousseau, rien n’est enregistré et tu les donnes par des variables d’environnement, avant de lancer Scriibe.{{/if}}{{if windows}}elles sont rangées dans le Gestionnaire d’identifiants de Windows.{{/if}}
- **Moteurs avancés** : ils passent par une autre appli (LM Studio, Unsloth Desktop, Ollama) que tu installes et règles toi-même ; llama.cpp, intégré à Scriibe, suffit pour commencer. Dans le sélecteur « Mise au propre », ils sont rangés dans le groupe « Avancé · applis de modèles ».
- **Unsloth Desktop** (moteur de mise au propre sur cet ordinateur) : Scriibe lui parle seulement à l’adresse de cet ordinateur (`localhost`, `127.0.0.1` ou `::1`), même hors du hors ligne strict, car sa clé ne part jamais ailleurs. La clé se crée dans Unsloth Desktop et se colle dans Moteurs et modèles ; elle est gardée dans le coffre du système, jamais dans un fichier ni dans le journal. Tu charges le modèle de ton choix dans Unsloth Desktop, ou tu en prends un dans « Modèles proposés pour Scriibe » (Moteurs et modèles, bloc Unsloth Desktop) : Unsloth Desktop le télécharge depuis Hugging Face (dépôt `unsloth`) puis le charge, avec l’avancement affiché. La liste est fermée et livrée avec Scriibe : fichiers de 6 Go au plus, d’une famille déjà essayée au banc de la mise au propre, en français, anglais et espagnol. Aujourd’hui : Gemma 4 E4B (QAT), le recommandé (le meilleur au banc pour les titres cités et les accords) ; Gemma 4 E2B (QAT), pour un ordinateur de 8 Go ; Qwen3.5 2B, le plus léger, qui corrige moins (titres cités, accords). Si un modèle est déjà chargé, Scriibe te prévient qu’Unsloth Desktop va le décharger avant de continuer ; pour annuler, utilise Unsloth Desktop. Scriibe ne décharge ni ne supprime jamais rien de lui-même, et le bouton est grisé en hors ligne strict (Unsloth peut aller sur Internet). Si Unsloth est fermé, la dictée est collée sans mise au propre, avec un message.

### Hors ligne strict

La case « Hors ligne strict » (Moteurs et modèles) garantit que **rien ne sort de cet ordinateur**, même sur un clic.

- **Refusé** : Deepgram et OpenRouter (la dictée est refusée avec un message, jamais de repli silencieux sur un autre moteur), LM Studio ou Ollama à une adresse qui n’est pas `localhost`, `127.0.0.1` ou `::1`, la vérification automatique de version et la mise en service automatique des moteurs au lancement.
- **Refusé aussi, même sur un clic** : télécharger un modèle ou un programme (onglet Installation), chercher sur Hugging Face, chercher ou installer une mise à jour de Scriibe (onglet Mise à jour). Les boutons sont grisés, avec une phrase qui dit quoi décocher. Un téléchargement en cours s’arrête quand tu coches la case (le fichier partiel reste).
- **Pour installer ou mettre à jour** : décoche « Hors ligne strict », fais l’installation, puis recoche-la.
- **Pas concerné** : les commandes vocales qui ouvrent une recherche (Google, Amazon, YouTube, Wikipédia) ou un nouveau mail. Scriibe n’envoie rien : il ouvre ton navigateur ou ta messagerie, à ta demande.
- Si Deepgram est ton moteur de transcription, choisis d’abord Whisper : la case ne change pas de moteur toute seule.

[→ Les moteurs](tab:engines#moteurs) [→ Confidentialité de l’historique](tab:history#conservation)

## Profil {#profile}

### Plusieurs utilisateurs

Si plusieurs personnes dictent sur le même ordinateur (ou si tu veux séparer deux usages), chacune a son **utilisateur** : son dictionnaire, ses modes personnels, ses commandes, son historique et ses statistiques, et ses réglages de personne (prénom, genre, langues, mode choisi, conservation de l’historique). Les touches, le micro, les sons, les moteurs, l’apparence et les clés d’API restent ceux de l’ordinateur, communs à tous. Tout est rangé dans le dossier de données, sous « utilisateurs ». Une personne seule n’a qu’un utilisateur (« Principal ») et ne voit presque rien de ce chapitre.

- **Gérer les utilisateurs.** Profil, carte « Utilisateurs » : « Créer un utilisateur » (vide, ou copié de l’utilisateur actif : ses réglages de personne et son dictionnaire, jamais l’historique ni les statistiques), « Renommer », « Utiliser » pour passer à un autre, « Mettre de côté ».
- **Passer de l’un à l’autre.** Par la carte « Utilisateurs » ou, dès qu’il y a deux utilisateurs, par le sous-menu « Utilisateur » de l’icône {{if mac}}dans la barre des menus{{/if}}{{if linux,windows}}près de l’horloge{{/if}}, qui coche l’utilisateur actif. Il n’y a pas de raccourci clavier, pour ne pas changer sans le voir. Le changement est refusé pendant une dictée. La page se recharge ; l’Accueil te salue par le nom de l’utilisateur actif (si ton prénom est vide) et montre ses statistiques. Le début de la consigne du modèle change (mots, mode, genre) : le modèle est préchargé de nouveau et la première dictée qui suit peut être un peu plus lente.
- **Mettre de côté.** (Le bouton remplace « Supprimer » : rien n’est effacé.) Après confirmation, le dossier de l’utilisateur est déplacé dans « utilisateurs-supprimes », dans le dossier de données : Scriibe ne l’efface jamais. Pour le reprendre, remets son dossier dans « utilisateurs » à la main, puis relance Scriibe. L’utilisateur actif ne se met pas de côté : passe d’abord à un autre.
- **Deux fenêtres, ou l’icône pendant que la page est ouverte.** Si l’utilisateur change pendant que la page est ouverte, elle s’en aperçoit en quelques secondes et se recharge. Si tu enregistres juste avant, Scriibe refuse d’écrire chez l’autre utilisateur, recharge la page et te le dit : rien n’est mélangé, mais ce que tu venais de faire est à refaire.

La sauvegarde complète (Données et système) contient l’utilisateur actif et les réglages de l’ordinateur : pour sauvegarder tout le monde, fais-la pour chaque utilisateur, en passant de l’un à l’autre.

[→ Gérer les utilisateurs](tab:profile#utilisateurs)

### Exporter et importer un utilisateur

Pour reprendre sa configuration sur un autre ordinateur, la sauvegarder ou la donner à quelqu’un : Profil, carte « Utilisateurs », « Exporter… » sur la ligne de l’utilisateur (l’actif ou un autre : on peut ainsi exporter avant de mettre un utilisateur de côté). Scriibe montre ce qui va partir, par catégorie, avec une case chacune et la liste en un clic, puis ouvre la boîte « Enregistrer sous » du système{{if linux}} (sous Linux, si le bureau n’en offre pas, le fichier est placé dans le dossier Documents, sans jamais écraser un fichier qui existe déjà){{/if}}. Le fichier **.scriibe.json** n’est pas chiffré : relis-le avant de le partager.

- **Ce qui part.** Les réglages de personne (langues, genre, mode choisi, fidélité de Simple, modes masqués du menu, puce des listes, commandes vocales et leurs phrases), les mots, les corrections, les modes personnels (avec ou sans leurs exemples), les consignes modifiées des modes livrés, les commandes perso et leurs phrases. Le **prénom et le nom affiché** sont décochés par défaut.
- **Ce qui ne part jamais.** Les clés d’API, l’historique, les statistiques (et les réglages qui règlent leur conservation), le banc d’essai et les réglages de l’ordinateur (touches, micro, sons, moteurs, apparence). Pour tout sauvegarder, il y a la sauvegarde complète.
- **Importer.** « Importer un utilisateur… », puis choisis le fichier (sous Linux, écris son chemin). Scriibe refuse ce qui n’est pas un fichier d’utilisateur ou qui est trop gros, puis montre un aperçu : un nom à donner et une case par catégorie. **Un import crée toujours un nouvel utilisateur**, qui ne devient pas actif d’office, et ne touche à aucun de ceux en place ; un nom déjà pris reçoit un numéro. Mêmes limites et mêmes règles que les imports du dictionnaire et des commandes : identifiants neufs, titres numérotés, raccourcis illisibles écartés. Relis un fichier venu de quelqu’un d’autre : une correction remplace un mot dans toutes tes dictées, une consigne est donnée au modèle, une commande appuie un raccourci de l’appli.

### Les utilisateurs et les versions précédentes de Scriibe

Au premier lancement qui range les données par utilisateur, Scriibe fait d’abord une **sauvegarde** de tes fichiers dans « sauvegarde-avant-utilisateurs-*date* » (dans le dossier de données), puis crée l’utilisateur « Principal » avec ton prénom, ton dictionnaire, ton historique et tes statistiques. Scriibe n’efface jamais ce dossier : supprime-le toi-même quand tu es sûr de ne pas revenir en arrière. Il garde ton historique tel qu’il était, textes dictés compris, même si tu règles ensuite « Garder le texte » sur non ; la désinstallation l’envoie à la Corbeille avec le reste.

- **Revenir à une version antérieure de Scriibe.** Elle ne connaît pas les utilisateurs : elle lit le dossier de données sans erreur, mais ton dictionnaire, tes modes et ton historique y paraîtront vides. Pour les retrouver, quitte Scriibe, puis remets à la main, à la racine du dossier de données, les fichiers du dossier de sauvegarde (settings.json, dictionary.json, history.json, history-totals.json). Si tu relances plus tard la nouvelle version, elle reprend l’utilisateur existant au lieu d’en refaire un.
- **Copier le dossier de Scribe par-dessus.** Si tu copies le dossier de données de Scribe dans un dossier déjà rangé par utilisateur, Scriibe garde ton utilisateur tel quel et ne fusionne rien : les fichiers copiés sont mis de côté dans une nouvelle sauvegarde. Pour reprendre les données de Scribe, copie son dossier avant le premier lancement de cette version de Scriibe.
- **Si le rangement échoue.** Scriibe garde l’ancien rangement pour ce lancement et réessaie au suivant ; le journal en dit la raison, et la carte « Utilisateurs » prévient que les utilisateurs ne sont pas disponibles.

## Apparence {#indicator}

Pendant la dictée, une petite pastille en bas de l’écran montre où en est Scriibe, sans que tu aies à regarder ailleurs. Elle ne prend jamais le focus : ce que tu tapes continue d’aller dans ton appli. *Pourquoi :* sans cela, tu ne saurais pas si Scriibe t’entend, avant d’avoir parlé dans le vide.

::: samples
Écoute
Mise au propre
Collé
:::

- **Écoute** : « J’écoute… », ou un point ou une courbe qui suit ta voix selon le style. « Je n’entends rien… » ou « Je t’entends à peine… » si le micro est trop faible.
- **Mise au propre** : un arc qui tourne (avec « Mise au propre… » dans la pastille), le temps de transcrire et de mettre au propre. Pour une traduction, la langue est annoncée.
- **Collé** : un ✓ confirme que le texte est arrivé.
- **{{if mac}}L’icône de la barre des menus{{/if}}{{if windows}}L’icône près de l’horloge{{/if}}{{if linux}}L’icône de la barre du haut{{/if}}** change toujours de couleur : **gris** au repos, **rouge** pendant l’écoute, **orange** pendant le traitement, **vert** une fois le texte collé, **bleu** pour un message. Elle sert quand la pastille est coupée.{{if linux}} Si ton bureau n’affiche pas l’icône, l’état se lit dans la barre latérale de la page.{{/if}}
- {{if mac,linux}}**Le mode à côté de l’icône** : dans Apparence, carte « Apparence de l’indicateur », la case « Écrire le mode actif à côté de l’icône de la {{if mac}}barre des menus{{/if}}{{if linux}}barre du haut{{/if}} » (décochée au départ) écrit le nom court du mode (Simple, Formel, Littéral…) à côté de l’icône, et le change dès que tu changes de mode. Un nom de mode personnel trop long est coupé avec « … ». Réglage de l’ordinateur, comme le reste de l’apparence. *Pourquoi :* on voit le mode sans ouvrir le menu.{{/if}}{{if windows}}**Le mode dans l’infobulle** : passe la souris sur l’icône près de l’horloge, l’infobulle dit l’état et le mode actif (« … · Mode : Simple »). Windows n’affiche pas de texte à côté de l’icône : pas de réglage à cocher.{{/if}}
- **Erreur** : quand une commande n’est pas reconnue ou ne se fait pas, ou quand la dictée échoue (micro, transcription), la pastille reste affichée avec ce qui s’est passé, jusqu’à un clic sur sa croix ✕ ou jusqu’à ta dictée suivante. Pour une commande, un court son grave l’accompagne (sauf si tu as coupé les sons). Cliquer la croix est conçu pour ne pas prendre le focus (ton appli le garde) ; si, sur ton système, la frappe ne va plus dans ton appli après un clic, reclique dans ton appli.
- **Message** : un texte copié sans être collé, un conseil ou un refus s’affiche sur la pastille pendant 10 secondes par défaut ; la durée se règle dans Apparence, carte « Apparence de l’indicateur », « Durée des messages » (de 3 à 30 secondes). Les confirmations brèves (« Rien entendu », « Ouverture de l’application ») gardent leur courte durée. *Pourquoi :* 4 secondes ne suffisaient pas pour lire une phrase qui cite un chemin de menus. Quand un message (ou une erreur) cite une carte, **clique sur la pastille** : la fenêtre de Scriibe s’ouvre sur cette carte, dépliée. Cliquer ne prend pas le focus de ton appli, comme la croix.
- **Commande et traduction** : pendant une dictée de commande, la pastille prend une couleur à elle (rose par défaut) et montre un repère « ›_ » ; pendant une traduction, elle devient orange par défaut avec « A→ ». Ainsi tu vois du premier coup d’œil quel mode tu as lancé, sans dépendre de la seule couleur. Les deux couleurs se choisissent dans Apparence (« Couleur en commande », « Couleur en traduction »). Le style « point », trop petit pour un repère, change seulement de couleur. Avec les deux touches tenues (recherche traduite), la pastille garde la couleur de la commande et montre « ›_ A→ ».
- Trois styles (pastille, point sobre, vumètre), trois positions, douze couleurs et une transparence réglable. La pastille est active par défaut ; elle se coupe dans les réglages. L’apparence de la fenêtre (claire, sombre ou celle du système) se règle au même endroit, dans Apparence.

### Affichage : Essentiel ou Avancé

Au début, Scriibe n’affiche que l’**Essentiel** : ce qui sert à dicter, à régler son texte et à s’installer. Tout ce qui est marqué « Avancé » (les versions des moteurs, les adresses de LM Studio, Ollama et Unsloth, l’import de modes, plusieurs utilisateurs, Mesures et essais…) est masqué, mais rien n’est supprimé. Un bouton en bas du menu, au-dessus de « Aide », bascule : « Afficher tout (affichage avancé) » ou « Revenir à l’essentiel » ; la carte « Affichage » d’Apparence fait la même chose. Un lien qui vise une carte masquée (dans l’Aide, un message, un verrou) l’affiche avec un bandeau « Réglage avancé » et un bouton « Tout afficher ». Un réglage que tu utilises déjà (un moteur LM Studio en service, un mode à toi, un deuxième utilisateur…) reste visible. Si tu utilisais déjà Scriibe avant cette version, tu vois tout, comme avant.

### Ajouter une langue

Scriibe parle trois langues (français, anglais, espagnol), mais tu peux en ajouter d’autres sans rien installer : une langue est un dossier de fichiers que tu poses dans le dossier de Scriibe. *Pourquoi :* une langue de plus ne demande ni mise à jour ni compilation, seulement un dossier que Scriibe vérifie avant de l’accepter.

- Dans Apparence, carte « Langues » : « Ouvrir le dossier des langues » ouvre le bon dossier. Crée-y un sous-dossier dont le nom est le code de la langue (`it`, `pt`, `de`…) avec au moins `langue.json` et `interface.json` (un `{}` suffit) ; `dictee.json` (signes dictés et commandes vocales), `consignes.json` (consigne de mise au propre) et `aide.md` sont facultatifs.
- **Relance Scriibe** : les langues ajoutées ne sont lues qu’au lancement. La carte dit alors si le pack est accepté ou écarté, et pourquoi.
- Sans `dictee.json` ou sans commandes, il n’y a **aucune commande vocale** dans cette langue ; sans `consignes.json`, la mise au propre reçoit la consigne **française** et le modèle écrit en français ; un texte non traduit s’affiche en anglais.
- Si le dossier disparaît ou devient invalide, les phrases de commande que tu avais personnalisées pour cette langue sont perdues et la langue dictée retombe sur le français.

::: example
Tu dis :: *« ciao virgola come stai punto interrogativo »*
Scriibe colle :: **Ciao, come stai ?**
Avec un pack italien qui définit « virgola » et « punto interrogativo », les signes dictés s’écrivent comme en français.
:::

Le guide complet (fichiers, vérification par `scriibe langue verifier`, pièges) est dans `docs/LANGUES.md` du dépôt.

[→ Régler l’indicateur](tab:appearance#indicateur)

## Données et système {#data}

### Lancer Scriibe à l’ouverture de session

Données et système, carte « Lancer au démarrage » : coche la case et Scriibe se lance tout seul quand tu ouvres ta session, **sans fenêtre** : l’icône {{if mac}}dans la barre des menus{{/if}}{{if linux,windows}}près de l’horloge{{/if}} est là et la touche de dictée est prête. C’est décoché par défaut ; décocher retire l’entrée. {{if mac}}L’entrée est visible dans Réglages Système → Général → Ouverture (macOS peut afficher une notification « élément d’arrière-plan ajouté », c’est normal). Si tu déplaces Scriibe.app, lance-la une fois à la main : l’entrée se met à jour. Si tu l’as désactivée dans les Réglages Système, la case est décochée ; la recocher la réactive.{{/if}}{{if linux}}L’entrée est un fichier dans ~/.config/autostart, visible dans « Applications au démarrage » de ton environnement de bureau. Si tu déplaces Scriibe, lance-la une fois à la main : l’entrée se met à jour.{{/if}}{{if windows}}L’entrée est visible dans le Gestionnaire des tâches, onglet « Applications de démarrage » ; si tu l’y désactives, la case est décochée, et la recocher la réactive. Si tu déplaces scriibe.exe, lance-le une fois à la main : l’entrée se met à jour. Au démarrage, aucune fenêtre noire ne s’ouvre.{{/if}}

### Sauvegarder et restaurer tes données

Données et système, carte « Sauvegarder et transférer », en haut (sauvegarde complète) : « Enregistrer une sauvegarde » écrit un seul fichier (.scriibe.json) avec tes réglages et tes modes, ton dictionnaire, ton historique et tes statistiques. Scriibe le relit avant de dire « fait ». Le fichier est en clair et l’historique contient tes textes dictés : range-le où tu veux, pas dans le dossier de Scriibe. Les clés d’API, les modèles téléchargés, les bancs d’essai et les journaux n’en font pas partie. « Restaurer une sauvegarde » montre d’abord ce qui sera remplacé, demande ton accord, garde une copie de l’état actuel dans le dossier de données (avant-import-…) puis redémarre Scriibe. Si la sauvegarde vient d’un autre système, les touches, le micro, les sons et les chemins de modèles de cet ordinateur sont gardés. Plus bas, la même carte a une ligne par export et import d’une partie (utilisateur, dictionnaire, modes, commandes vocales) : chaque bouton ouvre, sur sa page, la carte d’export ou d’import que tu y trouves aussi ; la conservation de l’historique y est un lien vers sa carte.

### Désinstaller Scriibe

Données et système, carte « Désinstaller Scriibe » (ou, en dépannage, la commande « scriibe desinstaller », qui montre la liste exacte avec « --liste » sans rien toucher). Scriibe montre d’abord **la liste exacte** de ce qui part, avec les tailles, et de ce qui reste ; propose une **sauvegarde** (cochée) ; puis demande une dernière confirmation. Si la sauvegarde échoue ou est annulée, rien n’est supprimé. Tout part **à la Corbeille** ({{if mac}}celle du Mac{{/if}}{{if linux}}celle de ton bureau{{/if}}{{if windows}}celle de Windows{{/if}}), donc récupérable tant que tu ne la vides pas : tes réglages, ton dictionnaire, ton historique, les moteurs téléchargés, les caches de la fenêtre et le programme lui-même. La case « Garder mes modèles téléchargés » laisse le dossier des modèles en place pour une réinstallation. Les modèles rangés ailleurs (LM Studio, par exemple) ne sont jamais touchés ; un lien vers un modèle est retiré sans toucher au modèle. Les clés d’API sont effacées {{if mac}}du trousseau (macOS peut redemander l’accès, jusqu’à une fois par clé ; sinon : Trousseaux d’accès, recherche « Scriibe »){{/if}}{{if linux}}du trousseau du bureau (« secret-tool clear service Scriibe account openrouter » si besoin) ; retire aussi DEEPGRAM_API_KEY et OPENROUTER_API_KEY de ton profil de shell si tu les y avais mises{{/if}}{{if windows}}du Gestionnaire d’identifiants (Informations d’identification Windows, « Scriibe »){{/if}}, et l’entrée de démarrage est retirée. {{if mac}}Les autorisations de Scriibe sont retirées aussi (si besoin : Réglages Système → Confidentialité et sécurité) : après une réinstallation, macOS les redemande, Surveillance de l’entrée (la touche), Accessibilité (le collage) et Micro, et Scriibe doit être relancée après chacune. Si tu retires Scriibe d’une de ces listes avec le « − », le « + » la retrouve avec ⌘ + Maj + G, en tapant ~/Applications. {{/if}}Pour finir, Scriibe se ferme, un assistant fait le travail et un dernier message dit ce qui est parti et ce qui reste. Le bouton est grisé si la variable SCRIIBE_DATA est définie (essais), et un programme compilé ou partagé n’est pas supprimé.{{if windows}} Si tu as installé Scriibe avec l’installateur, tu peux aussi passer par Paramètres → Applications → Applications installées → Scriibe → Désinstaller : il demande s’il faut supprimer aussi tes données (« Non » par défaut).{{/if}}{{if linux}} Si tu as installé Scriibe avec le script, « bash installer-scriibe-linux.sh --desinstaller » la retire aussi (lis le script avant de le lancer) : il demande s’il faut supprimer aussi tes données (« non » par défaut).{{/if}}

## Mesures et essais {#measures}

Ces outils ne servent pas au quotidien : ils répondent à une question précise. Choisis-les selon ce que tu veux savoir.

#### Scriibe marche-t-il bien chez moi, en vrai ?

Le Banc d’essai (Mesures et essais) : tu lis 17 phrases pièges (hésitations, reprises, questions, signes dictés), et chacune est contrôlée automatiquement. Il montre ce que Whisper a entendu, ce qui serait collé, les temps de chaque étape, et le niveau du micro.

#### Les phrases du banc ne sont pas dans la bonne langue.

Elles suivent la langue dictée (Dicter → « Langue dictée »), pas la langue de l’interface : Whisper transcrit dans la langue choisie, donc on lit des phrases de cette langue. Pour lire les 17 phrases en anglais, choisis « Anglais », puis remets « Français » quand tu as fini. Le test de frappe, lui, suit la langue de l’interface.

#### Qu’est-ce qu’un changement a modifié ?

Chaque passage du banc est gardé avec ses réglages (version, moteurs, modèles, micro). Refais un passage après avoir changé un réglage ou installé une mise à jour, puis « Comparer deux passages » : les mots changés, et les contrôles gagnés ou perdus. C’est ainsi qu’on juge Whisper « small » contre « base », ou le cloud contre le local.

#### Quel moteur choisir sur mon ordinateur ?

L’assistant de l’Accueil propose une chaîne selon les cœurs, la mémoire et la carte graphique, avec les temps mesurés sur un portable ordinaire. Un passage du banc dit ensuite si elle te convient. Attention : un seul passage de 17 phrases donne une tendance, pas une mesure ferme ; relire les phrases change aussi ce que Whisper entend.

#### Quel modèle de mise au propre choisir ?

Mesures et essais, carte « Banc d’essai de la mise au propre ». Pas besoin de parler : seule la mise au propre est essayée, sur une phrase écrite.

1. Écris une phrase comme tu la dirais, avec ses « euh » et ses reprises (« Rétablir l’exemple » remet celle de départ).
2. Avec « + Ajouter un modèle », choisis chaque modèle à comparer : le moteur, puis le modèle.
3. Clique sur « Lancer les essais » : chaque modèle rend son texte et son temps, côte à côte, avec le mode en cours.
4. « Utiliser ce modèle » le choisit pour tes dictées.

Un modèle en ligne (OpenRouter) envoie la phrase chez le service, comme pour une dictée.

#### Comment retrouver les dictées que le modèle a retouchées ?

Dans l’Historique, coche « Dictées reformulées » : seules restent les dictées dont la mise au propre a changé le texte (la pastille « Reformulée » les marque aussi), quel que soit le mode, Simple compris. Le filtre se combine avec la période, l’appli et les mots cherchés. Ne comptent pas : une dictée que le garde-fou a écartée (ton texte brut a été collé), une dictée sautée ou trop courte pour le modèle, ou dont le texte n’a pas bougé. Si le texte des dictées n’est pas gardé, on ne peut pas comparer : la dictée compte dès que le modèle a répondu. De la même façon, la case « Commandes vocales » ne garde que les commandes (leur étiquette « Commande vocale » prend la couleur de « Couleur en commande », dans Apparence de l’indicateur).

#### Combien de temps j’attends ?

L’Historique donne, pour chaque dictée, le temps de transcription, de mise au propre et le total depuis le relâchement de la touche. Le Journal garde une ligne par étape (jamais le texte).

Pour une vue d’ensemble : Mesures et essais, carte « Temps des dictées ». En haut, les moyennes de tes dernières dictées, étape par étape : transcription, mise au propre, total avec modèle, et total quand la mise au propre a été sautée (texte déjà propre ou dictée longue). Dessous, une ligne par dictée : nombre de mots, temps de parole, temps de chaque étape et décision prise. Après avoir changé de modèle ou de réglage, fais quelques dictées ordinaires et compare les moyennes.

#### Que montrent les cartes de l’Accueil ?

En haut, quatre chiffres : les mots dictés depuis le début, ceux d’aujourd’hui (comparés à hier à la même heure), ta vitesse moyenne et le temps gagné. Dessous, « Mots dictés par jour » montre les 14 derniers jours en barres, avec 🔥 le nombre de jours d’affilée où tu as dicté ; « Où je dicte » donne la part de tes mots dans chaque appli ; « Dernières dictées » rappelle les cinq dernières, et « Tout voir » ouvre l’Historique.

La poignée entre « Mots dictés par jour » et « Où je dicte » règle leur largeur : glisse-la, ou utilise les flèches gauche et droite ; un double-clic rend la largeur d’origine. Scriibe la retient d’un lancement à l’autre, comme celle des deux cartes du Dictionnaire. Quand la fenêtre est étroite, les deux cartes passent l’une sous l’autre.

#### Quel modèle a servi à mettre ma dictée au propre ?

L’Historique l’indique sous chaque dictée où le modèle a travaillé : « Modèle utilisé : … » (mise au propre, traduction, ou réponse écartée par le garde-fou, et aussi un échec du modèle). Rien n’est écrit pour une dictée courte, sautée ou sans mise au propre, puisque aucun modèle n’a été appelé. Les dictées faites avant cette fonction n’ont pas cette information.

#### Combien de temps ai-je gagné chaque jour ?

Le titre de chaque carte de l’Historique donne, à la suite du nombre de dictées et de mots, le temps gagné ce jour-là (par exemple « 12 dictées · 340 mots · 14 min gagnés »). Le calcul est celui de l’Accueil, dictée par dictée, à ta vitesse au clavier.

#### Comment est calculé le temps gagné de l’Accueil ?

Pour chaque dictée, Scriibe compare le temps passé à parler au temps qu’il t’aurait fallu pour taper le même texte, à ta vitesse au clavier (réglée à {{typingWPM}} mots par minute dans « Ma vitesse au clavier », pour tout l’historique, jours purgés compris : il n’en reste que les totaux du jour).

#### Quelle est ma vraie vitesse de frappe ?

Dans Mesures et essais, « Ma vitesse au clavier » : tu recopies un texte de quelques lignes, le chrono part à ta première lettre, les fautes passent en rouge, et l’essai s’arrête quand le texte est identique (ou avec « Terminer »). Le résultat est net (mots du texte × part de lettres justes ÷ minutes). Ne sont pas retenus : un essai sous 90 % de lettres justes, plus court que 12 s, plus long que 10 min ou au-delà de 200 mots/min. « Utiliser » reporte la moyenne des essais retenus dans ta vitesse au clavier ; le temps gagné est alors recalculé pour tout l’historique.

#### Le rapport, à quoi sert-il ?

Mesures et essais → « Rapport à me coller » → « Copier le rapport » met dans le presse-papiers l’état de l’installation, le dernier passage du banc et les dernières lignes du journal : c’est ce qu’il faut coller pour qu’on t’aide à comprendre un problème.

[→ Mesures et essais](tab:measures#bench-banc-de-dictee-les-17-phrases-de-scribe) [→ Rapport et journal](tab:measures#journal-rapport-a-me-coller)

## Problèmes fréquents {#problems}

#### Scriibe n’entend rien.

Le niveau du micro se voit dans le banc d’essai (Mesures et essais). {{if mac}}Sur Mac, vérifie « Microphone » dans Réglages Système → Confidentialité et sécurité : l’interrupteur de Scriibe doit être activé ; quitte ensuite Scriibe et relance-le.{{/if}}{{if linux}}Vérifie le volume d’entrée dans les réglages son du système.{{/if}}{{if windows}}Sous Windows, vérifie Paramètres → Confidentialité → Microphone : l’accès au micro doit être autorisé. Ton antivirus peut aussi demander son accord avant d’ouvrir le micro : autorise Scriibe dans sa fenêtre, puis réessaie.{{/if}} Vérifie aussi le micro choisi (Dicter → Micro).

#### Rien ne se colle, ou une phrase manque.

Regarde le journal (Mesures et essais, en bas de la page) : chaque dictée y laisse une ligne « collage: … signes envoyés à … ». Si la ligne dit « copié seulement », le texte est dans le presse-papiers : {{if mac}}⌘V{{/if}}{{if linux,windows}}Ctrl+V{{/if}} le colle. {{if mac}}Le plus souvent, c’est l’autorisation « Contrôle de l’appareil et accès aux données » (« Accessibilité » selon la version de macOS) qui manque, dans Réglages Système → Confidentialité et sécurité : active l’interrupteur de Scriibe, puis quitte Scriibe et relance-le.{{/if}}{{if linux}}Dans un terminal, c’est Ctrl+Maj+V qui colle.{{/if}}{{if windows}}Le collage est bloqué par Windows dans une fenêtre lancée en administrateur.{{/if}} Si la ligne dit que le texte a été envoyé mais que rien n’apparaît, l’appli n’a pas lu le presse-papiers : essaie dans {{if mac}}TextEdit{{/if}}{{if linux}}un éditeur de texte{{/if}}{{if windows}}le Bloc-notes{{/if}} pour voir si le problème vient de l’appli, et copie le rapport.

#### Ma touche ne fait rien.

Dicter → « Tester ma touche », puis maintiens la touche : si Scriibe ne passe pas en écoute, un autre programme la capte peut-être (outil de macros, logiciel du clavier). Choisis une autre touche ou une combinaison. {{if mac}}Sur Mac, vérifie surtout que Scriibe a l’autorisation « Surveillance de l’entrée » (Réglages Système → Confidentialité et sécurité), puis quitte Scriibe et relance-le : sans elle, le journal dit que macOS refuse la touche globale.{{/if}}{{if windows}}Si le journal parle d’un crochet clavier refusé, relance Scriibe.{{/if}}

#### La pastille reste bloquée en attente alors que j’ai relâché la touche.

Le plus souvent, il suffit d’appuyer de nouveau sur la touche de dictée, puis de la relâcher : la pastille se débloque. Si elle reste bloquée malgré cela, ouvre le journal (Mesures et essais, en bas de la page) pour voir la dernière étape notée, ou quitte Scriibe et relance-le.

#### Le début de ma phrase est perdu.

Avec un casque Bluetooth, le système bascule en mode « mains libres » à l’ouverture du micro (1 à 3 s) : attends que la pastille affiche « J’écoute… » avant de parler, ou mieux, choisis un micro filaire ou USB dans Dicter → Micro. Un micro de portable est souvent faible : le Banc d’essai montre son niveau.

#### La première phrase après une longue pause est lente.

Pour rendre de la mémoire, Whisper s’arrête après 10 minutes sans dictée et le modèle de mise au propre de llama.cpp après la durée réglée (« Garder le modèle chargé »). Ils reviennent à l’appui de la touche : Whisper en une seconde environ, le modèle local en 15 à 45 s sans carte graphique. Choisis « tant que Scriibe tourne » pour le garder chargé.

#### Il manque un programme ou un modèle.

Moteurs et modèles (cartes d’installation) : whisper-server, un modèle Whisper (pour commencer, ggml-small-q8_0.bin sur un PC sans carte graphique, ggml-base.bin plus léger et plus rapide mais avec plus d’erreurs ; un modèle déjà installé est gardé, rien n’est remplacé), et pour une mise au propre locale llama-server et un modèle GGUF. Chaque téléchargement montre sa taille et sa source avant de demander ton accord ; une connexion coupée reprend là où elle s’était arrêtée. Le plus simple : le bouton « Tout installer » de l’Accueil, qui pose tout ce qui manque après un seul accord (« Relancer l’assistant de premier lancement », dans Premiers pas, le rouvre).

#### Un message parle de Visual C++.

Sous Windows, les moteurs utilisent un composant gratuit de Microsoft, Visual C++, qui peut manquer ou être trop ancien : la dictée échoue alors au démarrage du moteur. Moteurs et modèles → « État de l’installation » le signale et donne le lien de Microsoft : télécharge le fichier, ouvre-le (Windows demande les droits d’administrateur), redémarre le PC, puis relance Scriibe.

#### Avec llama.cpp, la mise au propre ne démarre pas.

Il faut llama-server et un fichier modèle .gguf (Moteurs et modèles, cartes d’installation, qui disent ce qui manque). Si le journal du moteur parle de mémoire, essaie « Processeur seulement » dans Moteurs et modèles → Carte graphique : sur une carte de 2 Go, le modèle ne tient pas toujours.

#### Ma question a reçu une réponse au lieu d’être écrite.

Le garde-fou écarte la plupart de ces sorties : un mode qui reformule réessaie en Simple, sinon le texte est collé sans mise au propre. S’il en laisse passer une avec un mode personnel, ajoute à ce mode un exemple de question.

#### Whisper écrit « Mardi » ou « Vendredi » avec une majuscule.

En français les jours s’écrivent sans majuscule, mais Whisper les écrit parfois à l’anglaise. Ce n’est qu’une question de présentation : le sens ne change pas. Quand un modèle de mise au propre est actif, il corrige ce défaut ; sans lui (mode Littéral, mise au propre « Aucune »), la majuscule reste. Pour l’éviter, ajoute dans le Dictionnaire une correction automatique « mardi » → « mardi » (une par jour) : elle remplace toute écriture par la tienne, majuscule comprise. Attention, elle met aussi le jour en minuscule en début de phrase.

#### Un mot est toujours mal écrit.

Ajoute-le dans « Mes mots », ou une correction automatique (ce que Whisper entend → ce qu’il doit écrire). Un modèle Whisper plus gros entend mieux mais prend plus de temps : le Banc d’essai permet de le mesurer sur tes phrases.

#### La musique ou la vidéo ne s’arrête pas.

Vérifie que « Mettre en pause la musique ou la vidéo » est cochée (Dicter). Le journal dit ce que Scriibe voit : « rien ne joue » liste les applis audio et leur niveau, « pause demandée » dit à qui la commande est partie. Pendant un appel, rien n’est mis en pause, exprès.

#### La fenêtre est vide ou ne s’ouvre pas.

{{if mac}}Clique sur l’icône dans la barre des menus → « Ouvrir Scriibe ». Fermer la fenêtre ne quitte pas Scriibe : pour l’arrêter, « Quitter Scriibe ».{{/if}}{{if linux}}Cherche « Scriibe » dans la liste des applications, ou clique sur son icône en haut à droite → « Ouvrir Scriibe ». Fermer la fenêtre ne quitte pas Scriibe : pour l’arrêter, « Quitter Scriibe ».{{/if}}{{if windows}}Clic droit sur l’icône près de l’horloge → « Ouvrir Scriibe ». Si WebView2 manque, la même interface s’ouvre dans ton navigateur. Fermer la fenêtre ne quitte pas Scriibe : pour l’arrêter, « Quitter Scriibe ».{{/if}}

#### Comment mettre à jour ?

Données et système : « Chercher une nouvelle version » dit si une version plus récente que la tienne est publiée (version, date, source) ; aucun compte ni jeton n’est nécessaire. {{if mac}}« Installer et redémarrer » demande confirmation, télécharge la nouvelle version, remplace l’application Scriibe.app et la relance, en gardant l’ancienne à côté.{{/if}}{{if linux}}« Installer et redémarrer » demande confirmation, télécharge la nouvelle version, remplace le programme scriibe et relance Scriibe, en gardant l’ancien à côté (scriibe.old).{{/if}}{{if windows}}« Installer et redémarrer » demande confirmation, télécharge la nouvelle version, remplace scriibe.exe et relance Scriibe, en gardant l’ancien à côté (scriibe.exe.old).{{/if}} La recherche automatique (toutes les 6 heures) est décochée au départ. Sa partie « Comment ça marche ? » explique pas à pas la mise à jour et ce qui part sur Internet, c’est-à-dire rien de personnel.

#### Comment choisir une autre version, ou en remettre une d’avant la 0.14.0 ?

Dans Données et système → Version de Scriibe, « Choisir une version » liste les versions publiées que Scriibe peut vérifier (signées par l’auteur, depuis la 0.14.0) : plus récentes, la même ou plus anciennes. Pour une plus ancienne, Scriibe demande ce que tu veux faire de tes réglages : garder les actuels, ou reprendre ceux que tu avais en quittant cette version (proposé d’office quand cette version ne sait pas lire tes réglages actuels). Tes réglages actuels sont sauvegardés avant ; l’historique, le dictionnaire et les utilisateurs ne sont jamais touchés ; la version quittée n’est plus proposée toute seule. Une version d’avant la 0.14.0 n’a pas de signature : Scriibe ne l’installe pas. Pour en remettre une quand même : sauvegarde tes données, télécharge le fichier de ton système sur https://github.com/scarou/Scriibe/releases ({{if mac}}Scriibe-…-macos.zip{{/if}}{{if linux}}scriibe-linux-x64.zip{{/if}}{{if windows}}scriibe-windows-x64.zip{{/if}}), ferme Scriibe, {{if mac}}remplace Scriibe.app par celle du zip, là où elle est installée (le dossier Applications, ou celui de ton dossier personnel, ~/Applications){{/if}}{{if linux}}remplace scriibe par celui du zip (chmod +x scriibe), en gardant l’ancien à côté{{/if}}{{if windows}}remplace scriibe.exe par celui du zip, en gardant l’ancien à côté{{/if}}, puis relance Scriibe. Ces anciennes versions n’ont ni « Revenir », ni la surveillance du démarrage, ni la vérification des fichiers, et affichent sans pouvoir les changer les réglages récents ; ce qu’une version plus récente a ajouté à l’historique peut se perdre si elles le réécrivent : la sauvegarde le garde.

#### Comment revenir à la version précédente, ou réparer à la main ?

Après une mise à jour, l’ancienne version est gardée à côté de la nouvelle. Dans Données et système → Version de Scriibe, « Revenir à la version précédente » la remet en place (rien n’est téléchargé) et redémarre Scriibe. Si Scriibe ne démarre plus, ferme-le puis tape dans un terminal {{if mac}}/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir (Scriibe.app doit être dans Applications ; ailleurs, remplace le début par son chemin ; la relance se fait par « open », comme un double-clic){{/if}}{{if linux}}~/scriibe/scriibe revenir (ou le chemin où tu as mis scriibe){{/if}}{{if windows}}C:\scriibe\scriibe.exe revenir (ou le chemin du dossier où tu as mis scriibe.exe ; scriibe n’est pas dans le PATH){{/if}}. Si le programme a disparu (coupure de courant pendant une mise à jour) mais que l’ancien est encore à côté : {{if mac}}dans Applications, renomme Scriibe.app.old en Scriibe.app (retire « .old »), puis ouvre Scriibe. Scriibe.app.old est l’ancienne application, gardée telle quelle ; son nom finit par .old, donc macOS ne la prend pas pour une application et n’en fait pas une seconde Scriibe. Ne la lance pas et ne la supprime pas.{{/if}}{{if linux}}dans le dossier de Scriibe, mv scriibe.old scriibe, chmod +x scriibe, puis lance-le.{{/if}}{{if windows}}dans le dossier de Scriibe, renomme scriibe.exe.old en scriibe.exe, puis lance-le.{{/if}}

[→ Installation](tab:engines#install-etat-de-linstallation) [→ Rapport et journal](tab:measures#journal-rapport-a-me-coller) [→ Mise à jour](tab:data#update-version) [→ Comment ça marche ?](tab:data#update-guide)

## À propos {#about}

::: about
:::
