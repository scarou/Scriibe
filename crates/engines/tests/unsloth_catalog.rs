//! Catalogue Unsloth (chantier C2, tâche 3) : télécharger puis charger un modèle de la table par Unsloth Desktop, contre un faux
//! serveur : jamais l'Unsloth réel, jamais le réseau.
//!
//! Règles vérifiées : corps de `load` tiré de la table seulement, clé dans l'en-tête seulement et jamais montrée, hors ligne strict
//! refusé avant toute requête, Unsloth fermé / clé absente / adresse distante arrêtés avant la requête de chargement, messages clairs,
//! et la liste exacte des six chemins permis (`unsloth.rs` garde les trois de la mise au propre).

use scriibe_core::lang::NoGuesser;
use scriibe_core::settings::{AppSettings, CleanupEngine};
use scriibe_core::unsloth_catalog;
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::{HttpRequest, Method};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::runtime::{KeyKind, Secrets};
use scriibe_engines::services::{Cleaner, UnslothPhase};
use scriibe_engines::testing::FakeWorld;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// La clé factice : sa valeur ne doit apparaître nulle part (journal, message d'erreur, corps envoyé).
const KEY: &str = "sk-unsloth-factice-7f3a91";

struct Keys(Option<&'static str>);

impl Secrets for Keys {
    fn get(&self, kind: KeyKind) -> Option<String> {
        (kind == KeyKind::Unsloth).then(|| self.0.map(str::to_string)).flatten()
    }
}

struct NoFiles;

impl FileSystem for NoFiles {
    fn exists(&self, _: &Path) -> bool {
        false
    }
    fn list_dir(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
    fn walk(&self, _: &Path) -> Vec<PathBuf> {
        Vec::new()
    }
}

fn cleaner(world: &Arc<FakeWorld>, key: Option<&'static str>) -> Cleaner {
    let fs: Arc<dyn FileSystem> = Arc::new(NoFiles);
    let launcher = LlamaLauncher::new(fs.clone(), 8179, None, None);
    Cleaner {
        http: world.clone(),
        secrets: Arc::new(Keys(key)),
        log: world.log.clone(),
        guesser: Arc::new(NoGuesser),
        llama: Some(Arc::new(llama::new_server(launcher, world.runtime()))),
        llama_models: Arc::new(Vec::new),
        fs,
        warm_ups: Default::default(),
        unsloth: Default::default(),
    }
}

fn settings() -> AppSettings {
    AppSettings { cleanup_engine: CleanupEngine::Unsloth, ..AppSettings::default() }
}

fn entry() -> &'static unsloth_catalog::CatalogEntry {
    unsloth_catalog::find("qwen3.5-2b").expect("proposé")
}

fn body(request: &HttpRequest) -> Value {
    serde_json::from_slice(&request.body).unwrap()
}

fn header<'a>(request: &'a HttpRequest, name: &str) -> Option<&'a str> {
    request.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

fn calls(world: &Arc<FakeWorld>) -> Vec<String> {
    world
        .requests()
        .iter()
        .map(|r| {
            let method = if r.method == Method::Post { "POST" } else { "GET" };
            format!("{method} {}", r.url.strip_prefix("http://localhost:8888").unwrap_or(&r.url))
        })
        .collect()
}

fn assert_no_leak(world: &Arc<FakeWorld>, errors: &[String]) {
    for line in world.log.lines().iter().chain(errors) {
        assert!(!line.contains(KEY), "la clé fuit : {line}");
    }
}

