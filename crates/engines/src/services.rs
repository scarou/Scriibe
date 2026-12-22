//! Clients des services : Deepgram (transcription), OpenRouter, LM Studio, Ollama et llama.cpp (mise au propre, même protocole
//! « chat completions »). Port de `Services.swift` (Scribe), sans la logique de texte, qui est dans `scriibe-core`.

use crate::http::{send, Http, HttpRequest, ServiceError};
use crate::llama::{self, LlamaLauncher};
use crate::runtime::{KeyKind, Log, Secrets};
use crate::server::{EngineServer, Launcher};
use crate::speech::{DeepgramSpeech, SpeechEngine, SpeechRequest, WhisperSpeech};
use crate::whisper::Whisper;
use scriibe_core::cleaner::{self, Message};
use scriibe_core::lang::LanguageGuesser;
use scriibe_core::modes::RewriteMode;
use scriibe_core::rewrite;
use scriibe_core::settings::{AppSettings, CleanupEngine, DictationLanguage, TranscriptionEngine};
use scriibe_core::translation::TranslationLanguage;
use scriibe_core::unsloth_catalog::CatalogEntry;
use serde_json::{json, Map, Value};
use std::sync::Arc;
use std::time::Duration;

// MARK: Deepgram (transcription)

/// Encode un morceau d'adresse (tout sauf les caractères non réservés).
fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub mod deepgram {
    use super::*;

    /// Transcrit avec Deepgram ; si le modèle ou la langue n'est pas pris en charge (400), retombe sur `nova-2`, qui gère le français
    /// depuis longtemps.
    pub fn transcribe(
        http: &dyn Http,
        wav: &[u8],
        key: &str,
        model: &str,
        language: DictationLanguage,
        keyterms: &[String],
    ) -> Result<String, ServiceError> {
        match request(http, wav, key, model, language, keyterms) {
            Err(e) if e.status == Some(400) && model != "nova-2" => request(http, wav, key, "nova-2", language, keyterms),
            other => other,
        }
    }

    pub fn url(model: &str, language: DictationLanguage, keyterms: &[String]) -> String {
        let mut items = vec![
            ("model".to_string(), model.to_string()),
            ("language".to_string(), language.raw().to_string()),
            ("smart_format".to_string(), "true".to_string()),
            ("punctuate".to_string(), "true".to_string()),
        ];
        let terms = keyterms.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).take(100);
        if model.starts_with("nova-3") {
            items.extend(terms.map(|t| ("keyterm".to_string(), t)));
        } else {
            items.extend(terms.map(|t| ("keywords".to_string(), format!("{t}:2"))));
        }
        let query: Vec<String> = items.iter().map(|(k, v)| format!("{k}={}", percent_encode(v))).collect();
        format!("https://api.deepgram.com/v1/listen?{}", query.join("&"))
    }

    fn request(
        http: &dyn Http,
        wav: &[u8],
        key: &str,
        model: &str,
        language: DictationLanguage,
        keyterms: &[String],
    ) -> Result<String, ServiceError> {
        let request = HttpRequest::post(url(model, language, keyterms), wav.to_vec(), Duration::from_secs(30))
            .header("Authorization", format!("Token {key}"))
            .header("Content-Type", "audio/wav");
        let data = send(http, request, "Deepgram", false)?;
        let json: Value = serde_json::from_slice(&data).map_err(|_| ServiceError::new("Réponse Deepgram illisible"))?;
        json["results"]["channels"][0]["alternatives"][0]["transcript"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ServiceError::new("Réponse Deepgram illisible"))
    }

    /// Vérifie une clé (aucun bouton ne l'appelle aujourd'hui). Hors ligne strict : refusée avant toute requête (D5).
    pub fn test(http: &dyn Http, key: &str, settings: &AppSettings) -> Result<(), ServiceError> {
        if settings.strict_offline {
            return Err(ServiceError::new(scriibe_core::offline::DEEPGRAM));
        }
        let request = HttpRequest::get("https://api.deepgram.com/v1/projects", Duration::from_secs(15))
            .header("Authorization", format!("Token {key}"));
        send(http, request, "Deepgram", false).map(|_| ())
    }
}

pub mod openrouter {
    use super::*;

    /// Vérifie une clé (aucun bouton ne l'appelle aujourd'hui). Hors ligne strict : refusée avant toute requête (D5).
    pub fn test(http: &dyn Http, key: &str, settings: &AppSettings) -> Result<(), ServiceError> {
        if settings.strict_offline {
            return Err(ServiceError::new(scriibe_core::offline::OPENROUTER));
        }
        let request =
            HttpRequest::get("https://openrouter.ai/api/v1/key", Duration::from_secs(15)).header("Authorization", format!("Bearer {key}"));
        send(http, request, "OpenRouter", false).map(|_| ())
    }
}

// MARK: Transcription (Deepgram ou Whisper local)

pub struct Transcriber {
    pub http: Arc<dyn Http>,
    pub secrets: Arc<dyn Secrets>,
    pub whisper: Arc<Whisper>,
    /// Modèles Whisper repérés sur l'ordinateur (le meilleur d'abord), pour le choix par défaut.
    pub detected_whisper_models: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
}

