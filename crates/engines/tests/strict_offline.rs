//! Hors ligne strict (chantier menu et hors ligne, tâche 3 ; D4 à D6) : avec le réglage coché, **aucune requête** ne part vers Deepgram,
//! OpenRouter, ni vers LM Studio ou Ollama réglés ailleurs que sur cet ordinateur (réseau simulé : `world.requests()` reste vide) ;
//! réglage décoché, rien ne change.

use scriibe_core::lang::NoGuesser;
use scriibe_core::modes::RewriteMode;
use scriibe_core::offline;
use scriibe_core::rewrite;
use scriibe_core::settings::{AppSettings, CleanupEngine, TranscriptionEngine};
use scriibe_core::translation::TranslationLanguage;
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::{Http, HttpRequest, NetworkError, OfflineGuard};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::runtime::{KeyKind, Secrets};
use scriibe_engines::services::{deepgram, openrouter, Cleaner, RewriteError, Transcriber};
use scriibe_engines::testing::FakeWorld;
use scriibe_engines::whisper::{Whisper, WhisperLauncher};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

struct Keys;

impl Secrets for Keys {
    fn get(&self, _: KeyKind) -> Option<String> {
        Some("cle-secrete".into())
    }
}

struct FakeFs(Vec<PathBuf>);

impl FileSystem for FakeFs {
    fn exists(&self, path: &Path) -> bool {
        self.0.iter().any(|f| f == path)
    }
    fn list_dir(&self, dir: &Path) -> Vec<String> {
        self.0.iter().filter(|f| f.parent() == Some(dir)).filter_map(|f| f.file_name()?.to_str().map(str::to_string)).collect()
    }
    fn walk(&self, root: &Path) -> Vec<PathBuf> {
        self.0.iter().filter(|f| f.starts_with(root)).cloned().collect()
    }
}

fn reply(content: &str) -> String {
    json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]}).to_string()
}

fn cleaner(world: &Arc<FakeWorld>) -> Cleaner {
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let fs: Arc<dyn FileSystem> = Arc::new(FakeFs(vec![PathBuf::from(model)]));
    let launcher = LlamaLauncher::new(fs.clone(), 8179, None, None);
    Cleaner {
        http: world.clone(),
        secrets: Arc::new(Keys),
        log: world.log.clone(),
        guesser: Arc::new(NoGuesser),
        llama: Some(Arc::new(llama::new_server(launcher, world.runtime()))),
        llama_models: Arc::new(move || vec![model.to_string()]),
        fs,
        warm_ups: Default::default(),
        unsloth: Default::default(),
    }
}

fn transcriber(world: &Arc<FakeWorld>) -> Transcriber {
    let launcher = WhisperLauncher::new(Arc::new(FakeFs(Vec::new())), 8178, None);
    Transcriber {
        http: world.clone(),
        secrets: Arc::new(Keys),
        whisper: Arc::new(Whisper::new(launcher, world.runtime())),
        detected_whisper_models: Arc::new(Vec::new),
    }
}

fn strict(settings: AppSettings) -> AppSettings {
    AppSettings { strict_offline: true, ..settings }
}

fn openrouter_settings() -> AppSettings {
    AppSettings { cleanup_engine: CleanupEngine::OpenRouter, cleanup_enabled: true, ..AppSettings::default() }
}

fn lm_studio_at(url: &str) -> AppSettings {
    AppSettings {
        cleanup_engine: CleanupEngine::LmStudio,
        cleanup_enabled: true,
        lm_studio_url: url.into(),
        lm_studio_model: "gemma".into(),
        ..AppSettings::default()
    }
}

fn ollama_at(url: &str) -> AppSettings {
    AppSettings {
        cleanup_engine: CleanupEngine::Ollama,
        cleanup_enabled: true,
        ollama_url: url.into(),
        ollama_model: "qwen".into(),
        ..AppSettings::default()
    }
}

/// Un réseau où tout répond : si une requête partait, elle réussirait, et le test le verrait par `requests()`.
fn open_world() -> Arc<FakeWorld> {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply(CLEANED));
    world.route_fixed("/v1/models", 200, &json!({"data": [{"id": "gemma"}]}).to_string());
    world.route_fixed(
        "api.deepgram.com",
        200,
        &json!({"results": {"channels": [{"alternatives": [{"transcript": "bonjour"}]}]}}).to_string(),
    );
    world.route_fixed("/v1/key", 200, "{}");
    world
}

const TEXT: &str = "bonjour à tous je serai là demain";
const CLEANED: &str = "Bonjour à tous, je serai là demain.";

// MARK: Deepgram

#[test]
fn strict_offline_deepgram_transcription_sends_nothing() {
    let world = open_world();
    let settings = strict(AppSettings { transcription_engine: TranscriptionEngine::Deepgram, ..AppSettings::default() });
    let error = transcriber(&world).transcribe(b"RIFF", &settings, &[]).unwrap_err();
    assert_eq!(error.message, offline::DEEPGRAM);
    assert!(error.message.contains("Whisper"), "le message dit où passer en local");
    assert!(world.requests().is_empty(), "aucune requête : {:?}", world.requests());
    assert!(world.spawns().is_empty(), "pas de repli silencieux sur Whisper");
}

