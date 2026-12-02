/**
 * Traduction anglaise des textes français que le programme (Rust) envoie à la page : noms et résumés des modes, messages, libellés.
 * Même forme que `en.ts`, mais la page ne les écrit pas elle-même : pas de contrôle d'orphelins (`i18n.test.ts` vérifie les `{valeurs}`).
 */
export const enServer: Record<string, string> = {
  'cette version n\'a pas de manifeste signé': 'this version has no signed manifest',
  'manifeste trop gros': 'manifest too big',
  'la signature du manifeste n\'est pas celle de l\'auteur': 'the manifest signature is not the author’s',
  'manifeste illisible ({why})': 'unreadable manifest ({why})',
  '{engine} {failed} n\'a pas démarré, retour à {previous}': '{engine} {failed} did not start, back to {previous}',
  'Au premier démarrage, les moteurs n\'ont pas pu être mis en service ({why}) : les moteurs actuels sont gardés, les boutons de programmes ci-dessous les installent à la main': 'At first start, the engines could not be put in service ({why}): the current engines are kept, the program buttons below install them by hand',
  '{engine} : aucune version précédente gardée': '{engine}: no previous version kept',
  '{engine} {previous} ne passe pas l\'essai ({why}) : pas de retour, {current} reste en service': '{engine} {previous} does not pass the trial ({why}): not going back, {current} stays in service',
  '{engine} a changé pendant l\'essai : pas de retour': '{engine} changed during the trial: not going back',
  'fichier plus gros qu\'annoncé (plus de {n} Mo) : téléchargement arrêté': 'file bigger than announced (more than {n} MB): download stopped',
  '{engine} s\'est arrêté au démarrage alors que le modèle est lisible : c\'est le moteur qui ne démarre pas (voir {file})': '{engine} stopped at startup although the model is readable: the engine itself does not start (see {file})',
  '{engine} s\'est arrêté au démarrage alors que le modèle est lisible : c\'est le moteur qui ne démarre pas': '{engine} stopped at startup although the model is readable: the engine itself does not start',
  '{engine} n\'a pas pu démarrer (modèle illisible ? voir {file})': '{engine} could not start (unreadable model? see {file})',
  '{engine} n\'a pas pu démarrer (modèle illisible ?)': '{engine} could not start (unreadable model?)',
  'ce manifeste n\'est pas celui de Scriibe': 'this manifest is not Scriibe’s',
  'le manifeste annonce la version {manifest}, la Release est {tag}': 'the manifest announces version {manifest}, the Release is {tag}',
  'pas de fichier pour ce système ({system}) dans le manifeste': 'no file for this system ({system}) in the manifest',
  'taille du fichier différente du manifeste ({got} octets au lieu de {expected})': 'file size differs from the manifest ({got} bytes instead of {expected})',
  'empreinte SHA-256 du fichier différente du manifeste': 'SHA-256 fingerprint of the file differs from the manifest',
  'version publiée, pas encore vérifiable ({why}) : rien n\'est installé': 'version published, not verifiable yet ({why}): nothing is installed',
  'cette version se met à jour à la main': 'this version must be updated by hand',
  'la nouvelle version n\'est pas signée par le certificat annoncé dans son manifeste': 'the new version is not signed by the certificate announced in its manifest',
  'la nouvelle version n\'est pas signée comme la version installée : macOS lui retirerait ses autorisations': 'the new version is not signed like the installed one: macOS would remove its permissions',
  'fichier plus gros qu\'annoncé : téléchargement arrêté': 'file bigger than announced: download stopped',
  'Scriibe est lancée depuis un dossier de développement (target/ ou dépôt git) : rien n\'est ajouté au démarrage': 'Scriibe is running from a development folder (target/ or git repository): nothing is added to startup',
  'Scriibe est lancée depuis une image disque, un volume externe ou un emplacement temporaire : copie-la dans le dossier Applications, puis relance-la': 'Scriibe is running from a disk image, an external volume or a temporary location: copy it to the Applications folder, then relaunch it',
  'La variable SCRIIBE_DATA est définie (essais) : elle déplace les données mais pas les moteurs ni les clés, la désinstallation est désactivée.': 'The SCRIIBE_DATA variable is set (trials): it moves the data but not the engines or keys, so uninstalling is disabled.',
  'Un dossier de Scriibe n\'a pas la structure attendue (réglages absents) : il est laissé en place.': 'A Scriibe folder does not have the expected structure (settings missing): it is left in place.',
  'Un dossier de Scriibe n\'a pas la structure attendue (moteurs absents) : il est laissé en place.': 'A Scriibe folder does not have the expected structure (engines missing): it is left in place.',
  'Scriibe est lancée depuis un dossier de développement (target/ ou dépôt git) : seules les données partent, le programme reste.': 'Scriibe is running from a development folder (target/ or git repository): only the data goes, the program stays.',
  'Le programme porte un autre nom que celui de Scriibe : il n\'est pas supprimé, à retirer à la main.': 'The program has a different name than Scriibe’s: it is not removed, remove it by hand.',
  'Le programme (ou son dossier) n\'est pas modifiable par ton compte : seules tes données partent.': 'The program (or its folder) cannot be changed by your account: only your data goes.',
  'Le programme de Scriibe n\'a pas été retrouvé : seules les données partent.': 'Scriibe’s program was not found: only the data goes.',
  'la désinstallation n\'a pas été confirmée': 'the uninstall was not confirmed',
  'fais d\'abord la sauvegarde : aucune sauvegarde relue avec succès n\'a été trouvée': 'make the backup first: no successfully read-back backup was found',
  'rien à désinstaller': 'nothing to uninstall',
  'Ce qui doit partir ({size}) est trop gros pour la Corbeille de ce disque : Windows le supprimerait définitivement. Coche « Garder mes modèles téléchargés », ou efface les modèles à la main, puis recommence.': 'What must go ({size}) is too big for this disk’s Recycle Bin: Windows would delete it permanently. Tick “Keep my downloaded models”, or delete the models by hand, then try again.',
  'désinstallation impossible': 'uninstall failed',
  'Le fichier {file} est illisible : Scriibe n\'y écrit plus rien tant qu\'il n\'est pas réparé ou supprimé.': 'The {file} file is unreadable: Scriibe no longer writes to it until it is repaired or deleted.',
  'Le fichier {file} vient d\'une version plus récente de Scriibe : Scriibe n\'y écrit rien pour ne pas l\'abîmer. Mets Scriibe à jour.': 'The {file} file comes from a newer version of Scriibe: Scriibe writes nothing to it so as not to damage it. Please update Scriibe.',
  'rien à exporter : coche une catégorie qui n\'est pas vide': 'nothing to export: tick a category that is not empty',
  'ce fichier ne contient pas de dictionnaire (autre type d\'export)': 'this file contains no dictionary (another type of export)',
  'ce fichier ne contient pas de dictionnaire': 'this file contains no dictionary',
  'un mot du fichier est mal formé': 'a word in the file is malformed',
  'un mot est trop long : 100 caractères au maximum': 'a word is too long: 100 characters at most',
  'une correction du fichier est mal formée': 'a correction in the file is malformed',
  'un texte de correction est trop long : {max} caractères au maximum': 'a correction text is too long: {max} characters at most',
  'le dictionnaire du fichier est mal formé': 'the dictionary in the file is malformed',
  'aucun mot ni correction dans ce fichier': 'no word or correction in this file',
  'rien à exporter : tu n\'as pas encore de commande à toi': 'nothing to export: you have no command of your own yet',
  'ce fichier ne contient pas de commandes (autre type d\'export)': 'this file contains no commands (another type of export)',
  'ce fichier ne contient pas de commandes': 'this file contains no commands',
  'aucune commande dans ce fichier': 'no command in this file',
  'trop de commandes dans ce fichier : 100 au maximum': 'too many commands in this file: 100 at most',
  'une commande du fichier est mal formée': 'a command in the file is malformed',
  'une commande a trop de phrases : 20 au maximum': 'a command has too many phrases: 20 at most',
  'un texte de commande est trop long : {max} caractères au maximum': 'a command text is too long: {max} characters at most',
  'trop de mots dans ce fichier : 500 au maximum': 'too many words in this file: 500 at most',
  'trop de corrections dans ce fichier : 500 au maximum': 'too many corrections in this file: 500 at most',
  'les mots de ce fichier sont trop longs en tout : 10 000 caractères au maximum': 'the words in this file are too long in total: 10,000 characters at most',
  'impossible d\'écrire le dictionnaire ({e})': 'cannot write the dictionary ({e})',
  'enregistrement impossible': 'saving failed',
  'restauration impossible': 'restore failed',
  'sauvegarde trop grosse : 64 Mo au maximum': 'backup too big: 64 MB at most',
  'ce fichier n\'est pas une sauvegarde complète (autre type d\'export)': 'this file is not a full backup (another type of export)',
  'cette sauvegarde est vide': 'this backup is empty',
  'cette sauvegarde ne contient pas de réglages': 'this backup contains no settings',
  'ces réglages viennent d\'une version plus récente de Scriibe : mets Scriibe à jour pour les lire': 'these settings come from a newer version of Scriibe: update Scriibe to read them',
  'les réglages de cette sauvegarde sont illisibles': 'the settings of this backup are unreadable',
  'le dictionnaire de cette sauvegarde est illisible': 'the dictionary of this backup is unreadable',
  'l\'historique de cette sauvegarde est illisible': 'the history of this backup is unreadable',
  'les totaux de cette sauvegarde sont illisibles': 'the totals of this backup are unreadable',
  'aucun réglage à sauvegarder dans le dossier de données': 'no settings to back up in the data folder',
  'cet emplacement est dans un dossier que la désinstallation supprime : choisis un autre dossier (Documents, par exemple)': 'this location is inside a folder that uninstalling removes: choose another folder (Documents, for example)',
  'aucune sauvegarde en attente : recommence la restauration': 'no backup waiting: start the restore again',
  'l\'aperçu n\'est plus à jour : recommence la restauration': 'the preview is out of date: start the restore again',
  'la sauvegarde écrite ne se relit pas ({e}) : elle a été effacée, rien n\'est supprimé': 'the saved backup cannot be read back ({e}): it was deleted, nothing is removed',
  'Scriibe n\'est pas lancée depuis Scriibe.app (programme compilé ?) : rien n\'est ajouté au démarrage': 'Scriibe is not running from Scriibe.app (a compiled program?): nothing is added to startup',
  'pas encore pris en charge sur ce système': 'not supported on this system yet',
  'l\'aperçu n\'est plus à jour : recommence l\'import': 'the preview is out of date: start the import again',
  'la boîte de choix de fichier n\'a pas pu s\'ouvrir': 'the file dialog could not be opened',
  'fichier trop gros : 1 Mo au maximum': 'file too big: 1 MB at most',
  'ce fichier n\'est pas un fichier JSON lisible': 'this file is not a readable JSON file',
  'ce n\'est pas un fichier d\'export de Scriibe': 'this is not a Scriibe export file',
  'ce fichier vient d\'une version plus récente de Scriibe : mets Scriibe à jour pour le lire': 'this file comes from a newer version of Scriibe: update Scriibe to read it',
  'ce fichier ne contient pas de modes (autre type d\'export)': 'this file contains no modes (another type of export)',
  'ce fichier ne contient pas de modes': 'this file contains no modes',
  'aucun mode dans ce fichier': 'no mode in this file',
  'trop de modes dans ce fichier : 50 au maximum': 'too many modes in this file: 50 at most',
  'un mode du fichier est mal formé': 'a mode in the file is malformed',
  'un exemple du fichier est mal formé': 'an example in the file is malformed',
  'le nom d\'un mode est trop long : 100 caractères au maximum': 'a mode name is too long: 100 characters at most',
  'un texte est trop long : 20 000 caractères au maximum': 'a text is too long: 20,000 characters at most',
  'un mode a un cran de fidélité inconnu': 'a mode has an unknown fidelity level',
  'un mode n\'a pas de cran de fidélité': 'a mode has no fidelity level',
  'un mode a trop d\'exemples : 50 au maximum': 'a mode has too many examples: 50 at most',
  'le fichier n\'a pas pu être lu': 'the file could not be read',
  'aucun fichier en attente : recommence l\'import': 'no file waiting: start the import again',
  'enregistrement impossible : l’emplacement choisi n’est pas accessible en écriture': 'saving failed: the chosen location cannot be written to',
  'mode inconnu': 'unknown mode',
  'aucun dossier d’enregistrement trouvé': 'no folder to save in was found',

  // Noms des modes (modes.rs)
  'Littéral': 'Literal',
  'Simple': 'Simple',
  'Soutenu': 'Formal',
  'Pro · Sophrologie et bien-être': 'Pro · Sophrology and wellbeing',
  'Pro · Informatique et IA': 'Pro · IT and AI',
  'Pro · Courrier administratif': 'Pro · Official letters',
  'Pro · Commercial': 'Pro · Sales',
  'Amusant (schtroumpf)': 'Playful (Smurf)',
  'Apaisé (CNV)': 'Calmed (NVC)',

  // Résumés des modes (modes.rs)
  'Aucune reformulation : signes dictés, dictionnaire et typographie seulement': 'No rephrasing: dictated signs, dictionary and typography only',
  'Retire les « euh », met la ponctuation, garde tes mots': 'Removes the “uh”s, adds punctuation, keeps your words',
  'Français soutenu, tournures familières reformulées': 'Formal French, colloquial phrasing reworded',
  'Ton posé et bienveillant, vocabulaire de la sophrologie': 'Calm, caring tone, sophrology vocabulary',
  'Précis et concis, termes techniques gardés en anglais': 'Precise and concise, technical terms kept in English',
  'Neutre et poli, destinataire vouvoyé': 'Neutral and polite, recipient addressed formally',
  'Engageant et clair, orienté client': 'Engaging and clear, customer-focused',
  'Pour les échanges tendus : réécrit en communication non violente (faits, ressenti, besoin, demande), sans accuser':
    'For tense exchanges: rewrites in nonviolent communication (facts, feeling, need, request), without blaming',
  'Pour rire : le texte mis au propre (Simple), puis passé en langage schtroumpf sur cet ordinateur':
    'Just for fun: the cleaned-up text (Simple), then turned into Smurf language on this computer',

  // Programmes et modèles à télécharger (downloads.rs)
  'Le programme de transcription (whisper.cpp), avec ses DLL.': 'The transcription program (whisper.cpp), with its DLLs.',
  'whisper-server (Linux)': 'whisper-server (Linux)',
  'Le programme de transcription (whisper.cpp), compilé pour Linux x86-64 par la CI de Scriibe (un seul fichier, processeur avec AVX2) et vérifié par le manifeste signé.':
    'The transcription program (whisper.cpp), built for Linux x86-64 by Scriibe’s CI (a single file, AVX2 processor) and checked by the signed manifest.',
  'llama-server (Linux, processeur)': 'llama-server (Linux, CPU)',
  'Le programme de mise au propre (llama.cpp), version processeur pour Linux x86-64 (fichier officiel de llama.cpp, remballé en zip par la CI de Scriibe) et vérifié par le manifeste signé.':
    'The cleanup program (llama.cpp), CPU version for Linux x86-64 (official llama.cpp file, repacked as a zip by Scriibe’s CI) and checked by the signed manifest.',
  'whisper-server (Mac)': 'whisper-server (Mac)',
  'Le programme de transcription (whisper.cpp), compilé pour Mac à puce Apple par la CI de Scriibe (carte graphique Metal intégrée au programme) et vérifié par le manifeste signé.':
    'The transcription program (whisper.cpp), built for Apple-silicon Macs by Scriibe’s CI (Metal graphics built into the program) and checked by the signed manifest.',
  'llama-server (Mac, Metal)': 'llama-server (Mac, Metal)',
  'Le programme de mise au propre (llama.cpp), version Metal pour Mac à puce Apple (fichier officiel de llama.cpp, remballé en zip par la CI de Scriibe) et vérifié par le manifeste signé.':
    'The cleanup program (llama.cpp), Metal version for Apple-silicon Macs (official llama.cpp file, repacked as a zip by Scriibe’s CI) and checked by the signed manifest.',
  'Modèle Whisper « base »': 'Whisper “base” model',
  'Le plus rapide ; quelques erreurs sur les mots courts.': 'The fastest; a few mistakes on short words.',
  'Modèle Whisper « small »': 'Whisper “small” model',
  'Plus précis, plus lent.': 'More accurate, slower.',
  'Modèle Whisper « large-v3-turbo » (quantifié)': 'Whisper “large-v3-turbo” model (quantized)',
  'Le plus précis ; pour une machine puissante (carte graphique, 12 Go de mémoire ou plus). Plus lourd et plus lent sur le processeur seul.': 'The most accurate; for a powerful machine (graphics card, 12 GB of memory or more). Heavier and slower on the processor alone.',
  'Il manque la clé du moteur en ligne (Deepgram) : enregistre-la dans Profil, ou choisis une chaîne Whisper sur cet ordinateur.': 'The online engine’s key (Deepgram) is missing: save it in Profile, or pick a Whisper chain on this computer.',
  'Il manque le moteur de transcription (whisper-server) : installe-le dans Moteurs et modèles.': 'The transcription engine (whisper-server) is missing: install it in Engines and models.',
  'Il manque un modèle de transcription : installe-en un dans Moteurs et modèles.': 'A transcription model is missing: install one in Engines and models.',
  'Il manque le moteur et un modèle de transcription : installe-les dans Moteurs et modèles.': 'The transcription engine and a model are missing: install them in Engines and models.',
  'llama-server (processeur)': 'llama-server (CPU)',
  'Le programme de mise au propre (llama.cpp), version processeur.': 'The cleanup program (llama.cpp), CPU version.',
  'llama-server (carte graphique Vulkan)': 'llama-server (Vulkan graphics card)',
  'Remplace la version processeur : la mise au propre tourne sur la carte graphique (à comparer aux temps du processeur). Pour revenir en arrière, retélécharger la version processeur.':
    'Replaces the CPU version: cleanup runs on the graphics card (compare with the CPU times). To go back, download the CPU version again.',
  'whisper-server (carte NVIDIA, CUDA — bêta)': 'whisper-server (NVIDIA card, CUDA — beta)',
  'Bêta, pour une carte NVIDIA : la transcription tourne sur la carte graphique (3,5 s de dictée en 1,7 s chez un testeur, contre 7 à 13 s sur le processeur). Téléchargement de ≈ 735 Mo, ≈ 1,3 Go sur le disque. Remplace la version processeur ; pour revenir en arrière, retélécharger la version processeur.':
    'Beta, for an NVIDIA card: transcription runs on the graphics card (3.5 s of dictation in 1.7 s for one tester, against 7 to 13 s on the CPU). ≈ 735 MB download, ≈ 1.3 GB on disk. Replaces the CPU version; to go back, download the CPU version again.',
  'Modèle de mise au propre « Qwen 2.5 0,5 B »': 'Cleanup model “Qwen 2.5 0.5 B”',
  'Très petit (≈ 400 Mo) : le plus rapide sur processeur, à essayer avant de juger sa qualité (Apache 2.0).':
    'Very small (≈ 400 MB): the fastest on CPU, try it before judging its quality (Apache 2.0).',
  'Modèle de mise au propre « Qwen 2.5 1,5 B »': 'Cleanup model “Qwen 2.5 1.5 B”',
  'Petit modèle d\'instructions (licence Apache 2.0), ≈ 1 Go.': 'Small instruction model (Apache 2.0 licence), ≈ 1 GB.',
  'Modèle de mise au propre « Qwen 2.5 3 B »': 'Cleanup model “Qwen 2.5 3 B”',
  'Deux fois plus gros, meilleur, plus lent.': 'Twice as big, better, slower.',

  // Remarques sur les fichiers Hugging Face (hub.rs)
  'modèle en plusieurs fichiers : pas encore pris en charge': 'model split across several files: not supported yet',
  'assistant de décodage (MTP) : à mettre à côté du modèle du même nom': 'decoding assistant (MTP): put it next to the model with the same name',
  'partie « vision » : inutile pour dicter': '“vision” part: not needed for dictation',

  // Chaînes de l'assistant (assistant.rs)
  'En dépannage : Whisper sur cet ordinateur + mise au propre OpenRouter (cloud)': 'As a fallback: Whisper on this computer + OpenRouter cleanup (cloud)',
  'Pour un ordinateur trop lent pour la mise au propre locale. La voix reste sur l\'ordinateur ; seul le texte transcrit part au cloud pour être mis au propre (service payant, clé nécessaire).':
    'For a computer too slow for local cleanup. Your voice stays on the computer; only the transcribed text goes to the cloud to be cleaned up (paid service, key needed).',
  '3,2 à 3,9 s après le relâchement (mesuré sur un portable à 4 cœurs sans carte graphique)':
    '3.2 to 3.9 s after release (measured on a 4-core laptop with no graphics card)',
  'Tout sur cet ordinateur, sans mise au propre': 'Everything on this computer, without cleanup',
  'Whisper seul : le texte est collé tel que transcrit (signes dictés, dictionnaire et typographie appliqués). Aucun compte ; ta voix et ton texte restent sur l\'ordinateur.':
    'Whisper alone: the text is pasted as transcribed (dictated signs, dictionary and typography applied). No account; your voice and text stay on the computer.',
  '2,3 à 3,1 s (mesuré sur un portable à 4 cœurs sans carte graphique)': '2.3 to 3.1 s (measured on a 4-core laptop with no graphics card)',
  'Tout sur cet ordinateur, avec un petit modèle de mise au propre': 'Everything on this computer, with a small cleanup model',
  'Whisper + Qwen 2.5 1,5 B (llama.cpp). Ta voix et ton texte restent sur l\'ordinateur, mais un petit modèle garde parfois les « euh » et peut changer un mot.':
    'Whisper + Qwen 2.5 1.5 B (llama.cpp). Your voice and text stay on the computer, but a small model sometimes keeps the “uh”s and may change a word.',
  '4 à 6 s (mesuré sur un portable à 4 cœurs sans carte graphique) ; 15 à 45 s pour la première dictée après une libération du modèle':
    '4 to 6 s (measured on a 4-core laptop with no graphics card); 15 to 45 s for the first dictation after the model has been released',
  'Tout sur cet ordinateur, avec un modèle de mise au propre plus gros': 'Everything on this computer, with a larger cleanup model',
  "Whisper « small » + Qwen 2.5 3 B sur le processeur (llama.cpp : sous Linux, la carte graphique n'est pas utilisée). Sans doute plus juste que le petit modèle, mais plus lent.":
    'Whisper "small" + Qwen 2.5 3 B on the processor (llama.cpp: on Linux, the graphics card is not used). Probably more accurate than the small model, but slower.',
  'Tout sur cet ordinateur, avec sa carte graphique': 'Everything on this computer, using its graphics card',
  'Whisper « small » + Qwen 2.5 3 B sur la carte graphique (llama.cpp). Sans doute plus rapide et plus juste que sur le processeur.':
    'Whisper “small” + Qwen 2.5 3 B on the graphics card (llama.cpp). Probably faster and more accurate than on the CPU.',
  'pas encore mesuré sur une carte de cette classe': 'not yet measured on a card of this class',

  // Niveau du micro (web/mod.rs)
  'muet': 'silent',
  'faible': 'weak',

  // Langues de traduction (translation.rs)
  'anglais': 'English',
  'espagnol': 'Spanish',
  'allemand': 'German',
  'italien': 'Italian',
  'portugais': 'Portuguese',

  // Messages de la pastille (controller.rs)
  'Cliquez d\'abord dans une autre application — texte copié': 'Click in another application first — text copied',
  'Moteur de transcription non installé → Moteurs et modèles': 'Transcription engine not installed → Engines and models',
  'Modèle de transcription absent → Moteurs et modèles': 'Transcription model missing → Engines and models',
  'Moteur et modèle de transcription non installés → Moteurs et modèles': 'Transcription engine and model not installed → Engines and models',
  'Moteur de mise au propre non installé → Moteurs et modèles': 'Cleanup engine not installed → Engines and models',
  'Modèle de mise au propre absent → Moteurs et modèles': 'Cleanup model missing → Engines and models',
  'Moteur et modèle de mise au propre non installés → Moteurs et modèles': 'Cleanup engine and model not installed → Engines and models',
  'Aucun son capté — vérifie le micro ({name})': 'No sound captured — check the microphone ({name})',
  'Rien entendu — micro faible : rapproche-toi': 'Nothing heard — weak microphone: move closer',
  'Rien entendu': 'Nothing heard',

  // Commandes vocales sur du texte sélectionné (controller.rs, prefill.rs)
  'Ajouter au dictionnaire — complète « Écrit »': 'Add to dictionary — fill in “Written”',
  'Sélection trop longue pour le dictionnaire (80 signes au plus, sur une seule ligne)':
    'Selection too long for the dictionary (80 characters at most, on a single line)',
  'Raccourci invalide dans les réglages (exemple : Mod+B)': 'Invalid shortcut in the settings (example: Mod+B)',
  'Raccourci non envoyé — {reason}': 'Shortcut not sent — {reason}',
  'autorisation Accessibilité manquante': 'Accessibility permission missing',
  'touche non prise en charge': 'key not supported',
  'macOS n\'a pas pu envoyer la touche': 'macOS could not send the key',
  'non pris en charge sur ce système': 'not supported on this system',
  'Rien à entourer (la sélection est vide)': 'Nothing to wrap (the selection is empty)',
  'Scriibe n\'a pas pu ouvrir sa fenêtre': 'Scriibe could not open its window',
  'Commande non faite : autorisation Accessibilité manquante — phrase collée comme du texte':
    'Command not done: Accessibility permission missing — phrase pasted as text',
  'Commande non faite : le presse-papiers contient autre chose que du texte — phrase collée comme du texte':
    'Command not done: the clipboard holds something other than text — phrase pasted as text',
  'Commande non faite : sélection illisible — phrase collée comme du texte': 'Command not done: selection unreadable — phrase pasted as text',
  'Copié, à coller avec Ctrl+V — {reason}': 'Copied, paste it with Ctrl+V — {reason}',
  'Copié, à coller avec ⌘V — {reason}': 'Copied, paste it with ⌘V — {reason}',
  'Collé — micro faible : rapproche-toi ou monte le volume d\'entrée': 'Pasted — weak microphone: move closer or raise the input volume',
  'Collé en {language} — micro faible : rapproche-toi ou monte le volume d\'entrée':
    'Pasted in {language} — weak microphone: move closer or raise the input volume',
  'Traduction écartée — collé en français': 'Translation rejected — pasted in French',
  'Collé en français, sans traduction ({reason})': 'Pasted in French, without translation ({reason})',
  'Collé sans mise au propre ({reason})': 'Pasted without cleanup ({reason})',
  'Reformulation écartée': 'Rewrite rejected',

  // Noms des touches (keys.rs)
  'Option droite': 'Right Option',
  'Option gauche': 'Left Option',
  'Commande droite (⌘)': 'Right Command (⌘)',
  'Commande gauche (⌘)': 'Left Command (⌘)',
  '⌘': '⌘',
  'Ctrl droit': 'Right Ctrl',
  'Ctrl gauche': 'Left Ctrl',
  'Alt gauche': 'Left Alt',
  'Maj gauche': 'Left Shift',
  'Maj droit': 'Right Shift',
  'Maj': 'Shift',
  'Windows gauche': 'Left Windows',
  'Windows droite': 'Right Windows',
  '< > (à gauche de W)': '< > (left of W)',
  'Verr. défil.': 'Scroll Lock',
  'Impr. écran': 'Print Screen',
  'Menu contextuel': 'Context menu',
  'Inser': 'Insert',
  'Début': 'Home',
  'Fin': 'End',
  'Page préc.': 'Page Up',
  'Page suiv.': 'Page Down',
  'Espace': 'Space',
  'Entrée': 'Enter',
  'AltGr (Alt droit)': 'AltGr (right Alt)',
  'une touche inconnue': 'an unknown key',
  'la touche de code {code}': 'the key with code {code}',
  'la touche {letter}': 'the {letter} key',

  // Refus d'une combinaison de touches (keys.rs)
  'trois touches au plus': 'three keys at most',
  'touche inconnue : {id}': 'unknown key: {id}',
  '{label} choisie deux fois': '{label} chosen twice',
  'une seule touche autre que Ctrl, Alt, Maj ou Windows dans la combinaison':
    'only one key other than Ctrl, Alt, Shift or Windows in the combination',
  'une seule touche autre que Ctrl, Maj, Option, ⌘ ou Fn dans la combinaison':
    'only one key other than Ctrl, Shift, Option, ⌘ or Fn in the combination',
  'la dictée utilise ⌘ : choisis une autre touche pour traduire': 'dictation uses ⌘: choose another key for translation',
  'la dictée utilise Maj : choisis une autre touche pour traduire': 'dictation uses Shift: choose another key for translation',
  '{label} sert déjà à dicter': '{label} is already used to dictate',
  'une seule touche pour traduire': 'only one key to translate',
  '{label} sert déjà à traduire': '{label} is already used to translate',
  'trois touches au plus pour les commandes': 'three keys at most for commands',
  "{label} ne peut pas lancer la dictée : elle sert à taper": '{label} cannot start the dictation: it is used for typing',
  "{label} ne peut pas servir de touche de dictée : elle sert à taper.": '{label} cannot be the dictation key: it is used for typing.',
  "{label} ne peut pas servir de touche de commande : elle n'est pas dans la liste.": '{label} cannot be the command key: it is not in the list.',
  "{label} ne peut pas servir de touche de traduction : elle n'est pas dans la liste.": '{label} cannot be the translation key: it is not in the list.',
  "ces touches servent déjà à dicter": 'these keys are already used to dictate',

  // Messages fixes de la pastille sous la touche de commande (jamais les mots dits)
  'Aucune sélection': 'No selection',
  'Sélection illisible': 'Selection unreadable',
  'Commande inconnue': 'Unknown command',
  'Commande non reconnue': 'Command not recognised',
  'Commande non faite': 'Command not done',
  'Commande désactivée': 'Command turned off',
  'commande inconnue': 'unknown command',
  'interrupteur illisible': 'switch unreadable',
  'Commande trop longue': 'Command too long',
  'Rien à chercher': 'Nothing to search for',
  'Site de recherche inconnu': 'Unknown search site',
  'Recherche non ouverte': 'Search not opened',
  "Ouverture de l'application": 'Opening the application',
  'Application introuvable': 'Application not found',
  'Application non ouverte': 'Application not opened',
  'Mail non ouvert': 'Mail not opened',
  'Recherche impossible': 'Search not possible',

  // Reformulation de la sélection (étape 4 du chantier 6)
  'Non disponible sous Linux': 'Not available on Linux',
  'Reformulation impossible : moteur hors de cet ordinateur, sans accord (Commandes vocales → Reformulation de la sélection)': 'Rewrite not possible: engine not on this computer, no consent (Voice commands → Rewriting the selection)',
  'Sélection trop longue pour la reformulation (3 000 signes au plus)': 'Selection too long to rewrite (3,000 characters at most)',
  'Rien à changer': 'Nothing to change',
  'Reformulation impossible : réponse du modèle écartée': 'Rewrite not possible: the model’s answer was rejected',
  'Reformulation impossible — {reason}': 'Rewrite not possible — {reason}',
  'Reformulation copiée : l\'application a changé, à coller avec ⌘V': 'Rewrite copied: the application changed, paste it with ⌘V',
  'Reformulation copiée : l\'application a changé, à coller avec Ctrl+V': 'Rewrite copied: the application changed, paste it with Ctrl+V',
  'Reformulation non collée : l\'application a changé': 'Rewrite not pasted: the application changed',
  'Reformulation impossible : l\'application a changé': 'Rewrite not possible: the application changed',
  'Reformulation copiée, à coller avec ⌘V — {reason}': 'Rewrite copied, paste it with ⌘V — {reason}',
  'Reformulation copiée, à coller avec Ctrl+V — {reason}': 'Rewrite copied, paste it with Ctrl+V — {reason}',
  'accord illisible': 'unreadable consent',

  // Extraits vocaux (étape 2 du chantier 6)
  'Extrait impossible': 'Snippet not possible',
  'Texte refusé': 'Text refused',
  'Extrait copié, à coller avec Ctrl+V — {reason}': 'Snippet copied, paste it with Ctrl+V — {reason}',
  'Extrait copié, à coller avec ⌘V — {reason}': 'Snippet copied, paste it with ⌘V — {reason}',
  'Le texte doit être non vide et ne pas dépasser 5 000 signes': 'The text must not be empty or longer than 5,000 characters',

  // Adresses des sites de recherche de la personne (refus, texte fixe)
  'Adresse refusée': 'Address refused',
  'L\'adresse doit commencer par https:// et ne pas dépasser 300 caractères': 'The address must start with https:// and be at most 300 characters long',
  'L\'adresse contient un caractère interdit (espace, guillemet, < > \\ ou accolade)': 'The address contains a forbidden character (space, quote, < > \\ or brace)',
  'L\'adresse doit contenir {q} une seule fois, là où va le texte cherché': 'The address must contain {q} exactly once, where the searched text goes',
  'Le nom du site doit être fixe : {q} ne peut pas être avant le premier /, ni de @ dans l\'adresse': 'The site name must be fixed: {q} cannot come before the first /, and there can be no @ in the address',

  // Banc de dictée français : catégories (bench_phrases.json)
  'Propre': 'Clean',
  'Propre, longue': 'Clean, long',
  'Question': 'Question',
  'Hésitations': 'Hesitations',
  'Hésitation en tête': 'Hesitation at the start',
  'Reprise': 'Self-correction',
  'Reprise d\'une traite': 'Self-correction in one go',
  'Reprise courte': 'Short self-correction',
  'Reprise courte d\'une traite': 'Short self-correction in one go',
  'Répétition': 'Repetition',
  'Signes dictés': 'Dictated signs',
  'Question à plat': 'Flat question',
  'Question sans inversion': 'Question without inversion',
  'Nombres': 'Numbers',
  'Oral familier': 'Casual speech',
  'Longue': 'Long',

  // Banc de dictée français : ce qu'on attend
  'Whisper la rend propre : sautée si l\'option est active.': 'Whisper returns it clean: skipped if the option is on.',
  'Propre aussi, plus longue : c\'est là que sauter le modèle fait gagner le plus.':
    'Clean too, and longer: this is where skipping the model saves the most.',
  'Lis-la comme une question : elle doit rester une question.': 'Read it as a question: it must stay a question.',
  'Dis les « euh » : s\'ils restent dans ce que Whisper a entendu, le modèle doit être appelé.':
    'Say the “uh”s: if they stay in what Whisper heard, the model has to be called.',
  '« Bon ben » demande le modèle.': '“Bon ben” needs the model.',
  'Le texte collé ne doit garder que onze heures.': 'The pasted text must keep only eleven o\'clock.',
  'Lis-la d\'une traite, sans pause : si elle est sautée et que « dix heures » reste, c\'est un saut à tort.':
    'Read it in one go, without a pause: if it is skipped and “dix heures” stays, that is a wrong skip.',
  'Le texte collé ne doit garder que mardi.': 'The pasted text must keep only Tuesday.',
  'D\'une traite : le texte collé ne doit garder que mardi.': 'In one go: the pasted text must keep only Tuesday.',
  'Le « je » répété doit disparaître.': 'The repeated “je” must disappear.',
  'Parenthèses et retour à la ligne attendus dans le texte collé.': 'Parentheses and a line break expected in the pasted text.',
  'Lis-la sans intonation : le « ? » doit apparaître.': 'Read it without intonation: the “?” must appear.',
  'Lis-la comme une question : si elle est sautée sans « ? », c\'est un saut à tort.':
    'Read it as a question: if it is skipped without a “?”, that is a wrong skip.',
  '« Claude Code » doit être écrit ainsi : s\'il ne l\'est pas, ajoute-le au dictionnaire (comme tes autres mots).':
    '“Claude Code” must be written like this: if it is not, add it to the dictionary (like your other words).',
  'Montant et date justes, en chiffres ou en lettres.': 'Amount and date right, in digits or in words.',
  'Ton familier : « le truc » doit rester. Le modèle retire « tu vois » (tic de langage) ; sautée, la phrase le garde.':
    'Casual tone: “le truc” must stay. The model removes “tu vois” (a verbal tic); when skipped, the phrase keeps it.',
  'Une vingtaine de secondes : regarde surtout le temps total.': 'About twenty seconds: look mostly at the total time.',

  // Contrôles du banc et de l'essai d'un mode
  'reste une question (« ? »)': 'stays a question (“?”)',
  'retour à la ligne': 'line break',
  'heure gardée': 'time kept',
  '« dîner ensemble » gardé': '“dîner ensemble” kept',
  'participants gardés': 'participants kept',
  '« prochaine séance » gardée': '“prochaine séance” kept',
  '« devis » gardé': '“devis” kept',
  '« euh » retirés': '“euh” removed',
  '« jeudi » gardé': '“jeudi” kept',
  '« bon ben » retiré': '“bon ben” removed',
  '« demain matin » gardé': '“demain matin” kept',
  'onze heures gardé': 'eleven o\'clock kept',
  'dix heures retiré': 'ten o\'clock removed',
  '« non pardon » retiré': '“non pardon” removed',
  'mardi gardé': 'Tuesday kept',
  'lundi retiré': 'Monday removed',
  '« je » répété retiré': 'repeated “je” removed',
  '« colis » gardé': '“colis” kept',
  'parenthèses': 'parentheses',
  'signes pas écrits en toutes lettres': 'signs not written out in words',
  '« Claude Code » écrit ainsi': '“Claude Code” written like this',
  '« skill » gardé': '“skill” kept',
  'montant juste': 'amount right',
  'date juste': 'date right',
  '« le truc » gardé': '“le truc” kept',
  '« pas le temps » gardé': '“pas le temps” kept',
  '« respiration abdominale » gardée': '“respiration abdominale” kept',
  '« lieu ressource » gardé': '“lieu ressource” kept',
  'cinq minutes gardées': 'five minutes kept',
  '« tu vois » retiré': '“tu vois” removed',
  '« annexes » gardées': '“annexes” kept',
  // Utilisateurs (étape 4c)
  'Un autre utilisateur porte déjà ce nom.':
    'Another user already has this name.',
  'Utilisateur introuvable.':
    'User not found.',
  'L\'utilisateur actif ne se supprime pas : passe d\'abord à un autre.':
    'The active user cannot be deleted: switch to another one first.',
  'Le fichier profile.json de cet utilisateur est illisible : Scriibe n\'y écrit rien.':
    'This user’s profile.json file is unreadable: Scriibe writes nothing to it.',
  'Impossible d\'écrire sur le disque ({e}).':
    'Could not write to the disk ({e}).',
  'L\'utilisateur actif a changé : la page se recharge.':
    'The active user has changed: the page is reloading.',
  'Le nom est vide.':
    'The name is empty.',
  'Le nom est trop long (40 caractères au plus).':
    'The name is too long (40 characters at most).',
  'Le nom contient un caractère interdit.':
    'The name contains a forbidden character.',
  'Impossible de lire la liste des utilisateurs ({e}).':
    'Could not read the list of users ({e}).',
  'confirmation manquante':
    'confirmation missing',
  'Une dictée est en cours : attends qu\'elle soit finie pour changer d\'utilisateur.':
    'A dictation is in progress: wait until it is finished before switching user.',
  // Export et import d'un utilisateur (étape 5)
  'langue dictée':
    'dictation language',
  'langue de traduction':
    'translation language',
  'genre':
    'gender',
  'mode choisi':
    'chosen mode',
  'fidélité du mode Simple':
    'fidelity of the Simple mode',
  'puce des listes':
    'list bullet',
  'commandes vocales (interrupteur)':
    'voice commands (switch)',
  'phrases des commandes vocales':
    'voice command phrases',
  'modes masqués du menu':
    'modes hidden from the menu',
  'réglage':
    'setting',
  'ce fichier ne contient pas d\'utilisateur (autre type d\'export)':
    'this file contains no user (another type of export)',
  'ce fichier ne contient pas d\'utilisateur':
    'this file contains no user',
  'aucun contenu dans ce fichier':
    'no content in this file',
  'un nom du fichier est trop long':
    'a name in the file is too long',
  'un nom du fichier est trop long : 40 caractères au maximum':
    'a name in the file is too long: 40 characters at most',
  'le fichier est mal formé (un nom n\'est pas un texte)':
    'the file is malformed (a name is not text)',
  'les phrases des commandes vocales du fichier sont mal formées':
    'the voice command phrases in the file are malformed',
  'trop de commandes vocales dans ce fichier : 100 au maximum par langue':
    'too many voice commands in this file: 100 at most per language',
  'une commande vocale a trop de phrases : 20 au maximum':
    'a voice command has too many phrases: 20 at most',
  'une phrase de commande vocale est trop longue : {max} caractères au maximum':
    'a voice command phrase is too long: {max} characters at most',
  'la liste des modes masqués du fichier est mal formée':
    'the list of hidden modes in the file is malformed',
  'trop d\'éléments dans la liste des modes masqués du fichier : 100 au maximum':
    'too many items in the list of hidden modes in the file: 100 at most',
  'la liste des modes du fichier est mal formée':
    'the list of modes in the file is malformed',
  'les consignes modifiées du fichier sont mal formées':
    'the edited instructions in the file are malformed',
  'trop de consignes modifiées dans ce fichier : 100 au maximum':
    'too many edited instructions in this file: 100 at most',
  'une consigne modifiée est trop longue : 20 000 caractères au maximum':
    'an edited instruction is too long: 20,000 characters at most',
  'la liste des commandes du fichier est mal formée':
    'the list of commands in the file is malformed',
  'rien à importer : coche au moins une catégorie':
    'nothing to import: tick at least one category',
  'tape un nom de dépôt (propriétaire/nom), une adresse Hugging Face ou des mots à chercher':
    'type a repository name (owner/name), a Hugging Face address or words to search for',
  'rien à exporter : le dictionnaire est vide': 'nothing to export: the dictionary is empty',
  'aucun fichier en attente : recommence': 'no file waiting: start again',
  'l\'aperçu n\'est plus à jour : recommence': 'the preview is out of date: start again',
  'ce fichier n\'est pas un CSV du dictionnaire (colonnes : Catégorie, Entendu, Écrit)':
    'this file is not a dictionary CSV (columns: Category, Heard, Written)',
  'l\'en-tête doit contenir les colonnes Catégorie, Entendu et Écrit': 'the header must contain the columns Category (Catégorie), Heard (Entendu) and Written (Écrit)',
  'le fichier est vide': 'the file is empty',
  'ligne {n} : un mot sans texte': 'line {n}: a word with no text',
  'ligne {n} : une correction a besoin d\'un « Entendu » et d\'un « Écrit »': 'line {n}: a correction needs a “Heard” and a “Written”',
  'ligne {n} : la catégorie doit être « mot » ou « correction »': 'line {n}: the category must be “mot” (word) or “correction”',
  'moteurs de la version {version} : {why} ; rien n\'est échangé': 'engines of version {version}: {why}; nothing is swapped',
  'dictée en cours : réessaie quand elle est finie': 'dictation in progress: try again when it is over',
  'Mise au propre lente ({n} s). Pour les longues dictées : Style d’écriture → « Sauter la mise au propre au-delà de », ou le mode Littéral.':
    'Slow cleanup ({n} s). For long dictations: Writing style → “Skip cleanup beyond”, or Literal mode.',

  // Corriger aussi le mot d'origine (controller.rs `correct_origin`, prefill)
  'Texte d\'origine non corrigé — {reason}': 'Original text not fixed — {reason}',
  'une dictée est en cours': 'a dictation is in progress',
  'rien à écrire à la place du mot': 'nothing to write in place of the word',
  'retour à l\'application d\'origine impossible': 'could not go back to the original application',
  'l\'application d\'origine n\'est plus au premier plan': 'the original application is no longer in front',
  'la sélection a changé': 'the selection has changed',
  'la sélection n\'est plus là': 'the selection is gone',
  'sélection illisible': 'selection unreadable',
  'le collage a échoué, le mot corrigé est dans le presse-papiers': 'pasting failed, the fixed word is in the clipboard',
  'la demande a expiré': 'the request has expired',
};
