# Cadrage — Dictées longues plus rapides (ROADMAP n°42 a, b, c)

> Découpage : `~/Library/Mobile Documents/com~apple~CloudDocs/IA-OS/1 - Projets/scriibe/decoupages/decoupage-2026-12-02-retour-beta-espagnol.md`, tâche 9. Cadrage sans code (02/12/2026). Code : tâche 10 (⚙ Sonnet · Élevé).

## Contexte

Retour du bêta-testeur (01/12, Windows 11, GTX 1650 4 Go, Whisper `large-v3-turbo-q5_0`, Qwen 2.5 3B sur processeur) :

- 39 s de parole → 8,1 s de transcription + 10,9 s de mise au propre = 19 s d'attente ;
- le serveur des prises longues (> 9 s) ne démarre qu'à la première longue : 51 s pour 19 s de parole en CUDA, puis ≈ 2,6 s ;
- deux serveurs Whisper chargent chacun le modèle, ≈ 860 Mo chacun sur une carte de 4 Go partagée avec la CAO.

La partie « llama.cpp Vulkan » du n°42 est faite (tâche 4, 0.17.0) : elle devrait déjà réduire les 10,9 s, non mesuré chez le testeur.

## Constat

### Scribe (lecture seule, `scarou/scribe` 0951ad7)

- **Un seul `whisper-server`** (`WhisperServer.swift:113`), sans `-ac` : contexte de 30 s pour toutes les prises.
- **Démarrage à l'appui** (`DictationController.warmUp`, l. 170) : `ensureRunning` lance le serveur et charge le modèle pendant qu'on parle ; **aucune inférence à blanc**. Libéré au repos (`whisperIdleMinutes`).
- **Pas de saut de la mise au propre selon la durée** : seulement « Sauter si déjà propre » (`Services.swift:732`, Simple, plus de 3 mots, texte jugé propre) et les dictées de 3 mots ou moins en Simple.
- **Pas de conseil du mode Littéral**, pas de transcription par morceaux.

### Scriibe (`main` 88097a8)

