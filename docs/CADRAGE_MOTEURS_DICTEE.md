# Cadrage — Choix du moteur de dictée (STT)

> Découpage : `~/Library/Mobile Documents/com~apple~CloudDocs/IA-OS/1 - Projets/scriibe/decoupages/decoupage-2026-11-29-moteurs-dictee.md`. Cadrage sans code.

## Contexte

Demande de l'auteur (29/11/2026) : pouvoir **choisir le moteur de transcription** dans l'interface, comme on choisit le moteur de mise au propre. Lignes du carnet : moteurs alternatifs (03/11), Qwen3-ASR, Parakeet, Canary, Cohere (23/11), Apple Speech Analyzer (16/11). Liées : moteurs gérés (ROADMAP n°23, lot 3), dossier de modèles partagé (n°6), « Modèles recommandés » (n°11). Remplace « Plus tard » n°3. Contraintes traitées : « Mes mots » qui ressortent, phrases inventées sur silence, épellation. Version de départ : 0.13.1.

## Constat

### 1. Appel de whisper.cpp

- **Processus, pas bibliothèque** : `crates/engines/src/whisper.rs`, `WhisperLauncher::args` lance `whisper-server -m <modèle> --host 127.0.0.1 --port <p> -l auto -t <fils>` (+ `-ac 512` pour le serveur court). Démarrage, arrêt, repos (« Libérer Whisper au repos ») et attente du port sont communs, dans `server.rs` (`EngineServer<L: Launcher>`).
- **Deux serveurs** : `Whisper::new` crée le court (`short_variant`, port `SHORT_PORT` 8177, `SHORT_AUDIO_CTX` 512, prises de `SHORT_MAX_SECONDS` 9 s ou moins) et le normal (`PORT` 8178). `Whisper::server_for` choisit d'après `wav_seconds`.
- **Requête** : `Whisper::transcribe_on` envoie un `POST /inference` multipart (`multipart_body`) : `file` (WAV), `response_format=json`, `temperature=0.0`, `language`, `prompt` (si le dictionnaire n'est pas vide). Réponse `json["text"]`, nettoyée par `clean` (retire `[Musique]`, `[BLANK_AUDIO]`…) puis `strip_prompt_echo`.
- **Langue** : par requête (`-l auto` n'est qu'un défaut au lancement) : `DictationLanguage::Multi` → `auto`, sinon `language.raw()`.
- **Prompt initial** : uniquement les mots de « Mes mots » joints par « , » ; aucune phrase d'amorce.
- **Reprise** : `Whisper::transcribe` refait la prise sur le serveur normal si le court boucle (`repeats_itself`) ou ne rend qu'une suite de chiffres sur 2 s ou moins (`is_number_run`).
- **Aiguillage** : `Transcriber::transcribe` (`services.rs`) selon `settings.transcription_engine` (`Whisper` | `Deepgram`, `core/settings.rs`) ; modèle par `whisper::resolved_model(whisper_model_path, détectés)`.

### 2. « Mes mots » vers Whisper, et pourquoi ils ressortent

- Chemin : `pipeline/controller.rs`, `process` → `deps.config.dictionary().words` → `Transcriber::transcribe` → `multipart_body`, champ `prompt` = « mot1, mot2, mot3… ». Aucun tri, aucune limite de nombre, aucune sélection par pertinence. Deepgram reçoit les mêmes mots en `keyterms` (`deepgram::url`). Les mêmes mots servent aussi à la mise au propre (`Cleaner::cleanup`) et à `dictionary::apply_for` (remet l'orthographe exacte).
- **Hypothèse (argumentée par le code, non mesurée)** : le `prompt` de whisper.cpp est le texte « précédent » que le décodeur croit déjà transcrit ; une liste de mots séparés par des virgules ressemble à une phrase en cours et, sur une prise courte, hésitante ou presque muette, le décodeur la continue ou la recopie. Aggravants : `temperature=0.0` (pas de repli), serveur court à contexte audio réduit (`-ac 512`, moins d'audio pour s'ancrer), liste longue et non filtrée, prompt renvoyé à chaque requête.
- **Rustine existante** : `strip_prompt_echo` retire une suite d'au moins 3 mots de la liste, dans l'ordre et séparés par des virgules (carnet du 24/11, ROADMAP n°26) ; elle ne voit ni un mot isolé, ni deux, ni un ordre différent. Aucun taux d'écho n'est mesuré dans le code.

### 3. Filtre des phrases inventées (silence)

Trois barrières, dans l'ordre :
1. **Micro muet** : `MicLevel::assess` (`core/microphone.rs`, `SILENT_BELOW` 0,004 de RMS de la fenêtre la plus forte), appelé dans `controller.rs` à l'arrêt de l'enregistrement : sous le seuil, rien n'est envoyé (« Aucun son capté »). Indépendant du moteur.
2. **Phrases connues** : `known_hallucination` (`core/text.rs`) : 8 phrases exactes (« thank you for watching », « sous-titrage st' 501 », « musique »…) après retrait de la ponctuation et de la casse, et 3 fragments (« amara.org », « sous-titres réalisés par »…) seulement sur un texte de 8 mots ou moins. Appliquée dans `controller.rs::process` **seulement si le moteur est Whisper** ; texte vide ou reconnu : « Rien entendu » (« micro faible » si `MicLevel::Weak`), sans collage.
3. **Boucles et chiffres** : `repeats_itself`, `is_number_run` (voir 1), seulement sur le serveur court.

Limite : liste fermée (français, anglais), à compléter à la main ; une phrase inventée inédite passe.

### 4. Dossier des modèles et « Modèles recommandés »

- **Dossier** : `app::models_folder(data)` = `<données>/models` ; `platform::storage::data_folder` : `%APPDATA%\Scriibe` (Windows), `~/Library/Application Support/Scriibe` (macOS), `$XDG_DATA_HOME/scriibe` ou `~/.local/share/scriibe` (Linux), surchargé par `SCRIIBE_DATA`. Détection : `app::detect_whisper_models` (fichiers `ggml-*.bin`, `whisper::is_whisper_model`, `whisper::distinct`, tri `whisper::score` : turbo > large > medium) ; côté llama, `llama::detect_models`. Modèle rangé ailleurs : réglage `whisperModelPath` et « Choisir un fichier… » (`api/pick-file`).
- **Rust, offres** : `cli/src/web/downloads.rs`, `ITEMS: [Item; 10]` (`id`, `label`, `detail`, `kind` = `program` | `whisper` | `llama`). Côté Whisper : `whisper-server` (Release de `ggml-org/whisper.cpp` pour Windows, CI de Scriibe pour Linux, Homebrew sur Mac) et deux modèles seulement, `whisper-base` et `whisper-small` (`ggerganov/whisper.cpp`, `hub_file`). `offered(id)` filtre par système. Aucun turbo ni large d'office (recherche Hugging Face).
- **Routes** (`web/mod.rs`) : `GET api/downloads` (`downloads_state`), `POST api/downloads/resolve` (nom, taille réelle, source, destination), `POST api/downloads/start` (confirmé), `GET api/models` (`models_state`), `POST api/models/delete`, `POST api/hub/look` (`hub.rs`).
- **UI** : `ui/src/tabs/Install.svelte`, carte « Modèles recommandés » (`items.filter(kind !== 'program')`, snippet `offer` : « Voir la taille et la source » → confirmation → barre de progression, relecture toutes les 1,5 s), puis `HubSearch.svelte` (autres modèles) et `InstalledModels.svelte` (liste, suppression, modèle « utilisé »). La page `EnginesPage.svelte` = « Moteurs » (`Settings section="engines"`) puis « Modèles » (`Install`).

### 5. Carte du moteur de mise au propre (modèle à copier)

- **UI** : `ui/src/tabs/Settings.svelte`, `<Card id="moteurs">` « Transcription et mise au propre ». Sélecteur `cleanupEngine` (`none`, `llamaCpp`, `lmStudio`, `ollama`, `openRouter`), puis selon le choix : modèle GGUF (`llamaCppModel`, liste `status.llama.models`), modèle d'un serveur local (`localEngine` dérivé, `refreshLocal` → `POST api/local-models`, adresse `lmStudioURL`/`ollamaURL`), champ OpenRouter, carte graphique (`llamaDevice`, `api/llama/devices`), « garder le modèle chargé » (`llamaIdleMinutes`). Résumé « Ce qui tourne quand tu dictes » en tête. Le bloc de transcription est déjà dans la même carte, écrit en dur : sélecteur `transcriptionEngine`, `whisperModelPath`, `whisperIdleMinutes`, ou `transcriptionModel` (Deepgram).
- **État et réglages** : `api/status` (`web/mod.rs::status`, lignes `whisper` et `llama` : `binary`, `models`, `chosen`), type `Status` dans `ui/src/lib/api.ts`, store `status.svelte.ts` ; réglages fusionnés par `settings.change({clé: valeur})` → `POST api/settings`.
- **Rust** : `core/settings.rs` (`TranscriptionEngine`, `CleanupEngine`, champs `serde(rename)`, lecture tolérante `get(o, "clé")`) ; `engines/services.rs` (`Transcriber` ; `Cleaner::endpoint` aiguille selon `cleanup_engine`, avec `local_models`, `warm_up`, `model_label`) ; `controller.rs::preload_signature` (changer de moteur ou de modèle relance le préchargement).
- **Écart** : le moteur de dictée n'a que deux valeurs figées, en `match` dans `Transcriber::transcribe` et en dur dans `process` (filtre « seulement Whisper »). Pas de liste de moteurs, de trait ni de détection de modèles par moteur : une carte « moteur de dictée » ajoute une variante d'énumération, ses réglages, son entrée dans `status` et une branche par moteur, côté UI comme côté `Transcriber`.

### 6. Propre à Whisper, commun à tout moteur

- **Propre à Whisper** : binaire `whisper-server` et son installation par système ; modèles `ggml-*.bin` ; paire de serveurs court/normal et `-ac 512` ; `-t` ; paramètres `temperature`, `prompt`, `-l auto` ; libération au repos ; `clean` (`[Musique]`…) ; `known_hallucination`, `repeats_itself`, `is_number_run`, `strip_prompt_echo` (défauts propres à Whisper).
- **Commun à tout moteur** : enregistrement et niveau micro (`MicLevel`) ; WAV mono 16 kHz en entrée ; langue de dictée (`DictationLanguage`) ; liste « Mes mots » (à traduire en `prompt`, `keyterms`, vocabulaire personnalisé ou rien) ; sortie = texte brut ; tout l'aval inchangé (`dictionary::apply_for`, mise au propre, typographie, collage) ; cycle de vie d'un serveur local (`EngineServer`, `Launcher`) ; mesure du temps ; carte d'interface (sélecteur, modèle, repos, téléchargement confirmé par `downloads/resolve`) ; tests sans réseau par `FakeWorld`.
- **À trancher au cadrage** : un moteur sans serveur HTTP (bibliothèque, ligne de commande) n'entre pas dans `Launcher` tel quel ; le filtre d'hallucinations devrait devenir un réglage par moteur plutôt qu'un `== Whisper` en dur.

## Candidats

Source unique : veille et mesures du projet `veille-voix` (dossiers `mesures/`, `veille/` et `decisions/` de ce projet). **Aucun chiffre sans fichier de mesure cité ; « non mesuré » sinon.** Précautions de lecture : une seule voix, 50 audios, 1 212 mots, un passage par audio ; les taux du Mac sont **après le dictionnaire de Scribe** (le brut est donné entre parenthèses quand il existe), ceux des PC sont **bruts** : ne pas les rapprocher. Mémoire du Mac = pic pris au système (6 s) ; mémoire des PC = pic de mémoire résidente du processus ; vitesse du Mac = médiane du délai de traitement sur le corpus, vitesse des PC = durée moyenne par audio, processeur seul, 4 fils : **jamais de comparaison d'une machine à l'autre**. Mac = Mac Studio M1 Max 32 Go ; PC Linux = portable i5-8265U 8 Go ; PC Windows = portable i5-8250U 16 Go.

| Moteur | Mémoire | Vitesse | Erreurs de mots (WER) | Mots inventés sur silence | Noms propres et chiffres | Plateformes | Licence | Intégration | Source |
|---|---|---|---|---|---|---|---|---|---|
| **whisper.cpp** (Whisper turbo ; f16, q8_0, q5_0 ; small, base) | Mac : f16 2,86 Go, q8_0 2,05 Go, q5_0 1,93 Go. Linux : turbo q8_0 ≈ 1,1 à 1,2 Go, small 565 Mo, base 234 Mo. Windows : turbo q8_0 ≈ 1,16 Go, small 584 Mo, base 254 Mo | Mac : 0,52 s (f16), 0,53 s (q8_0), 0,60 s (q5_0). Linux : turbo 27,3 s, small 6,7 s, base 2,2 s par audio. Windows : turbo 40,7 s, small 9,6 s, base 3,2 s par audio | Mac : 2,3 % (2,9 % brut) en f16 et q8_0, 2,6 % en q5_0. Linux (brut) : turbo 2,8 %, small 4,8 %, base 10,0 %. Windows (brut) : turbo 3,0 %, small 4,6 %, base 10,2 % | Mac : 9 silences sur 9, 46 à 47 mots (« Sous-titrage Société Radio-Canada »). Linux : 45 mots (turbo), 44 (small), 11 (base). Windows : 45, 41, 11 | Pas de mesure isolée. Erreurs communes à tous les moteurs : « Campain », « Scribe », « AI-OS » entendu « iOS ». Textes lus courts : 1,5 % après dictionnaire (Mac) | Mac, Windows, Linux : mesuré sur les trois | Code MIT ; poids MIT annoncés par OpenAI, « à confirmer » (fiche) | Processus / serveur HTTP (`whisper-server`, déjà utilisé par Scriibe) ; API C aussi | `lot1-2026-10-23.md`, `banc-corpus-2026-10-23.md` (Mac) ; `banc-pc-linux-2026-11-04-complet.jsonl`, `wer-pc-linux-2026-11-04-6-couples.md` (Linux) ; `banc-pc-windows-2026-11-04.jsonl`, `wer-pc-windows-2026-11-04.md` (Windows) ; fiche `veille/whisper-cpp.md` |
| **WhisperKit** (turbo Core ML 632 Mo) | Mac : 1,15 Go (6 s), 1,70 Go (55 s). PC : non mesuré | Mac : 1,11 s médian (p90 3,2 s) ; premier lancement 5 min 05 s (compilation Core ML). PC : non mesuré | Mac : 2,4 % (3,0 % brut). PC : non mesuré | Mac : « Merci. » sur 8 silences (nombre de mots non chiffré) | Pas de mesure isolée ; textes lus 3,0 % (Mac, après dictionnaire) | Mac seulement (macOS 14 ou plus d'après la fiche) ; Windows et Linux : non mesuré | Code MIT ; poids ceux de Whisper (fiche) | Bibliothèque Swift (paquet SPM) : sans objet pour Scriibe (Rust) | `lot2-2026-10-23.md`, `banc-corpus-2026-10-23.md` ; fiche `veille/whisperkit.md` |
| **faster-whisper** (CTranslate2, int8) | Linux : turbo ≈ 2,1 Go, small 784 Mo, base 384 Mo. Windows : turbo ≈ 1,97 Go, small 727 Mo, base 338 Mo. Mac : non mesuré | Linux : turbo 17,7 s, small 4,6 s, base 2,5 s par audio. Windows : turbo 25,6 s, small 7,4 s, base 3,4 s. Mac : non mesuré | Linux (brut) : turbo 3,1 %, small 5,3 %, base 10,2 %. Windows (brut) : 3,1 %, 5,0 %, 10,6 %. Mac : non mesuré | Linux : 15 mots (turbo), 69 (small), 0 (base). Windows : 14, 71, 2 | Pas de mesure isolée ; sortie sans majuscule ni ponctuation (journal Linux) | Linux et Windows mesurés ; Mac : CPU seul d'après la fiche, jamais mesuré | Code MIT (faster-whisper et CTranslate2) ; poids ceux de Whisper (fiche) | Python : processus ou serveur séparé à fournir ; pas de bibliothèque Rust (fiche) | `banc-pc-linux-2026-11-04-complet.jsonl`, `wer-pc-linux-2026-11-04-6-couples.md`, `banc-pc-windows-2026-11-04.jsonl`, `wer-pc-windows-2026-11-04.md` ; fiche `veille/faster-whisper.md` |
| **Parakeet v3** (TDT 0,6B, q8_0, via `parakeet-cli` de whisper.cpp) | Mac : 1,14 Go (6 s), 1,62 Go (55 s). PC : non mesuré | Mac : 0,43 s médian (p90 0,73 s), chargement du modèle compris. PC : non mesuré | Mac : 2,7 % (3,1 % brut). PC : non mesuré | Mac : 0 mot inventé | Plus faible que Whisper sur les phrases courtes à noms et chiffres : textes lus courts 4,5 à 5,2 % (Parakeet et Apple) contre 1,5 % pour Whisper ; textes lus 4,0 % ; « Parakeet » entendu « Parakit » | Mac mesuré ; Windows et Linux : non mesuré (la fiche ne décrit que Apple Silicon) | Poids CC-BY-4.0 (attribution obligatoire) ; GGUF étiqueté « mit » sur Hugging Face, contradiction « à confirmer » (fiche) | API C (`parakeet.h`) ou ligne de commande dans whisper.cpp ; aucun serveur HTTP trouvé (fiche et `_synthese.md`) | `lot1-2026-10-23.md`, `banc-corpus-2026-10-23.md` ; fiche `veille/parakeet.md` |
| **Parakeet Ultra** (Moondream, Q8_0, via `transcribe-cli` de transcribe.cpp) | Mac : 1,16 Go (6 s), 1,41 Go (55 s). PC : non mesuré | Mac : 0,23 s médian (p90 0,60 s), chargement compris. PC : non mesuré | Mac : 3,2 % (3,6 % brut), pas meilleur que v3 (39 erreurs contre 33). PC : non mesuré | Mac : 0 mot inventé | Textes lus 4,3 % (Mac, après dictionnaire) ; pas de mesure isolée | Mac mesuré ; Windows et Linux : non mesuré | Poids CC-BY-4.0 ; transcribe.cpp : code MIT (fiches) | API C (transcribe.cpp, projet en 0.x) ou paquet Swift FluidAudio ; pas de serveur HTTP trouvé | `lot1-2026-10-23.md`, `banc-corpus-2026-10-23.md` ; fiches `veille/parakeet.md`, `veille/transcribe-cpp.md` |
| **Apple SpeechTranscriber** (API système) | Mac : 0,21 Go (6 s) au système, 0,24 Go (55 s) ; surcoût transitoire de 0,25 à 0,3 Go pendant l'analyse, revenu au repos en moins de 5 s | Mac : 0,22 s médian (p90 0,57 s) ; audio de 4 min 50 en 2,87 s | Mac : 3,3 % (3,5 % brut) ; audio long de 4 min 50 : 4,2 % avec dictionnaire (4,6 % brut), sans dégradation | Mac : 1 mot (« Oui ») sur le corpus ; 0 mot sur un silence de 45 s | Textes lus courts 4,5 à 5,2 % (Parakeet et Apple) contre 1,5 % pour Whisper ; textes lus 3,8 % | macOS 26 ou plus seulement (fiche) ; Windows et Linux : sans objet | API système propriétaire, conditions « à confirmer » (fiche) | Bibliothèque : API Swift système, aucun modèle à embarquer ; pas accessible depuis Rust sans pont | `lot2-2026-10-23.md`, `banc-corpus-2026-10-23.md`, `apple-2026-11-02.md` ; fiche `veille/apple-speechanalyzer.md` |
| **LFM3-Audio** (Liquid AI, 2B, Q4_K_M + projecteur audio) | Mac : 4,69 à 4,89 Go au contexte par défaut ; 3,20 à 3,30 Go avec `-c 4096`. PC : non mesuré | Mac : 0,88 s médian (p90 1,37 s), durée du processus. PC : non mesuré | Mac : 2,7 % (après dictionnaire). PC : non mesuré | Mac : 27 mots dans 8 silences sur 9 | Textes lus 3,2 % (Mac, après dictionnaire) ; pas de mesure isolée | Mac mesuré ; GGUF llama.cpp, MLX et ONNX d'après la fiche ; Windows et Linux non mesurés | LFM Open License v1.0 : usage commercial réservé aux entités de moins de 10 M$ de chiffre d'affaires, pas une licence libre (fiche) | Processus / serveur HTTP `llama-server` (mesuré avec `llama-mtmd-cli`, serveur non mesuré) ; propose aussi la synthèse vocale | `lfm3-2026-11-02.md` ; fiche `veille/lfm3-audio.md` |
| **Qwen3-ASR** (0,6B / 1,7B) | non mesuré | non mesuré | non mesuré | non mesuré | non mesuré | Dépôt officiel orienté Transformers / vLLM / NVIDIA ; ports tiers MLX, GGUF, C (processeur) ; rien mesuré | Apache-2.0 (code et poids, fiche) | Port C `antirez/qwen-asr`, MLX/Python ou GGUF via audio.cpp / transcribe.cpp (fiche) | Aucune mesure ; fiche `veille/qwen3-asr.md` |
| **Canary** (180M-Flash, GGUF Q8_0) | non mesuré | non mesuré | non mesuré | non mesuré | non mesuré | Format d'origine NeMo (NVIDIA, Linux) ; Mac par GGUF (transcribe.cpp, audio.cpp) ; rien mesuré | Poids CC-BY-4.0 (fiche) | API C de transcribe.cpp ou audio.cpp (fiche) | Aucune mesure ; fiche `veille/canary.md` |
| **Cohere** (Cohere Transcribe 03-2026, 2B) | non mesuré | non mesuré | non mesuré | non mesuré (hallucinations sur bruit « signalées » par la veille, jamais mesurées) | non mesuré | Transformers / vLLM ; Mac par audio.cpp (GGUF) et speech-swift (MLX) ; rien mesuré | Apache-2.0 (fiche) | Runtime tiers (audio.cpp ou MLX) (fiche) | Aucune mesure ; fiche `veille/cohere-transcribe.md` |

### Ce qui manque de mesuré

- **Qwen3-ASR, Canary, Cohere** : aucune mesure d'aucune sorte (mémoire, vitesse, erreurs, silences), sur aucune machine.
- **Windows et Linux** : seuls whisper.cpp et faster-whisper ont été mesurés (turbo, small, base). Parakeet v3 et Ultra, LFM3, WhisperKit : jamais mesurés sur PC ; Parakeet v3 via whisper.cpp serait le premier à essayer, mais aucun serveur HTTP n'est trouvé pour lui.
- **Mac** : faster-whisper jamais mesuré (verdict d'écart sur documentation seulement).
- **Noms propres et chiffres** : aucune mesure isolée par catégorie ; on n'a que « textes lus courts » et « textes lus », plus les erreurs communes relevées à la main.
- **Qualité** : une seule voix, un passage par audio ; écarts entre moteurs du Mac dans le bruit (12 mots sur 1 212) ; mise au propre par LLM non rejouée ; WER du Mac (après dictionnaire) et des PC (brut) non comparables.
- **Démarrage à froid** (cache disque vidé) et **transcription en direct** : jamais mesurés ; serveur HTTP persistant de LFM3 non mesuré ; mémoire de la synthèse vocale de LFM3 non mesurée.
- **Mémoire PC** mesurée en mémoire résidente du processus, non comparable à la mesure système du Mac ; mémoire d'Apple sur macOS 26 (hors 27) non vérifiée.
- **Le turbo n'a jamais tourné sur GPU** sur les PC (aucun GPU utilisable) : les délais de 17 à 41 s ne disent rien d'une machine avec carte graphique.

### Meilleur candidat par système (selon les mesures)

- **macOS** : Whisper turbo q8_0 dans whisper.cpp (même taux que la référence, 2,3 %, 2,05 Go contre 2,86 Go, 0,53 s : `banc-corpus-2026-10-23.md`, `lot1-2026-10-23.md`) ; pour gagner plus de mémoire, Apple SpeechTranscriber (0,21 Go, 0,22 s, 3,3 % soit +1,0 point, macOS 26 ou plus : `lot2-2026-10-23.md`, `apple-2026-11-02.md`), puis Parakeet v3 (1,14 Go, 0,43 s, 0 mot inventé mais plus faible sur phrases courtes).
- **Windows** : whisper.cpp small q8_0 (584 Mo, 9,6 s par audio, 4,6 % brut : `banc-pc-windows-2026-11-04.jsonl`, `wer-pc-windows-2026-11-04.md`) ; le turbo (40,7 s) est inutilisable pour dicter, et faster-whisper small (7,4 s, 5,0 %, 727 Mo) n'est plus rapide que de 23 % sans gain de qualité.
- **Linux** : whisper.cpp small q8_0 (565 Mo, 6,7 s par audio, 4,8 % brut : `banc-pc-linux-2026-11-04-complet.jsonl`, `wer-pc-linux-2026-11-04-6-couples.md`) ; faster-whisper small (4,6 s, 5,3 %, 784 Mo) n'est plus rapide que d'environ 30 % sans gain de qualité et avec plus de mémoire.

## Conception

### 1. Interface commune « moteur de transcription »

Trait `SpeechEngine` dans `crates/engines` (comme `Cleaner` pour la mise au propre). Il remplace le `match` de `Transcriber::transcribe` (`services.rs`) et le `== Whisper` de `controller.rs::process`.

- **Entrée** `SpeechRequest` : WAV mono 16 kHz (déjà commun), durée, `DictationLanguage`, liste « Mes mots ».
- **Sortie** `SpeechResult` : texte brut, sans normalisation propre au moteur au-delà de son propre nettoyage (`clean` pour Whisper). Plus le nom du moteur et du modèle pour l'Historique (« modèle utilisé »).
- **Capacités** `SpeechCaps`, lues par le pipeline et la carte au lieu de tester le nom du moteur :
  - `vocabulary` : `Prompt` (Whisper), `Keyterms` (Deepgram), `Contextual` (Apple) ou `None` (Parakeet) ;
  - `hallucination_guard` : boucles et suites de chiffres, propre à Whisper (voir § Contraintes) ;
  - `languages` : `auto` possible ou langue imposée ;
  - `punctuation` : le moteur ponctue-t-il lui-même (sinon la mise au propre le fait ; faster-whisper ne ponctue pas, d'où son exclusion) ;
  - `local` : local ou en ligne (Deepgram) ;
  - `model` : format attendu (`ggml-*.bin`, GGUF, aucun) ;
  - `lifecycle` : `Server` (whisper-server, `EngineServer` actuel), `PerCall` (programme lancé à chaque dictée, ex. `parakeet-cli`) ou `Helper` (programme compagnon persistant, Apple).
- **Cycle de vie** : `Launcher` reste pour `Server` ; `PerCall` et `Helper` sont deux petites variantes testables avec `FakeWorld` (processus simulés). `warm_up` et `release` (« Libérer au repos ») font partie du trait ; un moteur sans état les ignore.
- **Code propre à un système** : l'implémentation Apple vit dans `crates/platform` (macOS), derrière le trait ; le cœur ne voit que `SpeechEngine`.
- **Réglage** : `transcriptionEngine` gagne des valeurs (`whisper` gardé tel quel pour ne pas casser les réglages existants, `deepgram`, `appleSpeech`, puis `parakeet`…). Une valeur inconnue (réglage d'une version plus récente, après un retour en arrière) est lue comme `whisper`, sans erreur. Réglages propres à un moteur : clés préfixées (`whisperModelPath` existe, `parakeetModelPath` viendrait).

### 2. Carte de choix, calquée sur la mise au propre

- Même carte « Transcription et mise au propre » (`Settings.svelte`), bloc transcription refait sur le modèle du bloc `cleanupEngine` : un sélecteur, puis le bloc du moteur choisi (modèle, carte graphique s'il y a lieu, « garder chargé »).
- Le sélecteur ne montre que les moteurs de ce système. Un moteur présent mais inutilisable reste visible, grisé, avec sa raison (« macOS 26 ou plus », « modèle absent : voir Modèles »).
- `api/status` gagne une liste `transcription: [{id, available, reason, models, chosen}]` à la place de la seule ligne `whisper` ; type `Status` (`api.ts`) et store à l'avenant.
- Changer de moteur relance le préchargement (`preload_signature` inclut le moteur, comme pour la mise au propre).
- Le résumé « Ce qui tourne quand tu dictes » nomme le moteur de dictée.
- Textes FR + `en.ts`, Aide FR + `HelpEn.svelte` (`docs/I18N.md`).

### 3. Apple SpeechTranscriber

- macOS 26 ou plus seulement ; ailleurs, absent du sélecteur (Windows, Linux) ou grisé (macOS plus ancien).
- **Intégration** : l'API est en Swift et asynchrone, sans accès direct depuis Rust. Recommandé : un **petit programme compagnon Swift** (`scriibe-speech`), compilé par la CI macOS, **embarqué dans Scriibe.app et signé avec elle**, jamais téléchargé (il n'entre donc pas dans les moteurs gérés du lot 3). Il reste lancé pendant la session (`Helper`) et échange en JSON sur l'entrée et la sortie standard (un WAV ou son chemin en entrée, le texte en sortie). Autre option : un pont Swift lié dans l'exécutable Rust : un seul fichier, mais une compilation Swift dans `cargo build`, plus fragile (D3).
- Les ressources linguistiques sont téléchargées par le système (`AssetInventory`) : Scriibe le dit et demande l'accord avant (règle « rien n'est téléchargé sans accord »), avec la langue et, si le système la donne, la taille.
- **Repli** : si Apple est choisi mais indisponible (macOS trop ancien, langue non installée, compagnon qui ne répond pas), la dictée passe sur whisper.cpp, sans perte de l'audio, et la page le dit une fois. Pas de repli silencieux à chaque dictée.

### 4. Moteur par défaut

- **Les trois systèmes : whisper.cpp**, inchangé. Raison : meilleur taux d'erreurs mesuré partout, seul moteur mesuré sur les trois systèmes, le plus fort sur les phrases courtes à noms et chiffres (1,5 % contre 4,5 à 5,2 % pour Apple et Parakeet), qui sont le cœur d'une dictée.
- Modèle conseillé : Mac, turbo q8_0 (2,3 %, 2,05 Go) ; Windows et Linux, small q8_0 sur processeur seul, turbo s'il y a une carte graphique utilisable (le turbo n'a jamais été mesuré sur carte graphique : à mesurer avant de le conseiller).
- Apple SpeechTranscriber : **option** sur macOS 26 ou plus, pour qui veut libérer environ 1,8 Go et dicter de longs passages ; pas par défaut (+1 point d'erreurs, plus faible sur les phrases courtes) (D2).

### 5. Modèles, dossier partagé, « Modèles recommandés »

- **Un seul dossier de modèles** pour tous les moteurs (`<données>/models`, ou le dossier partagé du Magasin quand le réglage de la ROADMAP n°6 existe). Chaque moteur y reconnaît ses fichiers par son format (`ggml-*.bin` pour Whisper, nom et métadonnées GGUF pour Parakeet). Pas de sous-dossier par moteur : le dossier du Magasin n'en aurait pas (D7).
- **« Modèles recommandés »** : `ITEMS` de `downloads.rs` gagne un champ `engine` et une liste **par système**. Mac : Whisper turbo q8_0 ; Windows et Linux : small q8_0 (+ turbo si carte graphique). Les offres actuelles (base, small non quantifié) sont revues. Cela solde le point 1 de la ROADMAP n°11 (carte peut-être plus à jour).
- Apple : aucun fichier dans le dossier ; la carte « Modèles » affiche à la place l'état des ressources du système (installées, à installer).

### 6. Lien avec les moteurs gérés (lot 3 de `CADRAGE_MISES_A_JOUR.md`, 0.16.0)

- **Avant le lot 3** : l'interface commune et la carte (lot A) ne téléchargent rien de nouveau, elles réorganisent whisper.cpp et Deepgram. Apple (lot B) ne télécharge aucun programme (compagnon embarqué). Les deux peuvent donc passer avant, sans toucher au manifeste.
- **Après le lot 3** : tout moteur qui est un **programme téléchargé puis exécuté** (Parakeet par `parakeet-cli`, un futur Qwen3-ASR ou Canary par `transcribe.cpp`) n'entre qu'avec les moteurs gérés : ligne dans `engines.lock.json`, SHA-256 dans le manifeste signé, dossiers versionnés, essai avant bascule (§ 4.3 : une vraie transcription d'un WAV embarqué, avec le modèle choisi) et retour automatique. Avant le lot 3, il faudrait un deuxième circuit de téléchargement non vérifié : refusé (c'est la faille que le lot 3 ferme).
- Le lot 3 doit donc prévoir dès sa conception que `engines` du manifeste est une liste ouverte (pas seulement whisper et llama), et que l'essai avant bascule passe par le trait `SpeechEngine`. À reporter dans `CADRAGE_MISES_A_JOUR.md` au découpage du lot 3, sans changer le format du lot 1 (`engines` est déjà facultatif et ses champs inconnus ignorés).

### 7. Candidats retenus, écartés, à mesurer

- **Retenus** : whisper.cpp (par défaut), Deepgram (en ligne, existant), Apple SpeechTranscriber (lot B).
- **En attente de mesures** : Parakeet v3. Sur le Mac il n'apporte que la mémoire et le silence, ce qu'Apple apporte déjà sur macOS 26 ou plus ; son intérêt est sur PC, où il n'est pas mesuré (D4).
- **Écartés** :
  - WhisperKit : bibliothèque Swift, même modèle que whisper.cpp, pas de gain mesuré ;
  - faster-whisper : Python, sans ponctuation, pas de gain de qualité, plus de mémoire ;
  - LFM3-Audio : licence non libre (seuil de chiffre d'affaires), 27 mots inventés sur 8 silences sur 9, 3,2 à 4,9 Go.
- **À demander à veille-voix, avant tout code pour eux, dans cet ordre** :
  1. Parakeet v3 sur les PC Windows et Linux (processeur seul) : décide le lot C ;
  2. Qwen3-ASR 0,6B puis 1,7B, Mac et PC (Apache-2.0, port C, multilingue) ;
  3. Canary 180M Flash (petit, CC-BY-4.0) ;
  4. Cohere Transcribe en dernier (2B, hallucinations sur bruit signalées).
  Pour chacun, en plus du protocole habituel : mots inventés sur silence, noms propres et chiffres isolés, écho de « Mes mots » si le moteur accepte un vocabulaire, lettres épelées.

## Contraintes (Mes mots, silence, épellation)

Principe : ce qui est commun reste après le moteur, dans l'aval inchangé (`dictionary::apply_for`, mise au propre). C'est lui qui garantit « Mes mots » et le texte final, quel que soit le moteur ; le moteur ne fait qu'aider en amont.

### Mes mots

| Moteur | Transmission | Risque d'écho | Réponse |
|---|---|---|---|
| whisper.cpp | `prompt` (texte « déjà transcrit ») | **Oui, observé** (carnet 24/11) | Mesurer d'abord le taux d'écho au banc (ROADMAP n°26 n'a qu'une rustine). Puis, selon la mesure : plafonner le nombre de mots envoyés, n'envoyer que les mots courts ou ambigus (les autres sont rattrapés par `apply_for`), et élargir `strip_prompt_echo` à un texte fait seulement de mots de la liste. Pas de chiffre de plafond avant la mesure. |
| Deepgram | `keyterms` | Non (biais, pas texte précédent) | Inchangé. |
| Apple | vocabulaire contextuel d'`AnalysisContext` (à vérifier à l'implémentation) | Faible (biais) | À transmettre si l'API le permet ; sinon `apply_for` et la mise au propre seuls. |
| Parakeet, autres | aucun dans `parakeet-cli` | Nul | `apply_for` et la mise au propre seuls ; dictionnaire moins efficace (à mesurer, noms propres plus faibles). |

### Silence

- **Barrière 1, micro muet** (`MicLevel::assess`) : commune, avant tout moteur, inchangée.
- **Barrière 2, phrases connues** (`known_hallucination`) : appliquée **à tous les moteurs** (D5). Phrases exactes et fragments sur texte court : le risque d'effacer une vraie dictée est négligeable, et cela supprime le `== Whisper` en dur. Les variantes du carnet du 03/11 (apostrophe typographique, ponctuation, plus de 8 mots, q8_0) restent à faire (ROADMAP « Plus tard » n°1), cas de `fixtures/whisper_hallucinations.json` à l'appui.
- **Barrière 3, boucles et suites de chiffres** : capacité `hallucination_guard`, Whisper seul (liée à son serveur court).
- Mesuré : Apple 1 mot sur le corpus, Parakeet 0, Whisper 46 à 47 mots sur 9 silences : le besoin de filtre est surtout chez Whisper, d'où le défaut qui reste Whisper **avec** ses trois barrières.

### Épellation (« Dupont, D U P O N T »)

- Aucune mesure sur des lettres épelées, pour aucun moteur. Le cadrage ne fait pas de l'épellation une capacité de moteur : c'est une **règle de texte commune** (`crates/core`, cas de `fixtures/`) appliquée au texte brut, pour que le même code serve à tous les moteurs. D'où l'exigence du § 1 : une sortie brute, sans normalisation propre au moteur.
- Préalable (ROADMAP « Plus tard » n°5) : mesurer chaque moteur retenu sur des lettres épelées (alphabet « A comme Anatole » aussi), demande à veille-voix (§ 7). Hors des lots de ce chantier.

## Lots et versions

Estimations en sessions de travail, à affiner par /superviser. Numéros de version selon D1 (recommandé : le choix du moteur passe avant le lot 1 des mises à jour).

| Lot | Version (si D1 = oui) | Contenu | Taille estimée | Dépend de |
|---|---|---|---|---|
| A | **0.14.0** | Trait `SpeechEngine` et capacités ; whisper.cpp et Deepgram portés dessus ; filtre de phrases connues pour tous (D5) ; réglage `transcriptionEngine` étendu et tolérant ; `api/status` en liste ; carte de choix refaite ; « Modèles recommandés » par système et par moteur ; mesure de l'écho de « Mes mots » au banc puis correction côté Whisper (D6) ; textes, Aide FR/EN | 3 à 4 sessions | rien |
| B | **0.14.0** (même version) ou 0.14.1 | Apple SpeechTranscriber : compagnon Swift embarqué et signé, CI macOS, ressources du système avec accord, repli sur whisper.cpp, grisé sous macOS 26 ; essai sur le Mac de l'auteur | 2 à 3 sessions | A |
| — | 0.15.0 → 0.17.x | Mises à jour, lots 1 à 4 décalés d'un cran (0.14 → 0.15, 0.15 → 0.16, 0.16 → 0.17) ; le lot 3 prévoit `engines` en liste ouverte et l'essai par `SpeechEngine` | voir `CADRAGE_MISES_A_JOUR.md` | A |
| C | après le lot 3 | Parakeet v3 (`PerCall`, `parakeet-cli` géré et vérifié), si les mesures PC le justifient (D4) | 2 sessions | lot 3, mesures |
| D | plus tard | Qwen3-ASR, Canary, Cohere, un par un, selon les mesures de veille-voix | 1 à 2 sessions chacun | lot 3, mesures |

Chaque lot finit par un essai réel : Mac pour B ; Mac, Windows et Linux pour A et C (sélecteur, repli, filtre, dictée normale inchangée).

## Décisions

Choix ouverts pour l'auteur (tâche 5). Une ligne chacun : avis recommandé, puis conséquence de chaque choix.

- **D1 · Usage : ordre avec les mises à jour.** Recommandé : lots A et B **avant** le lot 1 des mises à jour (chantier prioritaire, rien de téléchargé, manifeste non touché) → les versions des mises à jour sont décalées d'un cran (deuxième renumérotation). Sinon, après le lot 3 → numérotation inchangée, mais le choix du moteur attend la fin des quatre lots.
- **D2 · Usage : moteur par défaut sur macOS 26 ou plus.** Recommandé : whisper.cpp, Apple en option → meilleure qualité sur phrases courtes, 2 Go pris. Sinon Apple par défaut → environ 1,8 Go libérés, +1 point d'erreurs et noms propres courts plus faibles.
- **D3 · Sécurité : intégration d'Apple.** Recommandé : compagnon Swift embarqué dans Scriibe.app et signé avec elle → jamais téléchargé, compilé par la CI, un programme de plus dans l'app. Sinon, pont Swift dans l'exécutable → un seul fichier, compilation plus fragile.
- **D4 · Usage : Parakeet v3.** Recommandé : attendre les mesures sur PC, lot C seulement si elles montrent un gain → pas de travail perdu. Sinon l'ajouter d'office après le lot 3 → un moteur de plus à maintenir pour un gain non prouvé.
- **D5 · Usage : filtre des phrases connues pour tous les moteurs.** Recommandé : oui → code plus simple, risque négligeable. Sinon, Whisper seul → la condition en dur reste, devenue capacité.
- **D6 · Usage : « Mes mots » qui ressortent.** Recommandé : mesurer puis corriger côté Whisper dans le lot A → le défaut du moteur par défaut est traité avec le chantier. Sinon, chantier à part → le lot A est plus court, le défaut reste.
- **D7 · Usage : un seul dossier de modèles pour tous les moteurs.** Recommandé : oui (compatible avec le dossier du Magasin) → reconnaissance par format. Sinon, un sous-dossier par moteur → plus lisible sur le disque, incompatible avec un dossier partagé sans sous-dossiers.

## Relais

Sans objet : tâche 3 faite d'une traite (contexte à 10 % en fin de tâche 2).