impl Transcriber {
    /// Le moteur choisi, vu par l'interface commune (`SpeechEngine`).
    fn engine(&self, choice: TranscriptionEngine) -> Box<dyn SpeechEngine + '_> {
        match choice {
            TranscriptionEngine::Deepgram => Box::new(DeepgramSpeech { http: self.http.as_ref(), secrets: self.secrets.as_ref() }),
            TranscriptionEngine::Whisper => {
                Box::new(WhisperSpeech { whisper: self.whisper.as_ref(), detected_models: self.detected_whisper_models.as_ref() })
            }
        }
    }

    /// Prépare le moteur choisi avant la dictée. Hors ligne strict : rien n'est préparé vers un moteur qui sort de l'ordinateur (D4).
    pub fn warm_up(&self, settings: &AppSettings) -> Result<(), ServiceError> {
        if scriibe_core::offline::transcription_refusal(settings).is_some() {
            return Ok(());
        }
        self.engine(settings.transcription_engine).warm_up(settings)
    }

    /// Arrête tout moteur qui n'est pas le moteur choisi (changement de moteur : l'ancien moteur local ne reste pas en mémoire). L'appelant
    /// ne l'appelle jamais pendant une dictée.
    pub fn stop_unused(&self, chosen: TranscriptionEngine) {
        for engine in TranscriptionEngine::ALL.into_iter().filter(|e| *e != chosen) {
            self.engine(engine).stop();
        }
    }

    pub fn transcribe(&self, wav: &[u8], settings: &AppSettings, vocabulary: &[String]) -> Result<String, ServiceError> {
        // Hors ligne strict : refusé avant de lire la clé et avant toute requête, sans repli sur Whisper (D4).
        if let Some(message) = scriibe_core::offline::transcription_refusal(settings) {
            return Err(ServiceError::new(message));
        }
        let request = SpeechRequest { wav, language: settings.language, vocabulary, settings };
        self.engine(settings.transcription_engine).transcribe(&request).map(|result| result.text)
    }
}

// MARK: Mise au propre

/// Pourquoi une reformulation de la sélection n'a pas abouti. La sélection n'est alors jamais remplacée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RewriteError {
    /// Le moteur n'est pas sur cet ordinateur et aucun accord ne vaut pour lui : rien n'a été envoyé.
    NotAllowed,
    /// La sélection dépasse `rewrite::MAX_SELECTION_CHARS` : rien n'a été envoyé.
    TooLong,
    /// Le modèle a rendu la sélection telle quelle.
    Unchanged,
    /// La réponse a été écartée par le garde-fou `accepts_rewrite`.
    Rejected,
    /// « Reformuler » : le texte reformulé change le tutoiement, le vouvoiement ou les personnes de la sélection (`register::same_register`).
    /// La sélection reste telle quelle ; le changement ne nomme que des classes de personnes (« TU → VOUS »).
    Register(scriibe_core::register::Change),
    /// Le moteur a échoué (message fixe, sans texte de la personne).
    Service(ServiceError),
}

struct Endpoint {
    base: String,
    key: Option<String>,
    service: &'static str,
    local: bool,
    extra: Map<String, Value>,
}

/// L'échec réseau est-il un délai dépassé (le serveur est là mais lent) plutôt qu'une connexion refusée (rien n'écoute) ?
fn is_timeout(error: &str) -> bool {
    let low = error.to_lowercase();
    low.contains("timed out") || low.contains("timeout") || low.contains("10060")
}

