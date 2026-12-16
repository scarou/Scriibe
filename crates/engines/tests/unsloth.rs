//! Unsloth Desktop comme moteur de mise au propre (C3, tâche 5), contre un faux serveur : jamais l'Unsloth réel.
//!
//! Règles vérifiées : adresse de cet ordinateur obligatoire, clé du magasin du système seulement et jamais montrée, seules trois requêtes
//! permises (`GET /api/health`, `GET /api/inference/loaded-models`, `POST /v1/chat/completions`), aucun chargement de modèle, message
//! clair quand Unsloth est fermé (la dictée n'est pas bloquée : l'appelant colle sans mise au propre).

use scriibe_core::lang::NoGuesser;
use scriibe_core::settings::{AppSettings, CleanupEngine};
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::{HttpRequest, HttpResponse, Method};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::runtime::{KeyKind, Secrets};
use scriibe_engines::services::Cleaner;
use scriibe_engines::testing::FakeWorld;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// La clé factice : sa valeur ne doit apparaître nulle part (journal, message d'erreur, réponse).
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

fn reply(content: &str) -> String {
    json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]}).to_string()
}

/// Un Unsloth ouvert avec un modèle chargé.
fn open_unsloth(world: &Arc<FakeWorld>, loaded: &str) {
    world.route_fixed("/api/health", 200, r#"{"status":"healthy"}"#);
    world.route_fixed("/api/inference/loaded-models", 200, &json!([{"model_path": loaded}]).to_string());
    world.route_fixed("/v1/chat/completions", 200, &reply("Tu peux me résumer ça ?"));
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
            let path = r.url.strip_prefix("http://localhost:8888").unwrap_or(&r.url);
            format!("{method} {path}")
        })
        .collect()
}

/// La clé n'est ni dans le journal ni dans le message d'une erreur.
fn assert_no_leak(world: &Arc<FakeWorld>, errors: &[String]) {
    for line in world.log.lines().iter().chain(errors) {
        assert!(!line.contains(KEY), "la clé fuit : {line}");
    }
}

#[test]
fn only_the_three_allowed_requests_are_made_and_the_model_is_never_loaded() {
    let world = FakeWorld::new();
    open_unsloth(&world, "unsloth/gemma-4-E4B-it");
    let c = cleaner(&world, Some(KEY));
    let out = c.cleanup("euh tu peux me résumer ça", &settings(), &[]).unwrap();
    assert_eq!(out, "Tu peux me résumer ça ?");
    assert_eq!(calls(&world), ["GET /api/health", "GET /api/inference/loaded-models", "POST /v1/chat/completions"]);
    // La deuxième dictée garde le modèle 60 s : plus de relecture de `loaded-models`.
    c.cleanup("euh tu peux me résumer ça", &settings(), &[]).unwrap();
    assert_eq!(
        calls(&world)[3..],
        ["GET /api/health", "POST /v1/chat/completions"],
        "le modèle chargé est gardé, rien d'autre n'est demandé à Unsloth"
    );
    let allowed = ["GET /api/health", "GET /api/inference/loaded-models", "POST /v1/chat/completions"];
    assert!(calls(&world).iter().all(|c| allowed.contains(&c.as_str())), "aucun chargement ni déchargement : {:?}", calls(&world));
    assert_no_leak(&world, &[]);
}