#[test]
fn strict_offline_deepgram_key_test_refused() {
    let world = open_world();
    let error = deepgram::test(world.as_ref(), "cle", &strict(AppSettings::default())).unwrap_err();
    assert_eq!(error.message, offline::DEEPGRAM);
    assert!(world.requests().is_empty());
    // Décoché : le test de clé part comme avant.
    deepgram::test(world.as_ref(), "cle", &AppSettings::default()).unwrap();
    assert_eq!(world.requests().len(), 1);
}

#[test]
fn strict_offline_openrouter_key_test_refused() {
    let world = open_world();
    let error = openrouter::test(world.as_ref(), "cle", &strict(AppSettings::default())).unwrap_err();
    assert_eq!(error.message, offline::OPENROUTER);
    assert!(world.requests().is_empty());
    openrouter::test(world.as_ref(), "cle", &AppSettings::default()).unwrap();
    assert_eq!(world.requests().len(), 1);
}

#[test]
fn unchecked_option_leaves_deepgram_unchanged() {
    let world = open_world();
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Deepgram, ..AppSettings::default() };
    assert_eq!(transcriber(&world).transcribe(b"RIFF", &settings, &[]).unwrap(), "bonjour");
    assert_eq!(world.requests().len(), 1);
    assert!(world.requests()[0].url.starts_with("https://api.deepgram.com/v1/listen?"));
}

// MARK: OpenRouter

#[test]
fn strict_offline_openrouter_cleanup_sends_nothing() {
    let world = open_world();
    let settings = strict(openrouter_settings());
    let error = cleaner(&world).cleanup(TEXT, &settings, &[]).unwrap_err();
    assert_eq!(error.message, offline::OPENROUTER);
    assert!(error.message.contains("llama.cpp"), "le message dit où passer en local");
    assert!(world.requests().is_empty(), "aucune requête : {:?}", world.requests());
}

#[test]
fn strict_offline_openrouter_translate_sends_nothing() {
    let world = open_world();
    let literal = strict(AppSettings { rewrite_mode: RewriteMode::Literal, ..openrouter_settings() });
    let error = cleaner(&world).translate(TEXT, TranslationLanguage::En, &literal, &[]).unwrap_err();
    assert_eq!(error.message, offline::OPENROUTER);
    assert!(world.requests().is_empty());
}

#[test]
fn strict_offline_openrouter_warm_up_sends_nothing() {
    let world = open_world();
    let settings = strict(openrouter_settings());
    let c = cleaner(&world);
    c.warm_up(&settings, false, &[], None);
    c.warm_up(&settings, true, &[], Some(TranslationLanguage::En));
    assert!(world.requests().is_empty(), "ni HEAD ni préchauffage : {:?}", world.requests());
}

#[test]
fn strict_offline_rewrite_selection_ignores_consent() {
    // L'accord de reformulation de la sélection ne lève pas le hors ligne : rien ne part, même avec l'accord en place.
    for base in [openrouter_settings(), lm_studio_at("http://192.168.1.20:1234"), ollama_at("http://nas.local:11434")] {
        let mut settings = strict(base);
        settings.rewrite_consent = rewrite::binding(&settings);
        let world = open_world();
        let result = cleaner(&world).rewrite_selection("SECRET la réunion est annulée", "rends ça plus amical", &settings);
        assert!(matches!(result, Err(RewriteError::Service(_))), "{result:?}");
        assert!(world.requests().is_empty(), "{:?}", world.requests());
    }
}

#[test]
fn unchecked_option_leaves_openrouter_unchanged() {
    let world = open_world();
    let c = cleaner(&world);
    assert_eq!(c.cleanup(TEXT, &openrouter_settings(), &[]).unwrap(), CLEANED);
    assert_eq!(world.requests()[0].url, "https://openrouter.ai/api/v1/chat/completions");
}

// MARK: LM Studio et Ollama (D6)

const REMOTE_ADDRESSES: [&str; 5] = [
    "http://192.168.1.20:1234",
    "http://nas.local:1234",
    "http://127.0.0.1.exemple.org:1234",
    "http://127.0.0.2:1234",
    "https://exemple.org",
];
const LOCAL_ADDRESSES: [&str; 4] = ["http://127.0.0.1:1234", "http://localhost:1234", "http://[::1]:1234", "http://localhost"];