/// Une clé refusée par Unsloth Desktop (401, 403) : le message dit où la corriger. Ni en-tête ni corps ne passent dans l'erreur.
fn unsloth_refused(ep: &Endpoint, e: ServiceError) -> ServiceError {
    if ep.service == UNSLOTH && matches!(e.status, Some(401 | 403)) {
        return ServiceError { message: "Clé d'Unsloth Desktop refusée : vérifie-la dans {page:engines}".into(), status: e.status };
    }
    e
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

pub struct Cleaner {
    pub http: Arc<dyn Http>,
    pub secrets: Arc<dyn Secrets>,
    pub log: Arc<dyn Log>,
    pub guesser: Arc<dyn LanguageGuesser + Send + Sync>,
    /// Le serveur llama.cpp, si ce moteur est disponible.
    pub llama: Option<Arc<EngineServer<LlamaLauncher>>>,
    /// Les fichiers GGUF repérés (le meilleur d'abord).
    pub llama_models: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
    pub fs: Arc<dyn crate::fs::FileSystem>,
    /// Préchauffages en cours : la dictée les attend (voir `WarmUps`).
    pub warm_ups: WarmUps,
    /// Le modèle chargé dans Unsloth Desktop, gardé 60 s (voir `unsloth_ready`).
    pub unsloth: UnslothState,
}

/// Le nom d'Unsloth Desktop dans les messages.
const UNSLOTH: &str = "Unsloth Desktop";

/// Combien de temps le modèle chargé dans Unsloth Desktop est gardé avant d'être relu.
const UNSLOTH_MODEL_TTL: Duration = Duration::from_secs(60);

/// Le modèle chargé dans Unsloth Desktop, lu par `GET /api/inference/loaded-models` et gardé 60 s en mémoire. Jamais écrit nulle part.
#[derive(Default)]
pub struct UnslothState {
    loaded: std::sync::Mutex<Option<(String, std::time::Instant)>>,
}

impl UnslothState {
    fn get(&self) -> Option<String> {
        let guard = self.loaded.lock().unwrap_or_else(|e| e.into_inner());
        guard.as_ref().filter(|(_, at)| at.elapsed() < UNSLOTH_MODEL_TTL).map(|(model, _)| model.clone())
    }

    fn set(&self, model: &str) {
        *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) = Some((model.to_string(), std::time::Instant::now()));
    }

    fn forget(&self) {
        *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Le premier identifiant de modèle de la réponse de `loaded-models` (schéma non publié : lecture tolérante de `model_path`, `id` ou
/// `model`, dans un objet, une liste, ou sous `models`, `loaded`, `loaded_models` ou `data`).
fn first_loaded_model(json: &Value) -> Option<String> {
    fn id_of(item: &Value) -> Option<String> {
        match item {
            Value::String(s) => Some(s.clone()),
            Value::Object(o) => ["model_path", "id", "model"].iter().find_map(|k| o.get(*k).and_then(Value::as_str)).map(str::to_string),
            _ => None,
        }
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    }
    match json {
        Value::Array(list) => list.iter().find_map(id_of),
        Value::Object(o) => id_of(json).or_else(|| {
            ["models", "loaded", "loaded_models", "data"]
                .iter()
                .find_map(|k| o.get(*k).and_then(Value::as_array))
                .and_then(|l| l.iter().find_map(id_of))
        }),
        _ => None,
    }
}

/// La phase d'un chargement demandé à Unsloth Desktop.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UnslothPhase {
    /// Rien de reconnu (pas de chargement en cours, ou forme inconnue) : la page dit « en cours… ».
    #[default]
    Unknown,
    Downloading,
    Loading,
    Ready,
    Failed(String),
}

/// L'avancement d'un chargement : phase, octets reçus et attendus (0 : inconnu).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UnslothProgress {
    pub phase: UnslothPhase,
    pub done: u64,
    pub total: u64,
}

/// Lit `load-progress` (API interne non documentée : lecture tolérante, un champ absent donne « inconnu », jamais une erreur).
fn parse_progress(json: &Value) -> UnslothProgress {
    let text = |keys: &[&str]| keys.iter().find_map(|k| json.get(*k).and_then(Value::as_str)).map(|s| s.to_lowercase());
    let number = |keys: &[&str]| keys.iter().find_map(|k| json.get(*k).and_then(Value::as_u64)).unwrap_or(0);
    let phase_text = text(&["phase", "status", "state", "stage"]).unwrap_or_default();
    let phase = if phase_text.contains("download") {
        UnslothPhase::Downloading
    } else if phase_text.contains("error") || phase_text.contains("fail") {
        let why = text(&["error", "message", "detail"]).unwrap_or_default();
        UnslothPhase::Failed(clean_reason(&why, None))
    } else if phase_text == "ready" || phase_text == "loaded" || phase_text == "done" || phase_text == "complete" {
        UnslothPhase::Ready
    } else if phase_text.contains("load") || phase_text.contains("init") || phase_text.contains("start") {
        UnslothPhase::Loading
    } else {
        UnslothPhase::Unknown
    };
    UnslothProgress {
        phase,
        done: number(&["downloaded_bytes", "bytes_downloaded", "downloaded", "done_bytes", "done"]),
        total: number(&["total_bytes", "expected_bytes", "bytes_total", "total"]),
    }
}

/// Lit `cached-gguf` : le couple (dépôt, variante) de l'entrée y figure-t-il ? `None` si la forme n'est pas reconnue (ni liste ni objet
/// qui en contient une).
fn parse_cached(json: &Value, entry: &CatalogEntry) -> Option<bool> {
    let list = match json {
        Value::Array(l) => l,
        Value::Object(o) => ["cached", "models", "items", "data", "files"].iter().find_map(|k| o.get(*k).and_then(Value::as_array))?,
        _ => return None,
    };
    let repo_of = |item: &Value| {
        ["repo_id", "repo", "model_path", "id", "model"].iter().find_map(|k| item.get(*k).and_then(Value::as_str)).map(str::to_string)
    };
    fn variant_of(item: &Value) -> Option<&str> {
        ["variant", "gguf_variant", "quant", "quantization"].iter().find_map(|k| item.get(*k).and_then(Value::as_str))
    }
    Some(list.iter().any(|item| {
        let Some(repo) = repo_of(item) else { return item.as_str().is_some_and(|s| s.eq_ignore_ascii_case(entry.repo)) };
        repo.eq_ignore_ascii_case(entry.repo) && variant_of(item).is_none_or(|v| v.eq_ignore_ascii_case(entry.variant))
    }))
}

/// La raison d'un échec rendue par Unsloth, prête à afficher : une ligne, 200 signes au plus, sans la clé ni caractère de contrôle.
fn clean_reason(text: &str, key: Option<&str>) -> String {
    let mut text = text.to_string();
    if let Some(key) = key.filter(|k| !k.is_empty()) {
        text = text.replace(key, "…");
    }
    let one_line: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let trimmed = one_line.split_whitespace().collect::<Vec<_>>().join(" ");
    trimmed.chars().take(200).collect()
}

/// La raison d'un échec d'après le corps de la réponse (`detail`, `error` ou `message`, sinon le texte), jamais les en-têtes.
fn reason_of(body: &[u8], key: Option<&str>, status: u16) -> String {
    let json: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    let from_json = ["detail", "error", "message"].iter().find_map(|k| match json.get(*k) {
        Some(Value::String(s)) => Some(s.clone()),
        Some(other) if !other.is_null() => Some(other.to_string()),
        _ => None,
    });
    let raw = from_json.unwrap_or_else(|| String::from_utf8_lossy(body).into_owned());
    let reason = clean_reason(&raw, key);
    if reason.is_empty() {
        format!("erreur {status}")
    } else {
        reason
    }
}

/// Compte les préchauffages en cours. Sur un processeur lent, lire le prompt prend ≈ 30 s : une dictée envoyée pendant ce temps
/// le relirait elle-même en même temps (trois lectures pour deux, et l'appel dépasse son délai). Elle attend donc la fin des
/// préchauffages, puis trouve le prompt déjà lu. Sur une machine rapide, le préchauffage est déjà fini : aucune attente.
#[derive(Default)]
pub struct WarmUps {
    running: std::sync::Mutex<usize>,
    done: std::sync::Condvar,
}

/// Plus longtemps que le délai du préchauffage (60 s) : on n'attend jamais indéfiniment.
const WARM_UP_WAIT: Duration = Duration::from_secs(65);

impl WarmUps {
    fn begin(&self) -> WarmUpGuard<'_> {
        *self.running.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        WarmUpGuard(self)
    }

    /// Rend le temps passé à attendre (zéro s'il n'y avait rien en cours).
    fn wait(&self) -> Duration {
        let started = std::time::Instant::now();
        let guard = self.running.lock().unwrap_or_else(|e| e.into_inner());
        if *guard > 0 {
            let _ = self.done.wait_timeout_while(guard, WARM_UP_WAIT, |running| *running > 0);
            return started.elapsed();
        }
        Duration::ZERO
    }
}