- **Deux serveurs** (`crates/engines/src/whisper.rs`, écart du 31/10 dans `docs/ECARTS.md`) : court (port 8177, `-ac 512` ≈ 10,2 s de son) pour les prises de 9 s ou moins, normal (port 8178) pour les autres. Le préchauffage (`Controller::preload` au lancement, `warm_up_transcription` à l'appui) ne démarre **que le court** : le normal démarre au milieu de la première dictée longue, d'où les 51 s.
- **Reprise d'une prise courte qui boucle** (écart du 01/11) : refaite sur le serveur normal.
- **Étape de mise au propre** : `controller.rs`, autour de `cleaner::skips_cleanup` (l. 1396) ; issue `Cleanup::Skipped` déjà connue de l'historique et de la carte des temps (Mesures).

### `whisper-server` b5907 (source lue, mesure faite)

- Le champ multipart **`audio_ctx`** se règle **à chaque requête** (`examples/server/server.cpp` l. 515) ; les paramètres sont remis aux valeurs de lancement à chaque requête (l. 846) ; les requêtes passent une à une (verrou, l. 833). `-ac` au lancement n'est que la valeur par défaut de ce champ (seul usage : `wparams.audio_ctx`, l. 949).
- **Mesuré le 02/12 sur le Mac de l'auteur** (processeur forcé `-ng`, `small`, 4 fils, phrases lues par `say`, 3 passages) : prise de 5,7 s → serveur `-ac 512` 0,33 à 0,45 s ; serveur sans `-ac` + champ `audio_ctx=512` 0,32 à 0,37 s, **même texte** ; plein contexte 0,83 s. Prise de 21,2 s sans le champ juste après : texte complet en 1,41 s (aucun reste du 512) ; la même sur le serveur `-ac 512` : texte abîmé en 9,69 s (la marge de 9 s reste nécessaire).

## Décisions

### D1 — Un seul serveur Whisper, contexte réglé à chaque requête (n°42 c)

**Décision** : un seul `whisper-server` (port 8178, sans `-ac`). Une prise de 9 s ou moins (`SHORT_MAX_SECONDS`, inchangé) porte le champ `audio_ctx=512` (`SHORT_AUDIO_CTX`) ; une prise plus longue, ou de durée illisible, ne le porte pas. La reprise d'une prise courte qui boucle (ou suite de chiffres sur 2 s ou moins) se refait **sur le même serveur, sans le champ**. Le port 8177 et `short_variant` disparaissent.

**Raisons** : même vitesse et même texte que le serveur court (mesure ci-dessus) ; une seule copie du modèle (≈ 860 Mo de mémoire vidéo rendus chez le testeur, autant de mémoire vive sur processeur) ; plus de second démarrage à froid, donc les 51 s disparaissent à la source ; code plus simple (un `EngineServer`, un crochet, une libération au repos). On se rapproche de Scribe (un serveur) en gardant le gain du contexte réduit.

**Limite** : un `whisper-server` du système plus ancien qui ignorerait le champ transcrit en plein contexte : texte juste, plus lent (comme Scribe). Rien à détecter.

**Tests attendus (FakeWorld)** :
- une prise de 5 s et une de 20 s vont au **même** port, **un seul** processus lancé ;
- la requête de 5 s porte `audio_ctx=512`, celle de 20 s et celle d'un WAV illisible ne le portent pas ;
- prise courte qui boucle (`repeats_itself`) → seconde requête sur le même port, sans `audio_ctx` ; si elle échoue, la première réponse est gardée (comportement actuel) ;
- arguments de lancement sans `-ac` ; la libération au repos et le crochet de démarrage portent sur l'unique serveur ;
- les tests existants qui citent `SHORT_PORT` ou deux serveurs sont réécrits, leurs identifiants de cas conservés.

### D2 — Inférence à blanc après chaque démarrage, en préchauffage seulement (n°42 b)

**Décision** : avec D1, plus de serveur long à préchauffer. Reste le coût de la **première inférence** après le chargement (initialisation CUDA ou Metal, tampons de calcul) : quand le préchauffage (`preload` au lancement, `warm_up_transcription` à l'appui) **vient de démarrer** le serveur, il envoie aussitôt une requête d'**1 s de silence** (WAV 16 kHz, `audio_ctx=512`, sans `prompt`), **sortie jetée**. Le journal ne note que la durée (« préchauffage: Whisper, inférence à blanc N s »), jamais le texte rendu (Whisper invente souvent une phrase sur du silence). Pas d'inférence à blanc quand le serveur tournait déjà, ni quand c'est la dictée elle-même qui le démarre (elle paierait deux inférences au lieu d'une).

**Raisons** : l'appui précède le relâchement d'au moins une seconde de parole ; la requête de la dictée attend au pire la fin de l'inférence à blanc (verrou du serveur), dont le coût d'initialisation aurait de toute façon été payé par la dictée. Un `audio_ctx` court rend l'inférence à blanc peu coûteuse sur processeur. Scribe ne le fait pas (Metal s'initialise vite sur Mac).

**Tests attendus (FakeWorld)** :
- `preload` : démarrage puis **une** requête `/inference` de 1 s de silence avec `audio_ctx=512` ; rien dans l'historique ; le journal a la ligne de durée et aucun texte ;
- appui alors que le serveur tourne : aucune requête à blanc ;
- appui après libération au repos : redémarrage puis une requête à blanc ;
- dictée qui démarre elle-même le serveur (préchauffage absent ou échoué) : une seule requête, celle de la dictée ;
- inférence à blanc en échec : ligne au journal, la dictée suivante marche.

**À faire mesurer par le testeur (message 0.18.0, tâche 17)** : durée de la première dictée après le lancement, et de la première longue, lues au journal.

### D3 — Sauter la mise au propre au-delà d'une durée : réglage, désactivé par défaut (n°42 a)

**Décision** : réglage « Sauter la mise au propre au-delà de » (`cleanupMaxSeconds`, entier, 0 = jamais), choix **Jamais** (défaut), 20 s, 30 s, 45 s, 60 s de prise (durée du WAV). Au-delà, le modèle n'est pas appelé : le texte suit le chemin du mode Littéral (dictionnaire, signes dictés, typographie), quel que soit le mode. **Jamais pour la traduction** (Maj : le texte resterait en français) ni pour la touche de commande (déjà sans mise au propre). Historique : nouvelle issue `long` (« Sautée (dictée longue) »), temps « sautée (prise de N s) » au journal ; la carte des temps (Mesures) la compte avec les sautées. Placé à côté de « Sauter si déjà propre ». Règle pure dans `crates/core/src/cleaner.rs` (à côté de `skips_cleanup`).

**Raisons** : c'est sur une longue dictée que la mise au propre retire le plus de « euh » et de reprises ; elle est rapide sur Mac, en ligne, et devrait l'être avec Vulkan (0.17.0). La couper d'office ferait perdre ce travail à tous pour un cas (modèle sur processeur lent). Réglable pour qui préfère attendre moins. Valeur en secondes de prise, pas de temps de modèle estimé : simple à comprendre et à tester. Écart avec Scribe (rien de tel).

**Tests attendus** :
- règle pure : seuil 30 s → prise de 35 s sautée, de 25 s non ; seuil 0 → jamais ; traduction → jamais sautée ;
- `controller` : prise de 35 s avec seuil 30 s → aucun appel au modèle, issue `long`, texte passé au dictionnaire et aux signes ; traduction de 35 s → traduite ;
- réglages : lecture d'un fichier sans la clé → 0 ; valeur hors liste ramenée au choix le plus proche (comme `whisperIdleMinutes`) ; aller-retour ;
- interface : choix affichés, `i18n.test.ts` vert, Aide FR/EN.

### D4 — Conseil : une fois par lancement, à la pastille, après une mise au propre lente (n°42 a)

**Décision** : quand une mise au propre par le modèle a pris **8 s ou plus**, que le réglage D3 est sur Jamais et que la dictée n'est pas une traduction, la pastille montre **une fois par lancement** : « Mise au propre lente ({n} s). Pour les longues dictées : Réglages → « Sauter la mise au propre au-delà de », ou le mode Littéral. » (texte venu de Rust, traduit par `en-server.ts`). L'Aide FR/EN gagne une rubrique « Dictées longues » : mode Littéral, réglage D3, Vulkan (llama.cpp) et CUDA bêta (whisper.cpp).

**Raisons** : 8 s est clairement anormal (Scribe sur Mac : 0,3 à 0,6 s d'après son README ; testeur : 10,9 s sur processeur) ; la pastille est vue au bon moment par une personne qui ne lit ni le journal ni Mesures ; une fois par lancement ne harcèle pas. Pas dans l'assistant : la lenteur ne se connaît qu'à l'usage. Écart avec Scribe.

**Tests attendus** :
- mise au propre de 9 s (horloge simulée) → conseil ; seconde de 9 s → plus de conseil jusqu'au prochain lancement ;
- 7 s → rien ; seuil D3 réglé → rien ; traduction lente → rien ; un autre message de la pastille (échec, garde-fou) passe devant ;
- traduction anglaise du texte présente.

### D5 — Transcription par morceaux pendant qu'on parle : ROADMAP « Plus tard »

**Décision** : pas maintenant ; ligne ajoutée à « Plus tard, sans date ».

**Raisons** : Scribe ne le fait pas ; il faudrait couper aux silences (détection de voix), recoller les morceaux sans perdre de mots ni la ponctuation, garder « Mes mots » et les signes dictés à cheval sur deux morceaux, et le contexte court boucle déjà parfois (écart du 01/11) ; la mise au propre attend de toute façon la fin, et c'est elle qui coûtait le plus chez le testeur (10,9 s). D1, D2, CUDA et Vulkan agissent d'abord sur les mêmes 19 s. **À rouvrir** si, après 0.18.0, le journal montre encore plus de 5 s de transcription sur les longues dictées avec CUDA ou Metal.

## Écarts avec Scribe

Notés dans `docs/ECARTS.md` (02/12) : D1 (remplace l'écart « deux serveurs » du 31/10 et précise celui du 01/11), D2, D3, D4. D5 : aucun (rien n'est fait).

## Hors de ce cadrage

- Mémoire vidéo de llama.cpp Vulkan à côté de Whisper CUDA sur 4 Go : non mesurée ; à demander au testeur avec D2.
- Choix du moteur de dictée (`docs/CADRAGE_MOTEURS_DICTEE.md`) : D1 ne change pas l'aiguillage `Transcriber::transcribe`, seulement l'intérieur de `Whisper`.
