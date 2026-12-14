//! « Tester » une version et la veille des nouvelles versions (cadrage C3, tâche 4), dans un monde simulé : aucun réseau, aucun processus réel.

use scriibe_core::settings::DictationLanguage;
use scriibe_engines::compare::{self, LlamaPrompt};
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::{HttpResponse, NetworkError};
use scriibe_engines::llama::LlamaLauncher;
use scriibe_engines::managed::{Binary, Origin};
use scriibe_engines::testing::FakeWorld;
use scriibe_engines::watch::{self, Watch, WatchError};
use scriibe_engines::whisper::WhisperLauncher;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

fn program(version: &str, name: &str) -> PathBuf {
    Path::new("/engines").join(version).join(name)
}

fn fs_with(programs: &[PathBuf]) -> Arc<FakeFs> {
    let mut list = programs.to_vec();
    list.push(PathBuf::from("/m/model.gguf"));
    list.push(PathBuf::from("/m/ggml-base.bin"));
    Arc::new(FakeFs(list))
}

fn llama_launcher(fs: Arc<FakeFs>, program: PathBuf, port: u16) -> LlamaLauncher {
    // Origine « système » : pas de contrôle de somme sur un faux dossier.
    LlamaLauncher::with_binary(fs, port, None, Binary::new(Some((program, Origin::System))))
}

fn prompt(text: &str) -> LlamaPrompt {
    LlamaPrompt { messages: vec![("user".into(), text.into())], max_tokens: 50 }
}

/// Répond à la mise au propre : la durée dépend de la version qui répond (son port), le texte aussi.
fn answer_llama(world: &Arc<FakeWorld>, per_port: Vec<(u16, u64, &'static str)>, calls: Arc<Mutex<Vec<u16>>>) {
    world.route("/v1/chat/completions", move |request| {
        let port: u16 = request.url.strip_prefix("http://127.0.0.1:").unwrap().split('/').next().unwrap().parse().unwrap();
        calls.lock().unwrap().push(port);
        // Le monde simulé tient son verrou pendant la réponse : le temps ne peut pas y avancer (les durées sont à zéro ici).
        let (_, _millis, text) = per_port.iter().find(|(p, _, _)| *p == port).copied().unwrap();
        let body = serde_json::json!({
            "choices": [{"message": {"content": text}, "finish_reason": "stop"}],
            "timings": {"predicted_per_second": 40.0},
        });
        Ok(HttpResponse { status: 200, body: body.to_string().into_bytes() })
    });
}

#[test]
fn the_tested_version_gets_the_same_requests_as_the_one_in_service_and_each_runs_alone() {
    let world = FakeWorld::new();
    let a = program("b1", "llama-server");
    let b = program("b2", "llama-server");
    let fs = fs_with(&[a.clone(), b.clone()]);
    let calls = Arc::new(Mutex::new(Vec::new()));
    answer_llama(&world, vec![(8300, 400, "Bonjour."), (8301, 250, "Bonjour.")], calls.clone());
    let rt = world.runtime();
    let prompts = [prompt("une"), prompt("deux")];
    let warm = prompt("chauffe");

    let first = compare::run_llama(&rt, llama_launcher(fs.clone(), a, 8300), "/m/model.gguf", "model", &warm, &prompts, &|| false).unwrap();
    assert_eq!(world.live_processes(), 0, "la version en service est arrêtée avant la version testée (un seul moteur chargé)");
    let second = compare::run_llama(&rt, llama_launcher(fs, b, 8301), "/m/model.gguf", "model", &warm, &prompts, &|| false).unwrap();
    assert_eq!(world.live_processes(), 0, "aucun serveur d'essai ne reste");

    assert_eq!(first.len(), 2);
    assert_eq!((first[0].millis, second[0].millis), (0, 0), "durées mesurées sur l'horloge simulée, qui n'avance pas pendant une réponse");
    assert_eq!(first[0].speed, Some(40.0));
    assert!(compare::same_text(&first[0], &second[0]));
    // Chaque côté : une chauffe puis deux phrases, rien de plus ; les arguments de lancement sont les mêmes (au port près).
    assert_eq!(*calls.lock().unwrap(), vec![8300, 8300, 8300, 8301, 8301, 8301]);
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 2);
    let strip = |args: &[String]| args.iter().filter(|a| !a.starts_with("83")).cloned().collect::<Vec<_>>();
    assert_eq!(strip(&spawns[0].args), strip(&spawns[1].args), "mêmes options, même modèle");
    // Rien d'autre que le serveur local n'est joint.
    assert!(world.requests().iter().all(|r| r.url.starts_with("http://127.0.0.1:")));
}