struct WarmUpGuard<'a>(&'a WarmUps);

impl Drop for WarmUpGuard<'_> {
    fn drop(&mut self) {
        let mut running = self.0.running.lock().unwrap_or_else(|e| e.into_inner());
        *running -= 1;
        self.0.done.notify_all();
    }
}

impl Cleaner {
    fn endpoint(&self, settings: &AppSettings) -> Result<Endpoint, ServiceError> {
        // Hors ligne strict : passage obligé de la mise au propre, de la traduction, de la reformulation et du préchauffage. OpenRouter, ou
        // LM Studio / Ollama à une adresse qui n'est pas cet ordinateur : refusé avant de lire une clé ou d'ouvrir une connexion (D4, D6).
        if let Some(message) = scriibe_core::offline::cleanup_refusal(settings) {
            return Err(ServiceError::new(message));
        }
        Ok(match settings.cleanup_engine {
            CleanupEngine::OpenRouter => {
                let key = self.secrets.get(KeyKind::OpenRouter).ok_or_else(|| ServiceError::new("Clé OpenRouter manquante"))?;
                // Laisse OpenRouter choisir le fournisseur le plus réactif pour ce modèle.
                Endpoint {
                    base: scriibe_core::rewrite::OPENROUTER_BASE.into(),
                    key: Some(key),
                    service: "OpenRouter",
                    local: false,
                    extra: object(json!({"provider": {"sort": "latency"}})),
                }
            }
            // reasoning_effort none : sans ça, les modèles « qui réfléchissent » (Gemma 4, Qwen 3) mettent 10 s et renvoient du vide.
            // ttl : LM Studio garde le modèle chargé 30 min après la dernière dictée.
            CleanupEngine::LmStudio => Endpoint {
                base: settings.lm_studio_url.clone(),
                key: None,
                service: "LM Studio",
                local: true,
                extra: object(json!({"reasoning_effort": "none", "ttl": 1800})),
            },
            // Unsloth Desktop : adresse de cet ordinateur obligatoire (même hors du hors ligne strict : la clé ne part jamais ailleurs), clé
            // du magasin du système lue avant toute requête. Réflexion coupée : sans ça, la réponse est lente et peut rester vide.
            CleanupEngine::Unsloth => {
                if let Some(message) = scriibe_core::offline::engine_refusal(settings, CleanupEngine::Unsloth) {
                    return Err(ServiceError::new(message));
                }
                let key = self.secrets.get(KeyKind::Unsloth).ok_or_else(|| ServiceError::new("Clé d'Unsloth Desktop manquante"))?;
                Endpoint {
                    base: settings.unsloth_url.trim_end_matches('/').to_string(),
                    key: Some(key),
                    service: UNSLOTH,
                    local: true,
                    extra: object(json!({"chat_template_kwargs": {"enable_thinking": false}})),
                }
            }
            CleanupEngine::Ollama => Endpoint {
                base: settings.ollama_url.clone(),
                key: None,
                service: "Ollama",
                local: true,
                extra: object(json!({"reasoning_effort": "none", "keep_alive": "30m"})),
            },
            CleanupEngine::None => return Err(ServiceError::new("Aucun moteur de mise au propre : choisis-en un dans {page:engines}")),
            // Le serveur est lancé par l'appli : seul le port change.
            CleanupEngine::LlamaCpp => {
                let port = self.llama.as_ref().map_or(llama::PORT, |s| s.launcher().config().port);
                Endpoint {
                    base: format!("http://127.0.0.1:{port}"),
                    key: None,
                    service: "llama.cpp",
                    local: true,
                    extra: object(json!({"reasoning_effort": "none"})),
                }
            }
        })
    }

    /// Le modèle llama.cpp à lancer : le fichier choisi, ou à défaut le premier repéré.
    pub fn resolved_llama_model(&self, settings: &AppSettings) -> String {
        llama::resolved_model(self.fs.as_ref(), &settings.llama_cpp_model, &(self.llama_models)())
    }

    /// Le modèle tel qu'on l'envoie et l'affiche (llama.cpp : le nom du fichier, pas son chemin).
    pub fn model_label(&self, settings: &AppSettings) -> String {
        if settings.cleanup_engine == CleanupEngine::LlamaCpp {
            settings.cleanup_engine.display_model(&self.resolved_llama_model(settings))
        } else if settings.cleanup_engine == CleanupEngine::Unsloth && settings.unsloth_model.trim().is_empty() {
            // Réglage vide : le modèle chargé dans Unsloth (lu avant l'appel, voir `prepare`).
            self.unsloth.get().unwrap_or_default()
        } else {
            settings.active_cleanup_model().to_string()
        }
    }

    /// llama.cpp : le serveur est démarré (ou redémarré après une longue pause) avant l'appel ; les autres moteurs tournent déjà.
    /// `within` : une dictée n'attend pas plus longtemps un serveur qui ne démarre pas ; le préchauffage attend sans limite.
    fn prepare(&self, ep: &Endpoint, settings: &AppSettings, within: Option<Duration>) -> Result<(), ServiceError> {
        if settings.cleanup_engine == CleanupEngine::Unsloth {
            return self.unsloth_ready(ep, settings).map(|_| ());
        }
        if settings.cleanup_engine != CleanupEngine::LlamaCpp {
            return Ok(());
        }
        let server = self.llama.as_ref().ok_or_else(|| ServiceError::new("llama.cpp n'est pas disponible sur ce système"))?;
        let path = self.resolved_llama_model(settings);
        match within {
            Some(limit) => llama::ensure_running_within(server, &path, limit),
            None => server.ensure_running(&path),
        }
    }

    fn post(&self, ep: &Endpoint, path: &str, body: Value, timeout: Duration) -> Result<Vec<u8>, ServiceError> {
        self.post_with(ep, path, body, timeout, true)
    }

