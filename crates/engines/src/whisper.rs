//! Whisper sur cet ordinateur : choix du modèle et libération au repos. Port de la partie pure de `WhisperServer.swift` (Scribe).

use crate::file_name;
use crate::fs::FileSystem;
use crate::http::{send, HttpRequest, ServiceError};
use crate::managed::{search, Binary, Origin, Places};
use crate::server::{EngineServer, Launcher, Runtime, ServerConfig};
use scriibe_core::settings::DictationLanguage;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Port de `whisper-server`.
pub const PORT: u16 = 8178;

/// Contexte audio d'une prise courte (champ `audio_ctx` de la requête, une unité = 20 ms : 512 ≈ 10,2 s). Whisper traite sinon toujours
/// 30 s de son, même pour une phrase de 3 s : sur le portable de test, `small` passe de 9,5 s à 3,3 s pour une prise de 10 s ou moins (S09).
/// Le champ se règle à chaque requête (`whisper-server` b5907) : un seul serveur suffit (tâche 10).
pub const SHORT_AUDIO_CTX: u32 = 512;

/// Une prise plus longue est transcrite sans le champ : un son plus long que le contexte réduit est abîmé (texte faux, calcul 5 fois plus
/// long). Marge de plus d'une seconde sous les 10,2 s du contexte.
pub const SHORT_MAX_SECONDS: f64 = 9.0;

/// Durée de l'inférence à blanc du préchauffage (D2) : une seconde de silence.
pub const WARM_UP_SECONDS: f64 = 1.0;

/// Un WAV 16 kHz mono 16 bits de `seconds` secondes de silence (l'inférence à blanc du préchauffage).
pub fn silent_wav(seconds: f64) -> Vec<u8> {
    let data = (seconds * 32_000.0) as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(16_000u32.to_le_bytes());
    out.extend(32_000u32.to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    out.extend(vec![0u8; data as usize]);
    out
}

/// Durée d'un fichier WAV PCM (en-tête lu, pas de décodage) ; `None` si ce n'est pas un WAV lisible.
pub fn wav_seconds(wav: &[u8]) -> Option<f64> {
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    let (mut byte_rate, mut at) = (0u32, 12usize);
    while at + 8 <= wav.len() {
        let size = u32::from_le_bytes(wav[at + 4..at + 8].try_into().ok()?) as usize;
        match &wav[at..at + 4] {
            b"fmt " if at + 20 <= wav.len() => byte_rate = u32::from_le_bytes(wav[at + 16..at + 20].try_into().ok()?),
            b"data" => {
                // Un en-tête de flux peut annoncer une taille démesurée : on compte ce qui est vraiment là.
                let data = size.min(wav.len() - (at + 8));
                return (byte_rate > 0).then(|| data as f64 / f64::from(byte_rate));
            }
            _ => {}
        }
        at = at.checked_add(8)?.checked_add(size)?.checked_add(size & 1)?;
    }
    None
}

/// Un fichier `ggml-*.bin` que `whisper-server` sait charger. Les modèles d'autres moteurs portent le même préfixe mais pas le même
/// réseau (Parakeet : « unknown tensor in model file », le serveur s'arrête) ; les modèles de test et de détection de voix ne transcrivent pas.
pub fn is_whisper_model(path: &str) -> bool {
    let name = file_name(path).to_lowercase();
    const OTHERS: [&str; 7] = ["for-tests", "silero", "vad", "parakeet", "tdt", "canary", "conformer"];
    name.starts_with("ggml-") && name.ends_with(".bin") && !OTHERS.iter().any(|o| name.contains(o))
}

/// Les deux chemins sont-ils la même copie d'un modèle (même nom, même taille) ?
pub fn same_model(a: &str, b: &str, size: impl Fn(&str) -> Option<u64>) -> bool {
    file_name(a).to_lowercase() == file_name(b).to_lowercase() && size(a) == size(b)
}

/// Un seul chemin par modèle : le même nom et la même taille veulent dire la même copie (un fichier copié dans plusieurs projets,
/// ou lié en dur). Le premier de la liste est gardé : la détection met la copie propre à l'appli devant.
pub fn distinct(paths: &[String], size: impl Fn(&str) -> Option<u64>) -> Vec<String> {
    let mut seen = HashSet::new();
    paths
        .iter()
        .filter(|path| {
            let key = format!("{}#{}", file_name(path).to_lowercase(), size(path).map_or(-1, |s| s as i64));
            seen.insert(key)
        })
        .cloned()
        .collect()
}

/// Les modèles « turbo » et « large » d'abord : meilleur compromis précision/vitesse en français.
/// `own_models_folder` : le dossier `models/` de l'appli (sa copie passe avant les autres).
pub fn score(path: &str, own_models_folder: Option<&str>) -> i32 {
    let n = path.to_lowercase();
    if own_models_folder.is_some_and(|own| path.starts_with(own)) {
        return 10;
    }
    if n.contains("large-v3-turbo") {
        3
    } else if n.contains("large") {
        2
    } else if n.contains("medium") {
        1
    } else {
        0
    }
}

/// Faut-il libérer Whisper ? Pur, pour pouvoir le vérifier : réglage actif, aucune transcription en cours, assez de repos.
pub fn should_release(idle_seconds: f64, limit_minutes: i64, busy: bool) -> bool {
    limit_minutes > 0 && !busy && idle_seconds > limit_minutes as f64 * 60.0
}

/// Emplacements de `whisper-server`, par origine (ordre de recherche : `managed::search`).
pub fn places() -> Places {
    let mut places = Places {
        // Le moteur rangé par version que désigne `engines/actuels.json` (R1).
        managed: crate::fs::managed_candidate_on_disk("whisper", binary_name()),
        app: Vec::new(),
        system: ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].iter().map(|d| Path::new(d).join(binary_name())).collect(),
    };
    // Rangé par Scriibe avant le lot 3 : à côté de l'appli, et dans le dossier des moteurs de l'appli (Windows : %LOCALAPPDATA%\Scriibe\engines).
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            places.app.push(dir.join(binary_name()));
            places.app.push(dir.join("whisper").join(binary_name()));
        }
    }
    // Un dossier par moteur : whisper.cpp et llama.cpp livrent des DLL `ggml*.dll` de même nom mais de versions différentes.
    if let Some(dir) = crate::engines_folder() {
        places.app.push(dir.join("whisper").join(binary_name()));
        places.app.push(dir.join(binary_name()));
    }
    places
}