#[test]
fn a_dictation_that_starts_stops_the_test_after_the_phrase_in_progress_and_keeps_what_was_measured() {
    let world = FakeWorld::new();
    let a = program("b1", "llama-server");
    let fs = fs_with(std::slice::from_ref(&a));
    let calls = Arc::new(Mutex::new(Vec::new()));
    answer_llama(&world, vec![(8300, 100, "x")], calls.clone());
    let seen = Arc::new(Mutex::new(0usize));
    let counter = seen.clone();
    // « Une dictée commence » après la première phrase.
    let stop = move || {
        let mut n = counter.lock().unwrap();
        *n += 1;
        *n > 1
    };
    let out = compare::run_llama(
        &world.runtime(),
        llama_launcher(fs, a, 8300),
        "/m/model.gguf",
        "model",
        &prompt("chauffe"),
        &[prompt("1"), prompt("2"), prompt("3")],
        &stop,
    )
    .unwrap();
    assert_eq!(out.len(), 1, "résultat partiel : une seule phrase mesurée");
    assert_eq!(world.live_processes(), 0, "le serveur d'essai est arrêté");
}

#[test]
fn a_version_that_does_not_start_is_reported_and_leaves_nothing_running() {
    let world = FakeWorld::new();
    world.set_script(|_| scriibe_engines::testing::Script { exit_with: Some(1), ..Default::default() });
    let a = program("b1", "llama-server");
    let fs = fs_with(std::slice::from_ref(&a));
    let err =
        compare::run_llama(&world.runtime(), llama_launcher(fs, a, 8300), "/m/model.gguf", "model", &prompt("c"), &[prompt("1")], &|| {
            false
        })
        .unwrap_err();
    assert!(!err.is_empty());
    assert_eq!(world.live_processes(), 0);
}