    fn post_with(
        &self,
        ep: &Endpoint,
        path: &str,
        body: Value,
        timeout: Duration,
        follow_redirects: bool,
    ) -> Result<Vec<u8>, ServiceError> {
        let mut request = HttpRequest::post(format!("{}{path}", ep.base), body.to_string().into_bytes(), timeout)
            .header("Content-Type", "application/json");
        // Une requête qui porte une clé ne suit jamais de redirection : elle ne part que vers l'adresse contrôlée.
        if !follow_redirects || (ep.local && ep.key.is_some()) {
            request = request.without_redirects();
        }
        if let Some(key) = &ep.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        if !ep.local {
            request = request.header("X-Title", crate::APP_NAME);
        }
        send(self.http.as_ref(), request, ep.service, ep.local).map_err(|e| unsloth_refused(ep, e))
    }

    /// Unsloth Desktop est ouvert, et le modèle à appeler est connu (celui du réglage, ou celui qui est chargé). Seules requêtes
    /// permises : `GET /api/health` (sans clé), `GET /api/inference/loaded-models` (avec clé), puis le `POST /v1/chat/completions` de
    /// l'appelant. **Jamais** de chargement ni de déchargement : la personne choisit et charge son modèle dans Unsloth.
    fn unsloth_ready(&self, ep: &Endpoint, settings: &AppSettings) -> Result<String, ServiceError> {
        // Délai large : Unsloth Desktop qui charge un modèle ou génère répond lentement, sans être fermé (M-U1).
        let health = HttpRequest::get(format!("{}/api/health", ep.base), Duration::from_secs(8)).without_redirects();
        match self.http.send(health) {
            // Il tourne mais ne répond pas à temps : ce n'est pas « fermé » (le serveur accepte la connexion, ou la ligne se coupe en route).
            Err(e) if is_timeout(&e.0) => {
                return Err(ServiceError::new(
                    "Unsloth Desktop ne répond pas à temps (il charge peut-être un modèle) : réessaie dans un instant",
                ));
            }
            Err(_) => return Err(ServiceError::new("Unsloth Desktop est fermé : ouvre-le et charge un modèle")),
            Ok(r) if !(200..300).contains(&r.status) => {
                return Err(ServiceError { message: format!("Unsloth Desktop : erreur {}", r.status), status: Some(r.status) });
            }
            Ok(_) => {}
        }
        let chosen = settings.unsloth_model.trim();
        if !chosen.is_empty() {
            return Ok(chosen.to_string());
        }
        if let Some(model) = self.unsloth.get() {
            return Ok(model);
        }
        let mut request = HttpRequest::get(format!("{}/api/inference/loaded-models", ep.base), Duration::from_secs(5)).without_redirects();
        if let Some(key) = &ep.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        let data = send(self.http.as_ref(), request, ep.service, true).map_err(|e| unsloth_refused(ep, e))?;
        let json: Value = serde_json::from_slice(&data).unwrap_or(Value::Null);
        match first_loaded_model(&json) {
            Some(model) => {
                self.unsloth.set(&model);
                Ok(model)
            }
            None => Err(ServiceError::new("aucun modèle chargé dans Unsloth Desktop")),
        }
    }

    /// L'état d'Unsloth Desktop pour la page (Réglages → Moteurs) : le modèle chargé, ou la raison pour laquelle il n'y en a pas. Même
    /// lecture que celle d'une dictée ; rien n'est chargé.
    pub fn unsloth_status(&self, settings: &AppSettings) -> Result<String, ServiceError> {
        let as_unsloth = AppSettings { cleanup_engine: CleanupEngine::Unsloth, unsloth_model: String::new(), ..settings.clone() };
        let ep = self.endpoint(&as_unsloth)?;
        self.unsloth.forget();
        self.unsloth_ready(&ep, &as_unsloth)
    }

    /// Demande à Unsloth Desktop de télécharger (si besoin) puis de charger un modèle **du catalogue** (`POST /api/inference/load`).
    /// Rend quand Unsloth a répondu (il peut y mettre plusieurs minutes : l'appelant l'appelle dans un fil et suit l'avancement par
    /// [`Cleaner::unsloth_progress`]). Refusé avant toute requête : hors ligne strict (même pour un modèle déjà téléchargé, Unsloth peut
    /// consulter Hugging Face), adresse qui n'est pas cet ordinateur, clé absente. Le corps vient **uniquement** de la table : aucun dépôt
    /// libre. Jamais de déchargement ni de suppression.
    pub fn unsloth_load(&self, settings: &AppSettings, entry: &CatalogEntry, stamp: &str) -> Result<(), ServiceError> {
        if let Some(message) =
            scriibe_core::offline::outgoing_refusal(settings.strict_offline, scriibe_core::offline::Outgoing::UnslothLoad)
        {
            return Err(ServiceError::new(message));
        }
        let as_unsloth = AppSettings { cleanup_engine: CleanupEngine::Unsloth, ..settings.clone() };
        let ep = self.endpoint(&as_unsloth)?;
        let health = HttpRequest::get(format!("{}/api/health", ep.base), Duration::from_secs(8)).without_redirects();
        match self.http.send(health) {
            Err(e) if is_timeout(&e.0) => {
                return Err(ServiceError::new(
                    "Unsloth Desktop ne répond pas à temps (il charge peut-être un modèle) : réessaie dans un instant",
                ));
            }
            Err(_) => return Err(ServiceError::new("Unsloth Desktop est fermé : ouvre-le, puis recommence.")),
            Ok(r) if !(200..300).contains(&r.status) => {
                return Err(ServiceError { message: format!("Unsloth Desktop : erreur {}", r.status), status: Some(r.status) });
            }
            Ok(_) => {}
        }
        let body = json!({
            "model_path": entry.repo,
            "gguf_variant": entry.variant,
            "max_seq_length": 16384,
            "n_parallel": 1,
            "disable_vision": true,
            "trust_remote_code": false,
            "require_idle": true,
            "alongside": false,
            "load_request_id": format!("scriibe-{}-{stamp}", entry.id),
        });
        let mut request =
            HttpRequest::post(format!("{}/api/inference/load", ep.base), body.to_string().into_bytes(), Duration::from_secs(3600))
                .header("Content-Type", "application/json")
                .without_redirects();
        if let Some(key) = &ep.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        let response = self
            .http
            .send(request)
            .map_err(|_| ServiceError::new("Unsloth Desktop ne répond plus : regarde dans Unsloth Desktop où en est le chargement."))?;
        self.unsloth.forget();
        match response.status {
            200..=299 => Ok(()),
            401 | 403 => Err(ServiceError {
                message: "Clé d'Unsloth Desktop refusée : vérifie-la dans {page:engines}".into(),
                status: Some(response.status),
            }),
            409 => Err(ServiceError {
                message: "Unsloth Desktop répond à une autre demande : réessaie dans un instant.".into(),
                status: Some(409),
            }),
            404 | 405 | 422 => Err(ServiceError {
                message: "Unsloth Desktop ne reconnaît pas la demande (version différente ?) : charge le modèle dans Unsloth Desktop."
                    .into(),
                status: Some(response.status),
            }),
            other => Err(ServiceError {
                message: format!(
                    "Unsloth Desktop n'a pas pu installer {} : {}",
                    entry.name,
                    reason_of(&response.body, ep.key.as_deref(), other)
                ),
                status: Some(other),
            }),
        }
    }