#[test]
fn strict_offline_lm_studio_remote_address_sends_nothing() {
    for url in REMOTE_ADDRESSES {
        let world = open_world();
        let settings = strict(lm_studio_at(url));
        let c = cleaner(&world);
        assert_eq!(c.cleanup(TEXT, &settings, &[]).unwrap_err().message, offline::LM_STUDIO_ADDRESS, "{url}");
        assert_eq!(c.translate(TEXT, TranslationLanguage::En, &settings, &[]).unwrap_err().message, offline::LM_STUDIO_ADDRESS, "{url}");
        c.warm_up(&settings, true, &[], None);
        assert_eq!(c.local_models(CleanupEngine::LmStudio, &settings).unwrap_err().message, offline::LM_STUDIO_ADDRESS, "{url}");
        assert!(world.requests().is_empty(), "{url} : {:?}", world.requests());
    }
}

#[test]
fn strict_offline_ollama_remote_address_sends_nothing() {
    for url in REMOTE_ADDRESSES {
        let world = open_world();
        let settings = strict(ollama_at(url));
        let c = cleaner(&world);
        assert_eq!(c.cleanup(TEXT, &settings, &[]).unwrap_err().message, offline::OLLAMA_ADDRESS, "{url}");
        c.warm_up(&settings, true, &[], None);
        assert_eq!(c.local_models(CleanupEngine::Ollama, &settings).unwrap_err().message, offline::OLLAMA_ADDRESS, "{url}");
        assert!(world.requests().is_empty(), "{url} : {:?}", world.requests());
    }
}

#[test]
fn strict_offline_allows_lm_studio_and_ollama_on_this_computer() {
    for url in LOCAL_ADDRESSES {
        for settings in [strict(lm_studio_at(url)), strict(ollama_at(url))] {
            let world = open_world();
            let c = cleaner(&world);
            assert_eq!(c.cleanup(TEXT, &settings, &[]).unwrap(), CLEANED, "{url}");
            assert_eq!(c.local_models(settings.cleanup_engine, &settings).unwrap(), vec!["gemma"], "{url}");
            assert!(!world.requests().is_empty(), "{url} : la requête locale part");
            assert!(world.requests().iter().all(|r| r.url.starts_with(url)), "{url} : {:?}", world.requests());
        }
    }
}

#[test]
fn strict_offline_other_models_on_this_computer_are_not_touched() {
    // llama.cpp (serveur lancé par Scriibe), aucun moteur, Whisper : jamais refusés par le réglage.
    let world = open_world();
    let c = cleaner(&world);
    let llama = strict(AppSettings { cleanup_engine: CleanupEngine::LlamaCpp, ..AppSettings::default() });
    assert_eq!(c.local_models(CleanupEngine::LlamaCpp, &llama).unwrap(), vec!["/m/gemma-4-E4B-it-Q4_0.gguf"]);
    let none = strict(AppSettings { cleanup_engine: CleanupEngine::None, ..AppSettings::default() });
    assert!(c.local_models(CleanupEngine::None, &none).unwrap().is_empty());
}

#[test]
fn unchecked_option_leaves_a_remote_lm_studio_unchanged() {
    let world = open_world();
    let c = cleaner(&world);
    assert_eq!(c.cleanup(TEXT, &lm_studio_at("http://192.168.1.20:1234"), &[]).unwrap(), CLEANED);
    assert!(world.requests()[0].url.starts_with("http://192.168.1.20:1234/"));
}

// MARK: Garde du réseau (dernier rempart)

#[test]
fn the_offline_guard_refuses_anything_that_leaves_the_computer_and_follows_the_setting_live() {
    let world = open_world();
    let strict_now = Arc::new(AtomicBool::new(true));
    let flag = strict_now.clone();
    let guard = OfflineGuard::new(world.clone(), Arc::new(move || flag.load(Ordering::SeqCst)));
    let get = |url: &str| guard.send(HttpRequest::get(url, Duration::from_secs(1)));

    for url in [
        "https://api.deepgram.com/v1/listen?model=nova-3",
        "https://openrouter.ai/api/v1/models",
        "http://192.168.1.20:1234/v1/models",
        "http://127.0.0.1.exemple.org/v1/models",
        "http://localhost@exemple.org/v1/models",
    ] {
        assert_eq!(get(url).unwrap_err(), NetworkError(offline::CONNECTION.to_string()), "{url}");
    }
    assert!(world.requests().is_empty(), "aucune requête : {:?}", world.requests());

    // Cet ordinateur passe, sans suivre de redirection ; l'adresse peut porter une requête (`?…`).
    assert!(get("http://127.0.0.1:8178/v1/models").is_ok());
    assert!(get("http://localhost:1234/v1/models?x=1").is_ok());
    assert_eq!(world.requests().len(), 2);
    assert!(world.requests().iter().all(|r| !r.follow_redirects), "un serveur local ne renvoie pas vers l'extérieur");

    // Le réglage est relu à chaque requête : décoché pendant une session, la garde devient transparente.
    strict_now.store(false, Ordering::SeqCst);
    assert!(get("https://openrouter.ai/api/v1/models").is_ok());
    assert!(world.requests().last().unwrap().follow_redirects, "décoché : requête inchangée");
}