fn binary_name() -> &'static str {
    if cfg!(windows) {
        "whisper-server.exe"
    } else {
        "whisper-server"
    }
}

/// Où installer `whisper-server` : le téléchargement intégré (jamais « à côté de l'appli » ni dans le PATH : les archives de whisper.cpp
/// et de llama.cpp livrent des `ggml*.dll` de versions différentes, les poser ensemble casse tout).
pub fn install_hint() -> &'static str {
    "{page:engines}"
}

/// Le modèle Whisper choisi, ou à défaut le meilleur repéré. Comme pour la mise au propre (`llama::resolved_model`) : un fichier choisi
/// absent (disque débranché, dossier choisi renommé) ou resté dans le nuage (iCloud, OneDrive) est remplacé par le meilleur repéré, et le
/// réglage n'est pas réécrit (le modèle choisi resert quand il revient). Sans autre modèle, le choix est gardé : le moteur dit « Fichier
/// introuvable ».
pub fn resolved_model(fs: &dyn FileSystem, chosen: &str, detected: &[String]) -> String {
    if !chosen.is_empty() && fs.exists(Path::new(chosen)) && !fs.is_dataless(Path::new(chosen)) {
        return chosen.to_string();
    }
    detected.first().cloned().unwrap_or_else(|| chosen.to_string())
}

pub struct WhisperLauncher {
    config: ServerConfig,
    fs: Arc<dyn FileSystem>,
    binary: Arc<Binary>,
    threads: usize,
}

impl WhisperLauncher {
    pub fn new(fs: Arc<dyn FileSystem>, port: u16, path_var: Option<&std::ffi::OsStr>) -> Self {
        Self::searched(fs, port, path_var, false)
    }