    /// Où en est le chargement demandé (`GET /api/inference/load-progress`). Lecture seule, sur cet ordinateur : permise en hors ligne strict.
    pub fn unsloth_progress(&self, settings: &AppSettings) -> Result<UnslothProgress, ServiceError> {
        let as_unsloth = AppSettings { cleanup_engine: CleanupEngine::Unsloth, ..settings.clone() };
        let ep = self.endpoint(&as_unsloth)?;
        let mut request = HttpRequest::get(format!("{}/api/inference/load-progress", ep.base), Duration::from_secs(5)).without_redirects();
        if let Some(key) = &ep.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        let data = send(self.http.as_ref(), request, ep.service, true).map_err(|e| unsloth_refused(&ep, e))?;
        Ok(parse_progress(&serde_json::from_slice(&data).unwrap_or(Value::Null)))
    }

    /// Ce modèle du catalogue est-il déjà téléchargé par Unsloth (`GET /api/models/cached-gguf`) ? `None` : Unsloth fermé, ou forme de
    /// la réponse inconnue (la page propose alors « Charger (télécharge si besoin) »). Lecture seule, sur cet ordinateur.
    pub fn unsloth_cached(&self, settings: &AppSettings, entry: &CatalogEntry) -> Option<bool> {
        let as_unsloth = AppSettings { cleanup_engine: CleanupEngine::Unsloth, ..settings.clone() };
        let ep = self.endpoint(&as_unsloth).ok()?;
        let mut request = HttpRequest::get(format!("{}/api/models/cached-gguf", ep.base), Duration::from_secs(5)).without_redirects();
        if let Some(key) = &ep.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        let data = send(self.http.as_ref(), request, ep.service, true).ok()?;
        parse_cached(&serde_json::from_slice(&data).ok()?, entry)
    }

    fn complete(&self, messages: &[Message], length: usize, settings: &AppSettings) -> Result<String, ServiceError> {
        let ep = self.endpoint(settings)?;
        self.complete_on(&ep, messages, length, settings, true).map(|content| cleaner::strip(&content))
    }

    /// L'appel au moteur `ep` (déjà choisi, et déjà contrôlé pour la reformulation) ; rend la réponse brute du modèle.
    fn complete_on(
        &self,
        ep: &Endpoint,
        messages: &[Message],
        length: usize,
        settings: &AppSettings,
        follow_redirects: bool,
    ) -> Result<String, ServiceError> {
        if settings.active_cleanup_model().is_empty()
            && !matches!(settings.cleanup_engine, CleanupEngine::LlamaCpp | CleanupEngine::Unsloth)
        {
            return Err(ServiceError::new(format!("Choisis un modèle {} dans Réglages", ep.service)));
        }
        let waited = self.warm_ups.wait();
        if waited >= Duration::from_secs(1) {
            self.log.write(&format!("mise au propre: attente du préchauffage {:.1} s", waited.as_secs_f64()));
        }
        self.prepare(ep, settings, Some(Duration::from_secs(15)))?;
        let mut body = json!({
            "model": self.model_label(settings),
            "temperature": 0,
            "max_tokens": length.max(200),
            "messages": messages.iter().map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
        });
        if let Some(o) = body.as_object_mut() {
            o.extend(ep.extra.clone());
        }
        let timeout = Duration::from_secs(if ep.local { 40 } else { 20 });
        let data = match self.post_with(ep, "/v1/chat/completions", body.clone(), timeout, follow_redirects) {
            // Unsloth : le modèle gardé n'existe plus (déchargé, changé) : relu une fois, sans rien charger.
            Err(e)
                if settings.cleanup_engine == CleanupEngine::Unsloth
                    && settings.unsloth_model.trim().is_empty()
                    && matches!(e.status, Some(400 | 404 | 422)) =>
            {
                self.unsloth.forget();
                let model = self.unsloth_ready(ep, settings)?;
                let mut again = body;
                again["model"] = json!(model);
                self.post_with(ep, "/v1/chat/completions", again, timeout, follow_redirects)?
            }
            other => other?,
        };
        let unreadable = || ServiceError::new(format!("Réponse {} illisible", ep.service));
        let json: Value = serde_json::from_slice(&data).map_err(|_| unreadable())?;
        let choice = json["choices"].get(0).ok_or_else(unreadable)?;
        let content = choice["message"]["content"].as_str().ok_or_else(unreadable)?;
        // Sortie coupée par la limite de jetons : un texte amputé de sa fin ne doit pas passer pour une mise au propre.
        if choice["finish_reason"].as_str() == Some("length") {
            return Err(ServiceError::new(format!("Réponse {} coupée (dictée trop longue, ou modèle qui boucle)", ep.service)));
        }
        Ok(content.to_string())
    }

