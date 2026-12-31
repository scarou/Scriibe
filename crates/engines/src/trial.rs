//! Essai d'un moteur avant bascule : un crochet par cycle de vie.
//!
//! - `Server` (`whisper-server`, `llama-server`) : `--help` connaît les options obligatoires, lancement sur un **port de réserve** avec
//!   les modèles réellement configurés, attente de `/health` (llama) ou `/` (whisper), une requête courte, arrêt.
//! - `PerCall` (programme lancé à chaque dictée) : code 0 et texte non vide sur le WAV embarqué, en moins de `CALL_LIMIT`.
//! - `Helper` (compagnon persistant) : une réponse JSON valide au WAV embarqué, en moins de `CALL_LIMIT`.
//!
//! L'essai se fait dans le dossier versionné d'essai, sans toucher au moteur en service, **un moteur à la fois**, après l'arrêt de celui
//! qui tourne (R14 : deux `llama-server` chargés doubleraient la mémoire). L'appelant choisit le moment (aucune dictée en cours).

use crate::http::HttpRequest;
use crate::managed::Lifecycle;
use crate::server::{EngineServer, Launcher, Runtime};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Ports de réserve : jamais ceux du moteur en service (8178, 8179, serveur court), pour que l'essai ne réponde pas à sa place.
pub const RESERVE_WHISPER_PORT: u16 = 8278;
pub const RESERVE_LLAMA_PORT: u16 = 8279;
/// Le port de réserve de l'essai : `preferred` s'il est libre, sinon un port que le système vient de donner. Un port de réserve pris par
/// un autre programme ferait échouer l'essai (ou, pire, répondre à la place du moteur essayé).
pub fn free_port(preferred: u16) -> u16 {
    pick_port(preferred, &|port| std::net::TcpListener::bind(("127.0.0.1", port)).is_ok(), &|| {
        std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).ok().map(|a| a.port())
    })
}

/// `free_port` avec ses deux gestes donnés (essais) : « ce port est-il libre ? » et « donne un port libre ».
pub fn pick_port(preferred: u16, is_free: &dyn Fn(u16) -> bool, any_free: &dyn Fn() -> Option<u16>) -> u16 {
    if is_free(preferred) {
        return preferred;
    }
    any_free().unwrap_or(preferred)
}

/// La fin de la sortie du moteur d'essai gardée dans ce fichier (4 000 octets) : elle explique un échec de démarrage.
fn output_tail(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let start = bytes.len().saturating_sub(4000);
    let text = String::from_utf8_lossy(&bytes[start..]);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// `--help` doit répondre vite.
pub const HELP_LIMIT: Duration = Duration::from_secs(20);
/// N du cadrage : un programme `PerCall` ou `Helper` répond au WAV embarqué en moins de ce temps.
pub const CALL_LIMIT: Duration = Duration::from_secs(30);

/// L'étape où l'essai a échoué (la page la nomme, le journal garde la sortie du moteur).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// `--help` absent, trop lent, ou sans une option obligatoire.
    Help,
    /// Le serveur n'a pas atteint `/health` (ou `/`) dans le délai.
    Start,
    /// La requête courte (ou l'appel `PerCall` / `Helper`) a échoué.
    Request,
}

impl Step {
    pub fn name(self) -> &'static str {
        match self {
            Step::Help => "options (--help)",
            Step::Start => "démarrage",
            Step::Request => "requête d'essai",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrialError {
    pub step: Step,
    pub reason: String,
}

impl std::fmt::Display for TrialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "essai raté à l'étape « {} » : {}", self.step.name(), self.reason)
    }
}

fn fail(step: Step, reason: impl Into<String>) -> TrialError {
    TrialError { step, reason: reason.into() }
}