    /// `prefer_system` : réglage avancé « moteurs du système » (le moteur du système avant le moteur géré).
    pub fn searched(fs: Arc<dyn FileSystem>, port: u16, path_var: Option<&std::ffi::OsStr>, prefer_system: bool) -> Self {
        let found = search(fs.as_ref(), "whisper-server", &places(), path_var, prefer_system);
        let mut launcher = Self::with_binary(fs, port, Binary::new(found));
        launcher.config.sweep_models_folder = true;
        launcher
    }

    /// Le dossier des modèles de Scriibe : seul un modèle rangé dedans déclenche le balayage des serveurs restés (`server::sweeps`).
    pub fn with_own_models_folder(mut self, folder: PathBuf) -> Self {
        self.config.own_models_folder = Some(folder);
        self
    }

    /// Avec un programme donné : l'essai d'un moteur avant bascule (sur un port de réserve), ou un programme partagé.
    pub fn with_binary(fs: Arc<dyn FileSystem>, port: u16, binary: Arc<Binary>) -> Self {
        let threads = crate::compute_threads();
        Self {
            config: ServerConfig {
                name: "whisper",
                port,
                ping_path: "/",
                ping_needs_ok: false,
                // Jusqu'à ≈ 30 s : le tout premier chargement prépare la carte graphique.
                max_polls: 120,
                poll: Duration::from_millis(250),
                orphan_needles: vec!["whisper-server".into(), format!("--port {port} ")],
                process_name: "whisper-server",
                sweep_models_folder: false,
                own_models_folder: None,
                log_file: None,
            },
            fs,
            binary,
            threads,
        }
    }

    /// Garde la sortie du serveur dans ce fichier (écrasé à chaque lancement) : l'essai d'un moteur avant bascule en lit la fin pour le
    /// journal quand il échoue.
    pub fn with_log_file(mut self, path: PathBuf) -> Self {
        self.config.log_file = Some(path);
        self
    }

    /// D'où vient le programme trouvé (géré, rangé par Scriibe avant le lot 3, système).
    pub fn origin(&self) -> Option<Origin> {
        self.binary.origin()
    }

    /// Le programme, partagé avec le serveur (retour automatique d'un moteur).
    pub fn shared_binary(&self) -> Arc<Binary> {
        self.binary.clone()
    }
}

impl Launcher for WhisperLauncher {
    fn config(&self) -> &ServerConfig {
        &self.config
    }

    fn binary(&self) -> Option<PathBuf> {
        self.binary.path()
    }

    fn verify_binary(&self, binary: &Path) -> Result<(), String> {
        crate::managed::verify_managed(&self.binary, binary, "whisper.cpp")
    }

    fn model_exists(&self, model: &str) -> bool {
        // Un fichier iCloud ou OneDrive pas encore téléchargé n'est jamais lancé : il forcerait un téléchargement en pleine dictée.
        self.fs.exists(Path::new(model)) && !self.fs.is_dataless(Path::new(model))
    }

    fn args(&self, model: &str, _use_assistant: bool) -> (Vec<String>, bool) {
        let args =
            ["-m", model, "--host", "127.0.0.1", "--port", &self.config.port.to_string(), "-l", "auto", "-t", &self.threads.to_string()];
        (args.iter().map(|s| s.to_string()).collect(), false)
    }

    fn describe(&self, _assistant: bool) -> String {
        format!(", {} fils", self.threads)
    }

    fn missing_binary(&self) -> String {
        "Moteur de transcription non installé → {page:engines}".into()
    }

    fn missing_model(&self) -> String {
        "Modèle de transcription absent → {page:engines}".into()
    }

    fn missing_both(&self) -> String {
        "Moteur et modèle de transcription non installés → {page:engines}".into()
    }

    fn start_failed(&self, model: &str) -> String {
        crate::server::start_failed_message("Whisper", self.fs.readable(Path::new(model)), self.config.log_file.as_deref())
    }
}