    /// Reformule la sélection selon la consigne dite sous la touche de commande (chantier 6, étape 4). **Seul point de passage** de la
    /// sélection vers un modèle : juste avant l'appel, l'adresse réellement appelée doit être sur cet ordinateur (boucle locale), ou
    /// l'accord rangé doit valoir pour ce moteur, ce modèle et cette adresse ; sinon rien n'est envoyé. Pas de reprise vers un autre
    /// moteur, pas de second essai, aucune redirection suivie. Le journal ne reçoit que des longueurs et le nom du moteur.
    pub fn rewrite_selection(&self, selection: &str, instruction: &str, settings: &AppSettings) -> Result<String, RewriteError> {
        let length = selection.chars().count();
        if length > rewrite::MAX_SELECTION_CHARS {
            return Err(RewriteError::TooLong);
        }
        let ep = self.endpoint(settings).map_err(RewriteError::Service)?;
        if !self.may_receive_selection(&ep, settings) {
            self.log.write(&format!("reformulation: {} n'est pas sur cet ordinateur et n'a pas d'accord — rien n'est envoyé", ep.service));
            return Err(RewriteError::NotAllowed);
        }
        let messages = rewrite::messages(selection, instruction);
        let raw = self.complete_on(&ep, &messages, length, settings, false).map_err(RewriteError::Service)?;
        let out = rewrite::clean_output(selection, &raw);
        match rewrite::accepts_rewrite(selection, instruction, &out) {
            rewrite::Verdict::Accepted => Ok(out),
            rewrite::Verdict::Unchanged => Err(RewriteError::Unchanged),
            rewrite::Verdict::Rejected(why) => {
                self.log.write(&format!("reformulation: réponse écartée ({why}, {} signes)", out.chars().count()));
                Err(RewriteError::Rejected)
            }
        }
    }

    /// « Reformuler » (C2, tâche 4) : la même voie que [`Self::rewrite_selection`] (mêmes contrôles de l'adresse et de l'accord, mêmes limites,
    /// aucun second essai) avec la consigne fixe de la langue de la phrase dite, puis le garde-fou du registre : si le tutoiement, le
    /// vouvoiement ou une personne (je, nous, on) a changé, la réponse est écartée et la sélection reste telle quelle. Le journal ne
    /// reçoit que les noms des classes de personnes.
    pub fn rephrase_selection(
        &self,
        selection: &str,
        lang: scriibe_core::commands::Lang,
        settings: &AppSettings,
    ) -> Result<String, RewriteError> {
        let out = self.rewrite_selection(selection, rewrite::simple_instruction(lang), settings)?;
        match scriibe_core::register::same_register(lang, selection, &out) {
            Ok(()) => Ok(out),
            Err(change) => {
                self.log.write(&format!("reformulation: réponse écartée (registre : {change})"));
                Err(RewriteError::Register(change))
            }
        }
    }

    /// L'adresse appelée est sur cet ordinateur, ou l'accord rangé vaut exactement pour ce moteur, ce modèle et cette adresse.
    fn may_receive_selection(&self, ep: &Endpoint, settings: &AppSettings) -> bool {
        if rewrite::is_loopback_address(&ep.base) {
            return true;
        }
        let model = self.model_label(settings);
        rewrite::consent_matches(settings)
            && settings
                .rewrite_consent
                .as_ref()
                .is_some_and(|c| c.engine == settings.cleanup_engine && c.address == ep.base && c.model == model && !c.model.is_empty())
    }

    /// Réponse du modèle, sans garde-fou (utilisée telle quelle pour mesurer).
    pub fn rewrite(&self, text: &str, settings: &AppSettings, vocabulary: &[String]) -> Result<String, ServiceError> {
        let messages = cleaner::messages_in(text, vocabulary, &settings.active_profile(), cleaner::PromptLanguage::of(settings.language));
        self.complete(&messages, text.chars().count(), settings)
    }

    /// Dictée mise au propre. Littéral : aucun modèle. Un mode de style écarté par le garde-fou est retenté en Simple, plus fidèle,
    /// avant de coller le texte brut.
    ///
    /// Amusant : la mise au propre se fait en Simple ; le moteur schtroumpf n'est pas encore porté (voir `docs/ECARTS.md`).
    pub fn cleanup(&self, text: &str, settings: &AppSettings, vocabulary: &[String]) -> Result<String, ServiceError> {
        if settings.rewrite_mode == RewriteMode::Literal {
            return Ok(text.to_string());
        }
        let mut settings = settings.clone();
        if settings.rewrite_mode == RewriteMode::Playful {
            settings.rewrite_mode = RewriteMode::Simple;
        }
        let cleaned = self.rewrite(text, &settings, vocabulary)?;
        let profile = settings.active_profile();
        let rewrites = profile.rewrites;
        if cleaner::accepts_in(text, &cleaned, profile.fidelity, settings.language) {
            // Simple tel quel : le modèle ne change que ce qui est permis (ponctuation, accords, nombres…), les mots dictés reviennent
            // sinon (banc du 25/11/2026). Un mode à consigne en plus ou qui reformule garde sa sortie.
            // Pas de contrôle mot à mot pour une langue dont le pack dit `motAMot: false` (l'espagnol : ses listes sont
            // françaises) ; la sortie du modèle est gardée après le garde-fou.
            if profile.is_plain_simple() && scriibe_core::packs::word_check(settings.language.raw()) {
                return Ok(scriibe_core::word_guard::restore_dictated_words(text, &cleaned, vocabulary));
            }
            return Ok(cleaned);
        }
        if rewrites {
            let mut simple = settings.clone();
            simple.rewrite_mode = RewriteMode::Simple;
            simple.custom_mode_id = None;
            let retry = self.rewrite(text, &simple, vocabulary)?;
            if cleaner::accepts_for_mode_in(text, &retry, RewriteMode::Simple, settings.language) {
                return Ok(retry);
            }
        }
        Err(ServiceError::new(cleaner::REWRITE_REJECTED))
    }