/// Étape 1 : `program --help` répond (code 0 non exigé : certains programmes sortent avec 1) et cite chaque option obligatoire.
pub fn check_help(rt: &Runtime, program: &Path, required: &[String]) -> Result<(), TrialError> {
    let run = rt
        .spawner
        .run(program, &["--help".to_string()], &[], HELP_LIMIT)
        .map_err(|e| fail(Step::Help, format!("lancement impossible ({e})")))?;
    if run.timed_out {
        return Err(fail(Step::Help, "--help ne répond pas"));
    }
    // Une DLL absente arrête le programme avant qu'il n'écrive quoi que ce soit : sans cela, on lirait « options absentes ».
    if let Some(message) = run.code.and_then(|code| rt.cpp.installed().explains(code)) {
        return Err(fail(Step::Help, message));
    }
    let text = String::from_utf8_lossy(&run.output);
    let missing: Vec<&str> = required.iter().map(String::as_str).filter(|o| !text.contains(o)).collect();
    if !missing.is_empty() {
        return Err(fail(Step::Help, format!("options absentes de --help : {}", missing.join(", "))));
    }
    Ok(())
}

/// Essai `Server` : `--help`, démarrage sur le port de réserve du lanceur avec `model`, puis `request` (port en argument) ; le serveur
/// d'essai est toujours arrêté à la fin.
pub fn server_trial<L: Launcher>(
    rt: &Runtime,
    launcher: L,
    model: &str,
    required: &[String],
    request: impl Fn(&Runtime, u16) -> Result<(), String>,
) -> Result<(), TrialError> {
    let program = launcher.binary().ok_or_else(|| fail(Step::Help, "programme absent du dossier d'essai"))?;
    // R2 : même contrôle que le lancement du serveur, **avant** tout programme exécuté (y compris `--help`, retour manuel ou automatique
    // compris : le dossier précédent n'échappe pas à la marque).
    launcher.verify_binary(&program).map_err(|e| fail(Step::Help, e))?;
    check_help(rt, &program, required)?;
    // Aucun modèle installé (installation neuve) : le serveur ne peut pas démarrer sans lui, l'essai s'arrête aux options. Sans cela,
    // le moteur était refusé et la personne devait deviner qu'il faut d'abord le modèle (essai Windows C7 du 08/12). Le démarrage
    // réel se vérifie à la première dictée, qui dit son échec comme d'habitude.
    if model.is_empty() || !launcher.model_exists(model) {
        rt.log.write("essai: aucun modèle installé, essai réduit aux options (--help) ; le démarrage sera vérifié à la première dictée");
        return Ok(());
    }
    let port = launcher.config().port;
    let log_file = launcher.config().log_file.clone();
    let server = EngineServer::new(launcher, rt.clone());
    let started = server.ensure_running(model);
    let outcome = match started {
        Err(e) => Err(fail(Step::Start, e.to_string())),
        Ok(()) => request(rt, port).map_err(|reason| fail(Step::Request, reason)),
    };
    server.stop();
    // Un essai raté garde au journal ce que le moteur a dit (sans quoi « le moteur s'arrête » ne s'explique pas).
    if let (Err(e), Some(path)) = (&outcome, log_file) {
        if let Some(tail) = output_tail(&path) {
            rt.log.write(&format!("essai: échec à l'étape « {} » ; sortie du moteur ({}) :\n{tail}", e.step.name(), path.display()));
        }
    }
    outcome
}

/// Requête courte de whisper : la transcription du WAV embarqué ; réponse 200 avec un champ `text` (le silence peut donner un texte vide).
pub fn whisper_request(rt: &Runtime, port: u16) -> Result<(), String> {
    let boundary = "scriibe-essai";
    let body = crate::whisper::multipart_body(boundary, &sample_wav(), scriibe_core::settings::DictationLanguage::FR, &[], None);
    let request = HttpRequest::post(format!("http://127.0.0.1:{port}/inference"), body, Duration::from_secs(60))
        .header("Content-Type", format!("multipart/form-data; boundary={boundary}"));
    let response = rt.http.send(request).map_err(|e| e.0)?;
    if response.status != 200 {
        return Err(format!("réponse {}", response.status));
    }
    let json: serde_json::Value = serde_json::from_slice(&response.body).map_err(|_| "réponse illisible".to_string())?;
    json["text"].as_str().map(|_| ()).ok_or_else(|| "réponse sans texte".to_string())
}