/// Vrai si le texte contient une boucle (majuscules et ponctuation ignorées) : un passage d'au moins `MIN_LOOP_WORDS` mots répété tel
/// quel deux fois de suite ; un passage plus court (un à trois mots) répété trois fois de suite (chantier 4 : « Fé. » ×4, « C'est fait. » ×3), ou deux fois puis
/// repris sans être fini **jusqu'à la fin du texte** (boucle coupée par la limite de Whisper : « C'est fait. C'est fait. C'est »). C'est la boucle de
/// Whisper sur une prise courte. Une vraie répétition de la personne qui dicte y répond aussi ; le seul effet est alors une seconde
/// transcription, sur le serveur normal, dont la réponse remplace l'autre (le texte dicté n'est donc jamais retouché ici).
///
/// Les écritures sans espace (chinois, japonais) comptent un caractère par mot, deux caractères valant un mot : « ありがとう » trois
/// fois de suite est une boucle ; « はいはい » (deux fois « はい ») n'en est une que si c'est tout le texte, comme « Oui, oui. » (voir ci-dessous).
///
/// Un texte qui n'est **que** le même passage deux fois (« Ouvre TextEdit Ouvre TextEdit », « Oui, oui. », un mot ou plus) est aussi une
/// boucle (chantier fidélité, tâche 2, 14/12/2026) : la boucle la plus fréquente d'une prise courte, presque toujours une commande
/// vocale que le doublon fait échouer. Le plein contexte tranche, et rend tel quel ce qui était voulu (comme « oui, oui »).
///
/// Limite voulue : deux passages courts de suite **au milieu** d'un texte (« Oui, oui, c'est très très bien. », « et cetera, et cetera,
/// puis… ») restent du texte ordinaire, indiscernables d'une répétition dite exprès.
pub fn repeats_itself(text: &str) -> bool {
    // L'apostrophe typographique vaut l'apostrophe droite ; apostrophe et trait d'union restent dans le mot (« c'est-à-dire »).
    let text = text.replace('\u{2019}', "'");
    // Chaque mot avec son poids en demi-mots (un mot : 2, un caractère d'une écriture sans espace : 1).
    let mut words: Vec<String> = Vec::new();
    let mut halves: Vec<usize> = vec![0];
    let mut push = |word: String, weight: usize| {
        halves.push(halves[halves.len() - 1] + weight);
        words.push(word);
    };
    for piece in text
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .map(|w| w.trim_matches(|c| c == '\'' || c == '-'))
        .filter(|w| !w.is_empty())
    {
        let mut spaced = String::new();
        for c in piece.chars() {
            if is_unspaced_script(c) {
                if !spaced.is_empty() {
                    push(spaced.to_lowercase(), 2);
                    spaced.clear();
                }
                push(c.to_string(), 1);
            } else {
                spaced.push(c);
            }
        }
        if !spaced.is_empty() {
            push(spaced.to_lowercase(), 2);
        }
    }
    let n = words.len();
    // Tâche 2 du chantier fidélité (14/12/2026) : un texte qui n'est **que** la même phrase deux fois (de un mot ou plus) est la boucle
    // la plus fréquente d'une prise courte (31 dictées sur 874), presque toujours une commande vocale que le doublon fait échouer.
    // Texte entier seulement : un passage doublé au milieu d'une phrase (« et cetera, et cetera ») reste du texte.
    if n >= 2 && n % 2 == 0 && words[..n / 2] == words[n / 2..] {
        return true;
    }
    (1..=n / 2).any(|len| {
        (0..=n - 2 * len).any(|at| {
            if words[at..at + len] != words[at + len..at + 2 * len] {
                return false;
            }
            if halves[at + len] - halves[at] >= 2 * MIN_LOOP_WORDS {
                return true;
            }
            let third_copy = at + 3 * len <= n && words[at..at + len] == words[at + 2 * len..at + 3 * len];
            let third_cut_short =
                len >= 2 && at + 2 * len < n && n - (at + 2 * len) < len && words[at + 2 * len..] == words[at..at + n - (at + 2 * len)];
            third_copy || third_cut_short
        })
    })
}

/// Caractère d'une écriture qui ne sépare pas ses mots par des espaces (han, hiragana, katakana).
fn is_unspaced_script(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
}