    /// Réponse du modèle à la demande de traduction, sans garde-fou.
    pub fn translation(
        &self,
        text: &str,
        language: TranslationLanguage,
        settings: &AppSettings,
        vocabulary: &[String],
    ) -> Result<String, ServiceError> {
        let messages = cleaner::translation_messages(text, language, vocabulary);
        self.complete(&messages, text.chars().count(), settings)
    }

    /// Dictée mise au propre et traduite en un seul appel, puis passée au garde-fou de la traduction. Le mode de reformulation ne
    /// s'applique pas : la traduction se fait toujours dans l'esprit du mode Simple.
    pub fn translate(
        &self,
        text: &str,
        language: TranslationLanguage,
        settings: &AppSettings,
        vocabulary: &[String],
    ) -> Result<String, ServiceError> {
        let out = self.translation(text, language, settings, vocabulary)?;
        if cleaner::accepts_translation_from(text, &out, language, settings.language, self.guesser.as_ref()) {
            Ok(out)
        } else {
            Err(ServiceError::new(cleaner::TRANSLATION_REJECTED))
        }
    }

    /// Prépare le moteur pendant que la personne parle : charge le modèle local, ou ouvre la connexion au cloud. Le préchauffage envoie
    /// le vrai prompt (consigne, exemples, mots du dictionnaire, une dictée factice) : le modèle le lit à ce moment-là, et la vraie
    /// dictée n'a plus que sa propre phrase à lire. `force` : une traduction appelle le modèle même en mode Littéral.
    pub fn warm_up(&self, settings: &AppSettings, force: bool, vocabulary: &[String], translating: Option<TranslationLanguage>) {
        if !(settings.uses_cleanup_model() || force) {
            return;
        }
        let Ok(ep) = self.endpoint(settings) else { return };
        if ep.local {
            let _running = self.warm_ups.begin();
            if let Err(e) = self.prepare(&ep, settings, None) {
                self.log.write(&format!("préchauffage: {} pas prêt ({e})", ep.service));
                return;
            }
            // Unsloth Desktop : aucun appel au modèle d'avance (la santé du serveur et le modèle chargé, lus par `prepare`, suffisent).
            if settings.cleanup_engine == CleanupEngine::Unsloth {
                return;
            }
            let messages = cleaner::warm_up_messages(settings, vocabulary, translating);
            let mut body = json!({
                "model": self.model_label(settings),
                "max_tokens": 1,
                "messages": messages.iter().map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
            });
            if let Some(o) = body.as_object_mut() {
                o.extend(ep.extra.clone());
            }
            if let Err(e) = self.post(&ep, "/v1/chat/completions", body, Duration::from_secs(60)) {
                self.log.write(&format!("préchauffage: {} a refusé ou n'a pas répondu ({e})", ep.service));
            }
        } else {
            let mut request = HttpRequest::get(format!("{}/v1/models", ep.base), Duration::from_secs(5));
            request.method = crate::http::Method::Head;
            let _ = self.http.send(request);
        }
    }

    /// Modèles disponibles dans LM Studio ou Ollama (hors modèles d'« embedding »), ou fichiers GGUF pour llama.cpp.
    pub fn local_models(&self, engine: CleanupEngine, settings: &AppSettings) -> Result<Vec<String>, ServiceError> {
        let base = match engine {
            CleanupEngine::LlamaCpp => return Ok((self.llama_models)()),
            CleanupEngine::LmStudio => &settings.lm_studio_url,
            CleanupEngine::Ollama => &settings.ollama_url,
            _ => return Ok(Vec::new()),
        };
        // Hors ligne strict : la page demande cette liste d'elle-même à l'affichage ; une adresse qui n'est pas cet ordinateur est refusée (D6).
        if let Some(message) = scriibe_core::offline::engine_refusal(settings, engine) {
            return Err(ServiceError::new(message));
        }
        let request = HttpRequest::get(format!("{base}/v1/models"), Duration::from_secs(3));
        let data = send(self.http.as_ref(), request, engine.name(), true)?;
        let json: Value = serde_json::from_slice(&data).unwrap_or(Value::Null);
        let mut ids: Vec<String> = json["data"]
            .as_array()
            .map(|list| {
                list.iter().filter_map(|m| m["id"].as_str().map(str::to_string)).filter(|id| !id.to_lowercase().contains("embed")).collect()
            })
            .unwrap_or_default();
        ids.sort();
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn a_dictation_waits_for_the_warm_up_in_progress_and_not_otherwise() {
        let warm_ups = Arc::new(WarmUps::default());
        assert_eq!(warm_ups.wait(), Duration::ZERO, "rien en cours : aucune attente");
        let background = Arc::clone(&warm_ups);
        let (started, ready) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            let _running = background.begin();
            started.send(()).unwrap();
            // Large : sous charge, le fil de test peut reprendre bien après ce signal, et il doit encore trouver le préchauffage en cours.
            std::thread::sleep(Duration::from_millis(700));
        });
        ready.recv().unwrap();
        let waited = warm_ups.wait();
        worker.join().unwrap();
        assert!(waited >= Duration::from_millis(100), "attend la fin du préchauffage ({waited:?})");
        assert_eq!(warm_ups.wait(), Duration::ZERO, "fini : plus d'attente");
    }
}