#[test]
fn the_chat_request_has_the_expected_shape_and_the_key_goes_only_where_needed() {
    let world = FakeWorld::new();
    open_unsloth(&world, "unsloth/gemma-4-E4B-it");
    let c = cleaner(&world, Some(KEY));
    c.cleanup("euh tu peux me résumer ça", &settings(), &["Claude Code".to_string()]).unwrap();
    let requests = world.requests();
    assert_eq!(header(&requests[0], "Authorization"), None, "la santé du serveur se lit sans clé");
    assert_eq!(header(&requests[1], "Authorization"), Some(format!("Bearer {KEY}").as_str()));
    let chat = &requests[2];
    assert_eq!(chat.url, "http://localhost:8888/v1/chat/completions");
    assert_eq!(header(chat, "Authorization"), Some(format!("Bearer {KEY}").as_str()));
    assert_eq!(header(chat, "X-Title"), None, "service local : pas d'en-tête de cloud");
    assert!(requests.iter().all(|r| !r.follow_redirects), "une requête qui porte la clé ne suit aucune redirection");
    let b = body(chat);
    assert_eq!(b["model"], "unsloth/gemma-4-E4B-it", "le modèle chargé dans Unsloth");
    assert_eq!(b["temperature"], 0);
    assert_eq!(b["chat_template_kwargs"]["enable_thinking"], false);
    assert!(b["max_tokens"].as_u64().unwrap() >= 200);
    assert!(b["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().contains("euh tu peux me résumer ça"));
}

#[test]
fn a_model_chosen_in_the_settings_is_sent_as_is_without_asking_what_is_loaded() {
    let world = FakeWorld::new();
    open_unsloth(&world, "autre/modele");
    let c = cleaner(&world, Some(KEY));
    let chosen = AppSettings { unsloth_model: "unsloth/choisi".into(), ..settings() };
    c.cleanup("euh tu peux me résumer ça", &chosen, &[]).unwrap();
    assert_eq!(calls(&world), ["GET /api/health", "POST /v1/chat/completions"]);
    assert_eq!(body(&world.requests()[1])["model"], "unsloth/choisi");
}

#[test]
fn a_missing_key_stops_before_any_request() {
    let world = FakeWorld::new();
    open_unsloth(&world, "m");
    let c = cleaner(&world, None);
    let err = c.cleanup("euh bonjour", &settings(), &[]).unwrap_err();
    assert_eq!(err.message, "Clé d'Unsloth Desktop manquante");
    assert!(world.requests().is_empty(), "aucune requête sans clé");
}

#[test]
fn a_closed_unsloth_gives_a_clear_message_after_one_health_request() {
    let world = FakeWorld::new(); // aucune route : connexion refusée
    let c = cleaner(&world, Some(KEY));
    let err = c.cleanup("euh bonjour", &settings(), &[]).unwrap_err();
    assert_eq!(err.message, "Unsloth Desktop est fermé : ouvre-le et charge un modèle");
    assert_eq!(calls(&world), ["GET /api/health"], "rien d'autre n'est tenté");
    assert_no_leak(&world, &[err.message]);
}

/// M-U1 : Unsloth Desktop tourne mais répond lentement (il charge un modèle) : le délai dépassé ne se dit pas « fermé ».
#[test]
fn a_slow_unsloth_is_not_reported_as_closed() {
    let world = FakeWorld::new();
    world.route("/api/health", |_| {
        Err(scriibe_engines::http::NetworkError("http://127.0.0.1:8888/api/health: Network Error: timed out reading response".into()))
    });
    let c = cleaner(&world, Some(KEY));
    let err = c.cleanup("euh bonjour", &settings(), &[]).unwrap_err();
    assert!(err.message.starts_with("Unsloth Desktop ne répond pas à temps"), "{}", err.message);
    assert!(!err.message.contains("fermé"));
    assert_eq!(calls(&world), ["GET /api/health"], "rien d'autre n'est tenté");
    // Le délai laissé à la santé est large (8 s) : un serveur occupé a le temps de répondre.
    assert_eq!(world.requests()[0].timeout, std::time::Duration::from_secs(8));
    assert_no_leak(&world, &[err.message]);
}

#[test]
fn no_model_loaded_gives_a_clear_message() {
    let world = FakeWorld::new();
    world.route_fixed("/api/health", 200, "{}");
    world.route_fixed("/api/inference/loaded-models", 200, "[]");
    let c = cleaner(&world, Some(KEY));
    let err = c.cleanup("euh bonjour", &settings(), &[]).unwrap_err();
    assert_eq!(err.message, "aucun modèle chargé dans Unsloth Desktop");
    assert_eq!(calls(&world), ["GET /api/health", "GET /api/inference/loaded-models"], "pas de requête au modèle");
}

#[test]
fn a_refused_key_says_where_to_fix_it_and_never_shows_the_key() {
    for refusing in ["/api/inference/loaded-models", "/v1/chat/completions"] {
        // La première route qui correspond répond : celle qui refuse est posée avant les routes d'un Unsloth ouvert.
        let world = FakeWorld::new();
        world.route_fixed(refusing, 401, &format!(r#"{{"detail":"mauvaise clé {KEY}"}}"#));
        open_unsloth(&world, "m");
        let c = cleaner(&world, Some(KEY));
        let err = c.cleanup("euh bonjour", &settings(), &[]).unwrap_err();
        assert_eq!(err.message, "Clé d'Unsloth Desktop refusée : vérifie-la dans {page:engines}", "{refusing}");
        assert_no_leak(&world, &[err.message.clone(), format!("{err:?}")]);
    }
}

#[test]
fn an_address_that_is_not_this_computer_is_refused_even_without_strict_offline() {
    for url in
        ["http://192.168.1.20:8888", "http://exemple.org:8888", "http://localhost.exemple.org:8888", "http://localhost@exemple.org:8888"]
    {
        let world = FakeWorld::new();
        open_unsloth(&world, "m");
        let c = cleaner(&world, Some(KEY));
        let remote = AppSettings { unsloth_url: url.into(), strict_offline: false, ..settings() };
        let err = c.cleanup("euh bonjour", &remote, &[]).unwrap_err();
        assert!(err.message.starts_with("L'adresse d'Unsloth Desktop doit être celle de cet ordinateur"), "{url} : {}", err.message);
        assert!(world.requests().is_empty(), "{url} : rien n'est envoyé, la clé non plus");
        // Le préchauffage et l'état de la page ne partent pas non plus.
        c.warm_up(&remote, false, &[], None);
        assert!(c.unsloth_status(&remote).is_err());
        assert!(world.requests().is_empty(), "{url}");
    }
}

#[test]
fn local_addresses_are_accepted_in_strict_offline_too() {
    for url in ["http://localhost:8888", "http://127.0.0.1:8888", "http://[::1]:8888"] {
        let world = FakeWorld::new();
        world.route_fixed("/api/health", 200, "{}");
        world.route_fixed("/api/inference/loaded-models", 200, r#"[{"model_path":"m"}]"#);
        world.route_fixed("/v1/chat/completions", 200, &reply("Bonjour."));
        let c = cleaner(&world, Some(KEY));
        let s = AppSettings { unsloth_url: url.into(), strict_offline: true, ..settings() };
        assert_eq!(c.cleanup("euh bonjour", &s, &[]).unwrap(), "Bonjour.", "{url}");
    }
}

#[test]
fn a_model_that_disappeared_is_read_again_once() {
    let world = FakeWorld::new();
    world.route_fixed("/api/health", 200, "{}");
    let asked = Arc::new(AtomicUsize::new(0));
    let counter = asked.clone();
    world.route("/api/inference/loaded-models", move |_| {
        let model = if counter.fetch_add(1, Ordering::SeqCst) == 0 { "ancien" } else { "nouveau" };
        Ok(HttpResponse { status: 200, body: json!([{"model_path": model}]).to_string().into_bytes() })
    });
    world.route("/v1/chat/completions", |request| {
        if body(request)["model"] == "ancien" {
            Ok(HttpResponse { status: 404, body: br#"{"detail":"model not found"}"#.to_vec() })
        } else {
            Ok(HttpResponse { status: 200, body: reply("Bonjour.").into_bytes() })
        }
    });
    let c = cleaner(&world, Some(KEY));
    assert_eq!(c.cleanup("euh bonjour", &settings(), &[]).unwrap(), "Bonjour.");
    let chats: Vec<String> =
        world.requests().iter().filter(|r| r.url.ends_with("/v1/chat/completions")).map(|r| body(r)["model"].to_string()).collect();
    assert_eq!(chats, ["\"ancien\"", "\"nouveau\""], "une seule relecture, puis un seul nouvel essai");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[test]
fn the_warm_up_only_reads_the_server_state() {
    let world = FakeWorld::new();
    open_unsloth(&world, "m");
    let c = cleaner(&world, Some(KEY));
    c.warm_up(&settings(), false, &[], None);
    assert!(!calls(&world).iter().any(|c| c.starts_with("POST")), "aucune requête au modèle pour préchauffer : {:?}", calls(&world));
}

#[test]
fn the_page_status_reads_the_loaded_model_and_loads_nothing() {
    let world = FakeWorld::new();
    open_unsloth(&world, "unsloth/gemma-4-26B");
    let c = cleaner(&world, Some(KEY));
    assert_eq!(c.unsloth_status(&settings()).unwrap(), "unsloth/gemma-4-26B");
    assert_eq!(calls(&world), ["GET /api/health", "GET /api/inference/loaded-models"]);
    let closed = FakeWorld::new();
    let c = cleaner(&closed, Some(KEY));
    assert_eq!(c.unsloth_status(&settings()).unwrap_err().message, "Unsloth Desktop est fermé : ouvre-le et charge un modèle");
}

#[test]
fn the_loaded_model_is_read_from_the_forms_unsloth_may_use() {
    for (reply_body, expected) in [
        (r#"[{"model_path":"a/b"}]"#, "a/b"),
        (r#"[{"id":"c"}]"#, "c"),
        (r#"{"model":"d"}"#, "d"),
        (r#"{"models":[{"model_path":"e"}]}"#, "e"),
        (r#"{"loaded":[{"id":"f"}]}"#, "f"),
        (r#"["g"]"#, "g"),
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/api/health", 200, "{}");
        world.route_fixed("/api/inference/loaded-models", 200, reply_body);
        let c = cleaner(&world, Some(KEY));
        assert_eq!(c.unsloth_status(&settings()).unwrap(), expected, "{reply_body}");
    }
}
