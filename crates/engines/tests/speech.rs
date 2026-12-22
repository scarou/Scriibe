//! `SpeechEngine` : whisper.cpp et Deepgram portés sur l'interface commune (C10, tâche 1). Parité : mêmes requêtes, même texte rendu
//! que par `Transcriber::transcribe`, contre un réseau et des processus simulés.

use scriibe_core::settings::{AppSettings, DictationLanguage, TranscriptionEngine};
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::{HttpRequest, HttpResponse};
use scriibe_engines::managed::Lifecycle;
use scriibe_engines::runtime::{KeyKind, Secrets};
use scriibe_engines::services::Transcriber;
use scriibe_engines::speech::{caps_of, DeepgramSpeech, Languages, ModelFormat, SpeechEngine, SpeechRequest, Vocabulary, WhisperSpeech};
use scriibe_engines::testing::FakeWorld;
use scriibe_engines::whisper::{Whisper, WhisperLauncher};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Key(Option<&'static str>);

impl Secrets for Key {
    fn get(&self, kind: KeyKind) -> Option<String> {
        (kind == KeyKind::Deepgram).then(|| self.0.map(str::to_string)).flatten()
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

const MODEL: &str = "/m/ggml-small.bin";

fn whisper_for(world: &Arc<FakeWorld>) -> Arc<Whisper> {
    let program = Path::new("/fake/bin").join(if cfg!(windows) { "whisper-server.exe" } else { "whisper-server" });
    let fs = Arc::new(FakeFs(vec![program, PathBuf::from(MODEL)]));
    let launcher = WhisperLauncher::new(fs, 8178, Some(&std::env::join_paths(["/fake/bin"]).unwrap()));
    Arc::new(Whisper::new(launcher, world.runtime()))
}

fn transcriber(world: &Arc<FakeWorld>, key: Option<&'static str>) -> Transcriber {
    Transcriber {
        http: world.clone(),
        secrets: Arc::new(Key(key)),
        whisper: whisper_for(world),
        detected_whisper_models: Arc::new(|| vec![MODEL.to_string()]),
    }
}

fn whisper_answers(world: &FakeWorld, text: &'static str) {
    world.route("/inference", move |_| Ok(HttpResponse { status: 200, body: json!({"text": text}).to_string().into_bytes() }));
}

fn deepgram_answers(world: &FakeWorld, text: &'static str) {
    world.route("api.deepgram.com", move |_| {
        Ok(HttpResponse {
            status: 200,
            body: json!({"results": {"channels": [{"alternatives": [{"transcript": text}]}]}}).to_string().into_bytes(),
        })
    });
}

fn requests(world: &FakeWorld) -> Vec<HttpRequest> {
    world.requests()
}

fn settings(engine: TranscriptionEngine) -> AppSettings {
    AppSettings { transcription_engine: engine, language: DictationLanguage::FR, ..AppSettings::default() }
}

/// Parité Whisper : par le trait et par `Transcriber`, le même texte et les mêmes requêtes ; le résultat nomme le moteur et le modèle.
#[test]
fn whisper_through_the_trait_sends_the_same_requests_and_returns_the_same_text() {
    let words = vec!["Claude Code".to_string()];
    let s = settings(TranscriptionEngine::Whisper);

    let old_world = FakeWorld::new();
    whisper_answers(&old_world, " [BLANK_AUDIO] Bonjour   le\nmonde ");
    let through_transcriber = transcriber(&old_world, None).transcribe(b"WAVDATA", &s, &words).unwrap();

    let world = FakeWorld::new();
    whisper_answers(&world, " [BLANK_AUDIO] Bonjour   le\nmonde ");
    let whisper = whisper_for(&world);
    let detected = || vec![MODEL.to_string()];
    let engine = WhisperSpeech { whisper: &whisper, detected_models: &detected };
    let result = engine.transcribe(&SpeechRequest { wav: b"WAVDATA", language: s.language, vocabulary: &words, settings: &s }).unwrap();

    assert_eq!(result.text, through_transcriber);
    assert_eq!(result.text, "Bonjour le monde");
    assert_eq!((result.engine, result.model.as_str()), ("whisper", "ggml-small.bin"));
    let (old, new) = (requests(&old_world), requests(&world));
    assert_eq!(old.len(), new.len());
    let (old, new): (Vec<_>, Vec<_>) = (
        old.into_iter().filter(|r| r.url.ends_with("/inference")).collect(),
        new.into_iter().filter(|r| r.url.ends_with("/inference")).collect(),
    );
    assert_eq!(old.len(), 1);
    for (a, b) in old.iter().zip(&new) {
        assert_eq!((&a.method, &a.url), (&b.method, &b.url));
        // Le corps multipart porte une frontière tirée au hasard : on compare les champs, pas les octets.
        let (a, b) = (String::from_utf8_lossy(&a.body).into_owned(), String::from_utf8_lossy(&b.body).into_owned());
        for field in ["WAVDATA", "temperature\"\r\n\r\n0.0", "language\"\r\n\r\nfr", "prompt\"\r\n\r\nClaude Code"] {
            assert_eq!((a.contains(field), b.contains(field)), (true, true), "champ : {field}");
        }
    }
    assert_eq!(world.spawns()[0].args, old_world.spawns()[0].args, "même lancement du serveur");
}

/// Parité Deepgram : même adresse, même en-tête de clé, même texte ; repli sur `nova-2` compris.
#[test]
fn deepgram_through_the_trait_sends_the_same_request_and_returns_the_same_text() {
    let words = vec!["Scriibe".to_string()];
    let s = AppSettings { transcription_model: "nova-3".into(), ..settings(TranscriptionEngine::Deepgram) };

    let old_world = FakeWorld::new();
    deepgram_answers(&old_world, "bonjour à tous");
    let through_transcriber = transcriber(&old_world, Some("secret")).transcribe(b"RIFF", &s, &words).unwrap();

    let world = FakeWorld::new();
    deepgram_answers(&world, "bonjour à tous");
    let key = Key(Some("secret"));
    let engine = DeepgramSpeech { http: world.as_ref(), secrets: &key };
    let result = engine.transcribe(&SpeechRequest { wav: b"RIFF", language: s.language, vocabulary: &words, settings: &s }).unwrap();

    assert_eq!(result.text, through_transcriber);
    assert_eq!((result.engine, result.model.as_str()), ("deepgram", "nova-3"));
    let (old, new) = (requests(&old_world), requests(&world));
    assert_eq!(old.len(), 1);
    assert_eq!((&old[0].method, &old[0].url, &old[0].headers, &old[0].body), (&new[0].method, &new[0].url, &new[0].headers, &new[0].body));
    assert!(new[0].url.contains("keyterm=Scriibe"), "{}", new[0].url);
}

#[test]
fn deepgram_without_a_key_fails_with_the_usual_message_before_any_request() {
    let world = FakeWorld::new();
    let key = Key(None);
    let engine = DeepgramSpeech { http: world.as_ref(), secrets: &key };
    let s = settings(TranscriptionEngine::Deepgram);
    let error = engine.transcribe(&SpeechRequest { wav: b"x", language: s.language, vocabulary: &[], settings: &s }).unwrap_err();
    assert_eq!(error.message, "Clé Deepgram manquante — voir Profil");
    assert!(world.requests().is_empty());
}

/// Les capacités décrivent les comportements aujourd'hui testés en dur (listés dans le cadrage, § « C10 · tâche 1 »).
#[test]
fn capabilities_describe_what_the_hard_coded_checks_say_today() {
    let whisper = caps_of(TranscriptionEngine::Whisper);
    assert_eq!(whisper.vocabulary, Vocabulary::Prompt);
    assert!(whisper.hallucination_guard, "filtre de phrases connues et reprise des boucles : propres à Whisper");
    assert!(whisper.local, "`everything_local`, `offline.rs`");
    assert!(whisper.punctuation, "`skip_applies` : Whisper seulement");
    assert_eq!((whisper.model, whisper.lifecycle, whisper.languages), (ModelFormat::Ggml, Lifecycle::Server, Languages::AutoOrFixed));

    let deepgram = caps_of(TranscriptionEngine::Deepgram);
    assert_eq!(deepgram.vocabulary, Vocabulary::Keyterms);
    assert!(!deepgram.hallucination_guard && !deepgram.local && !deepgram.punctuation);
    assert_eq!(deepgram.model, ModelFormat::None);
}

#[test]
fn the_engines_report_the_capabilities_of_their_setting() {
    let world = FakeWorld::new();
    let whisper = whisper_for(&world);
    let detected = || Vec::new();
    let key = Key(None);
    let engines: [(Box<dyn SpeechEngine + '_>, TranscriptionEngine, &str); 2] = [
        (Box::new(WhisperSpeech { whisper: &whisper, detected_models: &detected }), TranscriptionEngine::Whisper, "whisper"),
        (Box::new(DeepgramSpeech { http: world.as_ref(), secrets: &key }), TranscriptionEngine::Deepgram, "deepgram"),
    ];
    for (engine, setting, id) in engines {
        assert_eq!(engine.id(), id);
        assert_eq!(engine.caps(), caps_of(setting));
    }
}

/// Préchauffage et libération au repos passent par le trait : Whisper les exécute, Deepgram les ignore.
#[test]
fn warm_up_and_release_go_through_the_trait() {
    let world = FakeWorld::new();
    whisper_answers(&world, "");
    let whisper = whisper_for(&world);
    let detected = || vec![MODEL.to_string()];
    let engine = WhisperSpeech { whisper: &whisper, detected_models: &detected };
    let s = settings(TranscriptionEngine::Whisper);
    engine.warm_up(&s).unwrap();
    assert_eq!(world.spawns().len(), 1, "le serveur est démarré par le préchauffage");
    assert!(!engine.release_if_idle(), "pas de limite de repos : rien à libérer");
    whisper.set_idle_limit(Some(std::time::Duration::from_secs(60)));
    world.advance(std::time::Duration::from_secs(61));
    assert!(engine.release_if_idle());
    assert_eq!(world.live_processes(), 0);

    let key = Key(None);
    let deepgram = DeepgramSpeech { http: world.as_ref(), secrets: &key };
    let before = world.requests().len();
    deepgram.warm_up(&s).unwrap();
    assert!(!deepgram.release_if_idle());
    let sent = world.requests();
    assert_eq!(sent.len(), before + 1, "une requête HEAD vers Deepgram, rien d'autre");
    assert_eq!(sent[before].method, scriibe_engines::http::Method::Head);
    assert_eq!(sent[before].url, "https://api.deepgram.com/v1/listen");
}

/// Hors ligne strict (D4) : `Transcriber::warm_up` ne prépare aucune connexion vers Deepgram ; Whisper, local, est préparé.
#[test]
fn strict_offline_prepares_nothing_towards_deepgram_but_still_warms_whisper() {
    let world = FakeWorld::new();
    whisper_answers(&world, "");
    let t = transcriber(&world, Some("secret"));
    let strict = AppSettings { strict_offline: true, ..settings(TranscriptionEngine::Deepgram) };
    t.warm_up(&strict).unwrap();
    assert!(world.requests().is_empty(), "rien envoyé vers Deepgram");
    assert_eq!(t.transcribe(b"x", &strict, &[]).unwrap_err().message, scriibe_core::offline::DEEPGRAM);

    let local = AppSettings { strict_offline: true, ..settings(TranscriptionEngine::Whisper) };
    t.warm_up(&local).unwrap();
    assert_eq!(world.spawns().len(), 1, "Whisper est préparé même hors ligne strict");
}