#[test]
fn loading_sends_exactly_the_body_of_the_table_with_the_key_in_the_header_only() {
    let world = FakeWorld::new();
    world.route_fixed("/api/health", 200, "{}");
    world.route_fixed("/api/inference/load", 200, r#"{"status":"loading"}"#);
    cleaner(&world, Some(KEY)).unsloth_load(&settings(), entry(), "20261216").unwrap();
    assert_eq!(calls(&world), ["GET /api/health", "POST /api/inference/load"]);
    let load = &world.requests()[1];
    assert_eq!(
        body(load),
        json!({
            "model_path": "unsloth/Qwen3.5-2B-GGUF", "gguf_variant": "Q4_K_M", "max_seq_length": 16384, "n_parallel": 1,
            "disable_vision": true, "trust_remote_code": false, "require_idle": true, "alongside": false,
            "load_request_id": "scriibe-qwen3.5-2b-20261216"
        })
    );
    assert_eq!(header(load, "Authorization"), Some(format!("Bearer {KEY}").as_str()));
    assert!(!load.follow_redirects, "une requête qui porte la clé ne suit aucune redirection");
    assert!(!String::from_utf8_lossy(&load.body).contains(KEY));
    assert_no_leak(&world, &[]);
}

#[test]
fn strict_offline_refuses_the_load_before_any_request_even_for_a_cached_model() {
    let world = FakeWorld::new();
    world.route_fixed("/api/health", 200, "{}");
    world.route_fixed("/api/models/cached-gguf", 200, r#"[{"repo_id":"unsloth/Qwen3.5-2B-GGUF"}]"#);
    let strict = AppSettings { strict_offline: true, ..settings() };
    let error = cleaner(&world, Some(KEY)).unsloth_load(&strict, entry(), "x").unwrap_err();
    assert_eq!(error.message, scriibe_core::offline::UNSLOTH_LOAD);
    assert!(world.requests().is_empty(), "aucune requête, pas même la santé");
}

#[test]
fn a_closed_unsloth_a_missing_key_and_a_remote_address_stop_before_the_load_request() {
    let world = FakeWorld::new(); // aucune route : connexion refusée
    let error = cleaner(&world, Some(KEY)).unsloth_load(&settings(), entry(), "x").unwrap_err();
    assert_eq!(error.message, "Unsloth Desktop est fermé : ouvre-le, puis recommence.");
    assert_eq!(calls(&world), ["GET /api/health"]);

    let world = FakeWorld::new();
    let error = cleaner(&world, None).unsloth_load(&settings(), entry(), "x").unwrap_err();
    assert!(error.message.contains("Clé d'Unsloth Desktop manquante"));
    assert!(world.requests().is_empty());

    let world = FakeWorld::new();
    let remote = AppSettings { unsloth_url: "http://192.168.1.20:8888".into(), ..settings() };
    let error = cleaner(&world, Some(KEY)).unsloth_load(&remote, entry(), "x").unwrap_err();
    assert_eq!(error.message, scriibe_core::offline::UNSLOTH_ADDRESS);
    assert!(world.requests().is_empty());
}

#[test]
fn the_answers_of_unsloth_give_clear_messages_and_never_show_the_key() {
    let unknown = "Unsloth Desktop ne reconnaît pas la demande (version différente ?) : charge le modèle dans Unsloth Desktop.";
    for (status, expected) in [
        (409, "Unsloth Desktop répond à une autre demande : réessaie dans un instant."),
        (404, unknown),
        (405, unknown),
        (422, unknown),
        (401, "Clé d'Unsloth Desktop refusée : vérifie-la dans {page:engines}"),
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/api/health", 200, "{}");
        world.route_fixed("/api/inference/load", status, &json!({"detail": KEY}).to_string());
        let error = cleaner(&world, Some(KEY)).unsloth_load(&settings(), entry(), "x").unwrap_err();
        assert_eq!(error.message, expected, "{status}");
        assert_no_leak(&world, &[error.message]);
    }
    // Un échec de téléchargement : la raison d'Unsloth, sur une ligne, 200 signes au plus, sans la clé.
    let world = FakeWorld::new();
    world.route_fixed("/api/health", 200, "{}");
    let long = format!("disque plein\n{KEY} {}", "x".repeat(400));
    world.route_fixed("/api/inference/load", 500, &json!({"detail": long}).to_string());
    let error = cleaner(&world, Some(KEY)).unsloth_load(&settings(), entry(), "x").unwrap_err();
    let reason = error.message.strip_prefix("Unsloth Desktop n'a pas pu installer Qwen3.5 2B : ").expect(&error.message);
    assert!(reason.starts_with("disque plein …") && reason.chars().count() <= 200 && !reason.contains('\n'), "{reason}");
    assert_no_leak(&world, &[error.message]);
}

#[test]
fn the_progress_is_read_in_every_form_unsloth_may_use_and_stays_allowed_in_strict_offline() {
    for (reply_body, phase, done, total) in [
        (r#"{"phase":"downloading","downloaded_bytes":1200,"total_bytes":4200}"#, UnslothPhase::Downloading, 1200, 4200),
        (r#"{"status":"Loading"}"#, UnslothPhase::Loading, 0, 0),
        (r#"{"phase":"ready"}"#, UnslothPhase::Ready, 0, 0),
        (r#"{"state":"error","error":"échec"}"#, UnslothPhase::Failed("échec".into()), 0, 0),
        (r#"{"imprévu":true}"#, UnslothPhase::Unknown, 0, 0),
        ("pas du json", UnslothPhase::Unknown, 0, 0),
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/api/inference/load-progress", 200, reply_body);
        let strict = AppSettings { strict_offline: true, ..settings() };
        let progress = cleaner(&world, Some(KEY)).unsloth_progress(&strict).unwrap();
        assert_eq!((progress.phase, progress.done, progress.total), (phase, done, total), "{reply_body}");
        assert_eq!(calls(&world), ["GET /api/inference/load-progress"]);
    }
}

#[test]
fn the_cached_models_are_read_tolerantly_and_an_unknown_form_gives_no_answer() {
    for (reply_body, expected) in [
        (r#"[{"repo_id":"unsloth/Qwen3.5-2B-GGUF","variant":"Q4_K_M"},{"repo_id":"autre/x"}]"#, Some(true)),
        (r#"{"cached":[{"repo":"unsloth/qwen3.5-2b-gguf"}]}"#, Some(true)),
        (r#"[{"repo_id":"unsloth/Qwen3.5-2B-GGUF","variant":"Q8_0"}]"#, Some(false)),
        ("[]", Some(false)),
        (r#"{"forme":"inconnue"}"#, None),
        ("pas du json", None),
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/api/models/cached-gguf", 200, reply_body);
        assert_eq!(cleaner(&world, Some(KEY)).unsloth_cached(&settings(), entry()), expected, "{reply_body}");
    }
    let world = FakeWorld::new(); // Unsloth fermé
    assert_eq!(cleaner(&world, Some(KEY)).unsloth_cached(&settings(), entry()), None);
}

/// R6 : la liste exacte des six chemins permis ; jamais de déchargement, de suppression ni d'autre route.
#[test]
fn only_the_six_allowed_paths_are_ever_requested() {
    let world = FakeWorld::new();
    world.route_fixed("/api/health", 200, "{}");
    world.route_fixed("/api/inference/loaded-models", 200, r#"[{"model_path":"unsloth/autre"}]"#);
    world.route_fixed("/api/inference/load-progress", 200, r#"{"phase":"ready"}"#);
    world.route_fixed("/api/models/cached-gguf", 200, "[]");
    world.route_fixed("/api/inference/load", 200, "{}");
    world.route_fixed(
        "/v1/chat/completions",
        200,
        r#"{"choices":[{"message":{"content":"Tu peux me résumer ça ?"},"finish_reason":"stop"}]}"#,
    );
    let c = cleaner(&world, Some(KEY));
    let s = settings();
    c.unsloth_status(&s).unwrap();
    c.unsloth_cached(&s, entry());
    c.unsloth_load(&s, entry(), "x").unwrap();
    c.unsloth_progress(&s).unwrap();
    c.cleanup("euh tu peux me résumer ça", &s, &[]).unwrap();
    let allowed = [
        "GET /api/health",
        "GET /api/inference/loaded-models",
        "POST /v1/chat/completions",
        "POST /api/inference/load",
        "GET /api/inference/load-progress",
        "GET /api/models/cached-gguf",
    ];
    let made = calls(&world);
    assert!(made.iter().any(|c| c == "POST /api/inference/load"));
    for call in made {
        assert!(allowed.contains(&call.as_str()), "chemin non permis : {call}");
    }
}