/// Requête courte de llama.cpp : une complétion de quelques jetons ; réponse 200 avec un texte non vide.
pub fn llama_request(rt: &Runtime, port: u16) -> Result<(), String> {
    let body =
        serde_json::json!({"messages": [{"role": "user", "content": "Réponds seulement : oui."}], "max_tokens": 8, "temperature": 0});
    let request =
        HttpRequest::post(format!("http://127.0.0.1:{port}/v1/chat/completions"), body.to_string().into_bytes(), Duration::from_secs(120))
            .header("Content-Type", "application/json");
    let response = rt.http.send(request).map_err(|e| e.0)?;
    if response.status != 200 {
        return Err(format!("réponse {}", response.status));
    }
    let json: serde_json::Value = serde_json::from_slice(&response.body).map_err(|_| "réponse illisible".to_string())?;
    let message = &json["choices"][0]["message"];
    let said = [&message["content"], &message["reasoning_content"]].iter().filter_map(|v| v.as_str()).any(|t| !t.trim().is_empty());
    said.then_some(()).ok_or_else(|| "réponse vide".to_string())
}

/// Essai `PerCall` : le programme reçoit le WAV embarqué sur son entrée, sort avec le code 0 et écrit un texte non vide, en moins de
/// `limit`.
pub fn per_call_trial(rt: &Runtime, program: &Path, args: &[String], limit: Duration) -> Result<(), TrialError> {
    let run =
        rt.spawner.run(program, args, &sample_wav(), limit).map_err(|e| fail(Step::Request, format!("lancement impossible ({e})")))?;
    if run.timed_out {
        return Err(fail(Step::Request, format!("pas de réponse en {} s", limit.as_secs())));
    }
    if run.code != Some(0) {
        return Err(fail(Step::Request, format!("code de sortie {:?}", run.code)));
    }
    if String::from_utf8_lossy(&run.output).trim().is_empty() {
        return Err(fail(Step::Request, "texte vide"));
    }
    Ok(())
}

/// Essai `Helper` : le compagnon reçoit le WAV embarqué sur son entrée et répond un objet JSON valide (première ligne), en moins de
/// `limit`.
pub fn helper_trial(rt: &Runtime, program: &Path, args: &[String], limit: Duration) -> Result<(), TrialError> {
    let run =
        rt.spawner.run(program, args, &sample_wav(), limit).map_err(|e| fail(Step::Request, format!("lancement impossible ({e})")))?;
    if run.timed_out {
        return Err(fail(Step::Request, format!("pas de réponse en {} s", limit.as_secs())));
    }
    let text = String::from_utf8_lossy(&run.output);
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
    match serde_json::from_str::<serde_json::Value>(first) {
        Ok(serde_json::Value::Object(_)) => Ok(()),
        _ => Err(fail(Step::Request, "réponse JSON illisible")),
    }
}

/// Ce qu'il faut pour essayer un moteur, selon son cycle de vie.
pub enum Candidate<L: Launcher> {
    Server { launcher: L, model: String, required: Vec<String>, request: fn(&Runtime, u16) -> Result<(), String> },
    PerCall { program: PathBuf, args: Vec<String> },
    Helper { program: PathBuf, args: Vec<String> },
}

impl<L: Launcher> Candidate<L> {
    pub fn lifecycle(&self) -> Lifecycle {
        match self {
            Candidate::Server { .. } => Lifecycle::Server,
            Candidate::PerCall { .. } => Lifecycle::PerCall,
            Candidate::Helper { .. } => Lifecycle::Helper,
        }
    }
}

/// Le crochet d'essai du cycle de vie du moteur.
pub fn try_candidate<L: Launcher>(rt: &Runtime, candidate: Candidate<L>) -> Result<(), TrialError> {
    match candidate {
        Candidate::Server { launcher, model, required, request } => server_trial(rt, launcher, &model, &required, request),
        Candidate::PerCall { program, args } => per_call_trial(rt, &program, &args, CALL_LIMIT),
        Candidate::Helper { program, args } => helper_trial(rt, &program, &args, CALL_LIMIT),
    }
}

/// Le WAV embarqué : une seconde, 16 kHz, mono, 16 bits, un son doux (440 Hz, faible) ; de quoi faire répondre un moteur sans
/// enregistrement de voix dans Scriibe.
pub fn sample_wav() -> Vec<u8> {
    const RATE: u32 = 16_000;
    let samples: Vec<i16> = (0..RATE).map(|i| ((i as f32 * 440.0 * std::f32::consts::TAU / RATE as f32).sin() * 1500.0) as i16).collect();
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}