/// Vrai si le texte n'est qu'une suite de six nombres ou plus (« 3, 2, 3, 4, 5, 6, 7, 8 et 10. ») : l'hallucination de Whisper sur une
/// prise très courte (essai du 18/11). Personne ne compte à cette vitesse sur 2 secondes ; une prise
/// plus longue n'est pas concernée (voir `NUMBER_RUN_MAX_SECONDS`).
pub fn is_number_run(text: &str) -> bool {
    let mut numbers = 0;
    for token in text.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()) {
        if token.chars().all(|c| c.is_ascii_digit()) {
            numbers += 1;
        } else if !matches!(token.to_lowercase().as_str(), "et" | "and") {
            return false;
        }
    }
    numbers >= NUMBER_RUN_MIN
}

/// Nombre de nombres à partir duquel un texte fait de nombres seuls est pris pour une hallucination.
const NUMBER_RUN_MIN: usize = 6;

/// Durée de prise (secondes) en dessous de laquelle une suite de nombres est refaite sur le serveur normal.
pub const NUMBER_RUN_MAX_SECONDS: f64 = 2.0;

/// Longueur minimale (en mots) d'un passage répété deux fois pour être pris pour une boucle au milieu d'un texte : « oui, oui, c'est très très bien » n'en est pas une ; un texte entier doublé se traite à part.
const MIN_LOOP_WORDS: usize = 4;

/// Whisper sur cet ordinateur : le serveur et la transcription.
///
/// **Un seul serveur** (écart avec Scribe dans `docs/ECARTS.md`) : une prise de
/// `SHORT_MAX_SECONDS` ou moins porte le champ `audio_ctx=512` (la grande majorité des dictées, environ trois fois plus vite), une
/// prise plus longue ou de durée illisible ne le porte pas (30 s de contexte). Une seule copie du modèle en mémoire.
pub struct Whisper {
    server: EngineServer<WhisperLauncher>,
    rt: Runtime,
}

impl Whisper {
    pub fn new(launcher: WhisperLauncher, rt: Runtime) -> Self {
        Self { server: EngineServer::new(launcher, rt.clone()), rt }
    }

    /// Le modèle que la dictée charge (`resolved_model` sur le disque du lanceur).
    pub fn resolved(&self, chosen: &str, detected: &[String]) -> String {
        resolved_model(self.server.launcher().fs.as_ref(), chosen, detected)
    }

    /// Le repos au-delà duquel le serveur s'arrête (`None` : jamais).
    pub fn set_idle_limit(&self, limit: Option<Duration>) {
        self.server.set_idle_limit(limit);
    }

    /// Libère le serveur resté inutilisé trop longtemps ; vrai s'il s'est arrêté.
    pub fn release_if_idle(&self) -> bool {
        self.server.release_if_idle()
    }

    /// Le crochet de démarrage du serveur (retour automatique d'un moteur géré).
    pub fn set_start_hook(&self, hook: crate::server::StartHook) {
        self.server.set_start_hook(hook);
    }

    /// Le programme du serveur.
    pub fn shared_binary(&self) -> Arc<crate::managed::Binary> {
        self.server.launcher().shared_binary()
    }

    /// Arrêt définitif du serveur.
    pub fn stop(&self) {
        self.server.stop();
    }

    /// Préchauffage (au lancement, à l'appui) : démarre le serveur ; si **c'est ce préchauffage** qui vient de le démarrer, envoie
    /// aussitôt une seconde de silence (inférence à blanc, D2), sortie jetée, pour payer l'initialisation de la carte graphique avant
    /// la dictée. Le journal ne note que la durée, jamais le texte rendu. Un serveur déjà prêt, ou démarré par la dictée elle-même,
    /// n'en reçoit pas. Un échec de l'inférence à blanc n'est qu'une ligne au journal.
    pub fn warm_up(&self, model: &str, language: DictationLanguage) -> Result<(), ServiceError> {
        if !self.server.ensure_running_started(model)? {
            return Ok(());
        }
        let started = self.rt.clock.now();
        let _busy = self.server.begin_use();
        match self.post_inference(&silent_wav(WARM_UP_SECONDS), language, &[], Some(SHORT_AUDIO_CTX)) {
            Ok(_) => self.rt.log.write(&format!(
                "préchauffage: Whisper, inférence à blanc {:.1} s",
                self.rt.clock.now().saturating_sub(started).as_secs_f64()
            )),
            Err(e) => self.rt.log.write(&format!("préchauffage: Whisper, inférence à blanc en échec ({e})")),
        }
        Ok(())
    }