#[test]
fn a_phrase_the_engine_refuses_is_a_failure_of_that_phrase_only() {
    let world = FakeWorld::new();
    let a = program("b1", "llama-server");
    let fs = fs_with(std::slice::from_ref(&a));
    let n = Arc::new(Mutex::new(0));
    world.route("/v1/chat/completions", move |_| {
        let mut n = n.lock().unwrap();
        *n += 1;
        // 1 : chauffe ; 2 : 500 ; 3 : bonne réponse.
        if *n == 2 {
            return Ok(HttpResponse { status: 500, body: Vec::new() });
        }
        Ok(HttpResponse { status: 200, body: br#"{"choices":[{"message":{"content":"ok"},"finish_reason":"stop"}]}"#.to_vec() })
    });
    let out = compare::run_llama(
        &world.runtime(),
        llama_launcher(fs, a, 8300),
        "/m/model.gguf",
        "model",
        &prompt("c"),
        &[prompt("1"), prompt("2")],
        &|| false,
    )
    .unwrap();
    assert_eq!(out[0].error.as_deref(), Some("réponse 500"));
    assert_eq!(out[1].text, "ok");
    assert_eq!(compare::side_summary(&out)["done"], 1);
}

#[test]
fn whisper_is_tested_with_the_recordings_held_in_memory_and_scored_on_the_displayed_words() {
    let world = FakeWorld::new();
    let a = program("v1", "whisper-server");
    let fs = fs_with(std::slice::from_ref(&a));
    let seen_audio = Arc::new(Mutex::new(Vec::new()));
    let log = seen_audio.clone();
    world.route("/inference", move |request| {
        log.lock().unwrap().push(request.body.len());
        Ok(HttpResponse { status: 200, body: br#"{"text": " [BLANK_AUDIO] il faisait beau "}"#.to_vec() })
    });
    let launcher = WhisperLauncher::with_binary(fs, 8400, Binary::new(Some((a, Origin::System))));
    let wav = scriibe_engines::whisper::silent_wav(2.0);
    let out =
        compare::run_whisper(&world.runtime(), launcher, "/m/ggml-base.bin", DictationLanguage::FR, &[wav.clone(), wav.clone()], &|| false)
            .unwrap();
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].text, "il faisait beau", "annotations retirées comme à la dictée");
    assert!(compare::words_right("Il faisait beau ce matin", &out[0].text) < 1.0);
    assert_eq!(seen_audio.lock().unwrap().len(), 3, "une seconde de silence de chauffe, puis les deux prises");
    assert_eq!(world.live_processes(), 0);
}

// ----- Veille -----

fn github(world: &Arc<FakeWorld>) {
    let release = |tag: &str, body: &str| {
        serde_json::json!({"tag_name": tag, "published_at": "2026-12-01T10:00:00Z", "prerelease": false,
                            "html_url": format!("https://github.com/x/y/releases/tag/{tag}"), "body": body,
                            "assets": [{"name": "gros-fichier.zip", "browser_download_url": "https://exemple.invalid/a.zip"}]})
    };
    world.route("ggml-org/llama.cpp/releases/latest", move |_| {
        Ok(HttpResponse { status: 200, body: release("v1.1.1", "Nightly build: [b12977](https://x)").to_string().into_bytes() })
    });
    world.route("ggml-org/llama.cpp/releases?", |_| {
        Ok(HttpResponse { status: 200, body: serde_json::json!([{"tag_name": "b13267", "published_at": "2026-12-12T08:00:00Z", "prerelease": false, "html_url": "https://github.com/ggml-org/llama.cpp/releases/tag/b13267"}]).to_string().into_bytes() })
    });
    world.route("ggml-org/whisper.cpp/releases/latest", |_| {
        Ok(HttpResponse {
            status: 200,
            body: serde_json::json!({"tag_name": "v1.9.5", "html_url": "https://github.com/ggml-org/whisper.cpp/releases/tag/v1.9.5"})
                .to_string()
                .into_bytes(),
        })
    });
    world.route("ggml-org/whisper.cpp/releases?", |_| {
        Ok(HttpResponse {
            status: 200,
            body: serde_json::json!([{"tag_name": "v1.9.5", "html_url": "https://github.com/ggml-org/whisper.cpp/releases/tag/v1.9.5"}])
                .to_string()
                .into_bytes(),
        })
    });
    world.route("unslothai/llama.cpp/releases?", |_| {
        Ok(HttpResponse {
            status: 200,
            body: serde_json::json!([{"tag_name": "b13171", "html_url": "https://github.com/unslothai/llama.cpp/releases/tag/b13171"}])
                .to_string()
                .into_bytes(),
        })
    });
}

#[test]
fn the_watch_reads_the_releases_and_downloads_nothing_nor_writes_anything() {
    let world = FakeWorld::new();
    github(&world);
    let report = Watch::default().check(world.as_ref(), Duration::ZERO, false, false).unwrap();
    assert_eq!(report.llama.stable.as_ref().map(|r| (r.tag.as_str(), r.build.as_deref())), Some(("v1.1.1", Some("b12977"))));
    assert_eq!(report.llama.latest.as_ref().unwrap().tag, "b13267");
    assert_eq!(report.whisper.stable.as_ref().unwrap().tag, "v1.9.5");
    assert_eq!(report.unsloth.latest.as_ref().unwrap().tag, "b13171");
    assert!(report.unsloth.stable.is_none());
    let requests = world.requests();
    assert!(requests.len() <= watch::REQUESTS_PER_CHECK, "au plus {} requêtes ({})", watch::REQUESTS_PER_CHECK, requests.len());
    assert!(requests.iter().all(|r| r.method == scriibe_engines::http::Method::Get), "GET seulement");
    assert!(requests.iter().all(|r| r.url.starts_with("https://api.github.com/repos/")), "l'API des releases seulement : {requests:?}");
    assert!(requests.iter().all(|r| !r.url.contains("browser_download_url") && !r.url.contains("exemple.invalid")), "aucun fichier suivi");
    assert_eq!(world.spawns().len(), 0, "aucun processus");
    // Le résultat sérialisé ne porte aucun lien de téléchargement.
    assert!(!report.to_json().to_string().contains("exemple.invalid"));
}

#[test]
fn in_strict_offline_the_watch_sends_nothing_even_with_a_kept_result() {
    let world = FakeWorld::new();
    github(&world);
    let watch = Watch::default();
    watch.check(world.as_ref(), Duration::ZERO, false, false).unwrap();
    let before = world.requests().len();
    assert_eq!(watch.check(world.as_ref(), Duration::from_secs(10), true, false), Err(WatchError::StrictOffline));
    assert_eq!(watch.check(world.as_ref(), Duration::from_secs(10), true, true), Err(WatchError::StrictOffline));
    assert_eq!(world.requests().len(), before, "0 requête avec l'option cochée");
    let fresh = FakeWorld::new();
    assert_eq!(Watch::default().check(fresh.as_ref(), Duration::ZERO, true, false), Err(WatchError::StrictOffline));
    assert!(fresh.requests().is_empty());
}

#[test]
fn a_second_click_within_the_hour_asks_nothing_unless_refreshed() {
    let world = FakeWorld::new();
    github(&world);
    let watch = Watch::default();
    watch.check(world.as_ref(), Duration::ZERO, false, false).unwrap();
    let first = world.requests().len();
    watch.check(world.as_ref(), Duration::from_secs(3599), false, false).unwrap();
    assert_eq!(world.requests().len(), first, "gardé une heure");
    watch.check(world.as_ref(), Duration::from_secs(3599), false, true).unwrap();
    assert_eq!(world.requests().len(), first * 2, "« Actualiser » refait les requêtes");
    watch.check(world.as_ref(), Duration::from_secs(3599 + 3600), false, false).unwrap();
    assert_eq!(world.requests().len(), first * 3, "au-delà d'une heure, on redemande");
}

#[test]
fn github_refusals_and_a_cut_network_have_their_own_messages() {
    let world = FakeWorld::new();
    world.route("api.github.com", |_| Ok(HttpResponse { status: 403, body: Vec::new() }));
    let err = Watch::default().check(world.as_ref(), Duration::ZERO, false, false).unwrap_err();
    assert_eq!(err, WatchError::RateLimited);
    assert_eq!(err.message(), "GitHub limite les demandes pour le moment : réessaie dans une heure");

    let world = FakeWorld::new();
    world.route("api.github.com", |_| Err(NetworkError("coupé".into())));
    let err = Watch::default().check(world.as_ref(), Duration::ZERO, false, false).unwrap_err();
    assert_eq!(err.message(), "GitHub injoignable (réseau)");

    // Une réponse trop grosse est ignorée, pas lue.
    let world = FakeWorld::new();
    world.route("api.github.com", |_| Ok(HttpResponse { status: 200, body: vec![b' '; watch::MAX_BODY + 1] }));
    assert!(matches!(Watch::default().check(world.as_ref(), Duration::ZERO, false, false), Err(WatchError::Unreadable(_))));
}