    /// Transcrit un enregistrement WAV. `idle_minutes` : le réglage « Libérer Whisper au repos » (0 : jamais), lu à chaque appel pour
    /// suivre un changement.
    ///
    /// Le contexte audio réduit fait parfois boucler Whisper : la phrase revient deux à quatre fois dans le texte (S13, 7 dictées sur
    /// 74 le 01/11/2026, aucune en plein contexte). Si la réponse d'une prise courte se répète (`repeats_itself` : 4 mots ou plus deux
    /// fois, 1 à 3 mots trois fois ou deux fois et un début de troisième, ou le texte entier dit deux fois) ou si elle n'est qu'une
    /// suite de chiffres sur une prise de 2 s ou moins, la prise est refaite **sur le même serveur, sans `audio_ctx`** (plein contexte) ; si cette reprise échoue, on garde
    /// la première réponse.
    pub fn transcribe(
        &self,
        wav: &[u8],
        model_path: &str,
        language: DictationLanguage,
        vocabulary: &[String],
        idle_minutes: i64,
    ) -> Result<String, ServiceError> {
        let seconds = wav_seconds(wav);
        let short = seconds.is_some_and(|s| s <= SHORT_MAX_SECONDS);
        self.server.set_idle_limit((idle_minutes > 0).then(|| Duration::from_secs(idle_minutes as u64 * 60)));
        self.server.ensure_running(model_path)?;
        let text = self.transcribe_with(wav, language, vocabulary, short.then_some(SHORT_AUDIO_CTX))?;
        let reason = if !short {
            None
        } else if repeats_itself(&text) {
            Some("boucle vue")
        } else if is_number_run(&text) && seconds.is_some_and(|s| s <= NUMBER_RUN_MAX_SECONDS) {
            Some("suite de chiffres sur une prise courte")
        } else {
            None
        };
        if let Some(reason) = reason {
            // Rien du texte dicté dans le journal : seulement la raison et sa taille.
            self.rt.log.write(&format!("whisper: {reason} ({} caractères), seconde transcription en plein contexte", text.chars().count()));
            if let Ok(again) = self.transcribe_with(wav, language, vocabulary, None) {
                return Ok(again);
            }
        }
        Ok(text)
    }

    fn transcribe_with(
        &self,
        wav: &[u8],
        language: DictationLanguage,
        vocabulary: &[String],
        audio_ctx: Option<u32>,
    ) -> Result<String, ServiceError> {
        // Une transcription en cours empêche la libération ; le repos se compte à partir de sa fin.
        let _busy = self.server.begin_use();
        self.post_inference(wav, language, vocabulary, audio_ctx)
    }

    fn post_inference(
        &self,
        wav: &[u8],
        language: DictationLanguage,
        vocabulary: &[String],
        audio_ctx: Option<u32>,
    ) -> Result<String, ServiceError> {
        let boundary = format!("scriibe-{}", scriibe_core::modes::new_id());
        let body = multipart_body(&boundary, wav, language, vocabulary, audio_ctx);
        let port = self.server.launcher().config().port;
        let request = HttpRequest::post(format!("http://127.0.0.1:{port}/inference"), body, Duration::from_secs(60))
            .header("Content-Type", format!("multipart/form-data; boundary={boundary}"));
        let data = send(self.rt.http.as_ref(), request, "Whisper", true)?;
        let json: serde_json::Value = serde_json::from_slice(&data).map_err(|_| ServiceError::new("Réponse Whisper illisible"))?;
        let text = json["text"].as_str().ok_or_else(|| ServiceError::new("Réponse Whisper illisible"))?;
        Ok(strip_prompt_echo(&clean(text), vocabulary))
    }
}

/// Le corps de la requête `/inference` : le fichier, puis les champs.
///
/// `audio_ctx` : le contexte audio de cette requête (champ `audio_ctx`, réglé à chaque requête par `whisper-server`) ; `None` : le
/// contexte plein de 30 s, par défaut.
pub fn multipart_body(boundary: &str, wav: &[u8], language: DictationLanguage, vocabulary: &[String], audio_ctx: Option<u32>) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(wav);
    body.extend_from_slice(b"\r\n");
    let mut field = |name: &str, value: &str| {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes());
    };
    field("response_format", "json");
    field("temperature", "0.0");
    field("language", if language == DictationLanguage::MULTI { "auto" } else { language.raw() });
    if let Some(ctx) = audio_ctx {
        field("audio_ctx", &ctx.to_string());
    }
    // Les mots du dictionnaire servent d'amorce : Whisper les orthographie mieux.
    let prompt = vocabulary.iter().filter(|w| !w.is_empty()).cloned().collect::<Vec<_>>().join(", ");
    if !prompt.is_empty() {
        field("prompt", &prompt);
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

/// Whisper recopie parfois l'amorce (les mots du dictionnaire, séparés par des virgules) dans la dictée, surtout sur une prise
/// courte ou hésitante (carnet du 24/11, ROADMAP n°26). Une suite d'au moins trois mots de l'amorce, dans son ordre et séparés par
/// des virgules, ne se dicte pas par hasard : elle est retirée, avec la virgule ou le point qui l'entoure.
pub fn strip_prompt_echo(text: &str, vocabulary: &[String]) -> String {
    const MIN_RUN: usize = 3;
    let words: Vec<&str> = vocabulary.iter().map(String::as_str).filter(|w| !w.is_empty()).collect();
    let mut result = text.to_string();
    for len in (MIN_RUN..=words.len()).rev() {
        for start in 0..=words.len() - len {
            let run = words[start..start + len].join(", ").to_lowercase();
            let lower = result.to_lowercase();
            // Une casse qui change la longueur (rare) décalerait les positions : on laisse alors le texte tel quel.
            if lower.len() != result.len() {
                continue;
            }
            if let Some(at) = lower.find(&run) {
                let end = at + run.len();
                let head = result[..at].trim_end().trim_end_matches(',').trim_end();
                let tail = result[end..].trim_start().trim_start_matches(['.', ',']).trim_start();
                let sep = if head.is_empty() || tail.is_empty() { "" } else { " " };
                result = format!("{head}{sep}{tail}");
            }
        }
    }
    if only_dictionary_words(&result, &words) {
        return String::new();
    }
    result
}

/// Vrai si le texte n'est fait que de mots de la liste, au moins deux mots différents, dans n'importe quel ordre, avec au moins
/// une virgule entre deux d'entre eux : une recopie partielle de l'amorce (mesure C15), qui est jointe par des virgules. Un mot
/// seul est gardé (« Claude » vraiment dicté), et des mots sans virgule aussi (« Claude Code » avec les entrées « Claude » et
/// « Code »).
fn only_dictionary_words(text: &str, words: &[&str]) -> bool {
    let mut entries: Vec<String> = words.iter().map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect();
    entries.sort_by_key(|w| std::cmp::Reverse(w.len()));
    let separators = |c: char| c.is_whitespace() || matches!(c, ',' | '.' | ';' | '…');
    let lower = text.to_lowercase();
    let mut rest = lower.trim_matches(separators);
    let mut seen: Vec<&str> = Vec::new();
    let mut comma = false;
    while !rest.is_empty() {
        let Some(entry) = entries
            .iter()
            .find(|e| rest.strip_prefix(e.as_str()).is_some_and(|after| after.chars().next().is_none_or(|c| !c.is_alphanumeric())))
        else {
            return false;
        };
        if !seen.contains(&entry.as_str()) {
            seen.push(entry);
        }
        let after = &rest[entry.len()..];
        rest = after.trim_start_matches(separators);
        comma |= !rest.is_empty() && after[..after.len() - rest.len()].contains(',');
    }
    comma && seen.len() >= 2
}

/// Retire les annotations de Whisper ([Musique], [BLANK_AUDIO]…) et les espaces superflus.
pub fn clean(text: &str) -> String {
    static TAGS: std::sync::LazyLock<fancy_regex::Regex> =
        std::sync::LazyLock::new(|| fancy_regex::Regex::new(r"\[[^\]]*\]").expect("motif valide"));
    let without_tags = TAGS.replace_all(text, " ");
    without_tags.split_whitespace().collect::<Vec<_>>().join(" ")
}
