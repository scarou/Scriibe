//! Clients Deepgram, Whisper et mise au propre, contre un réseau simulé.

use scriibe_core::lang::NoGuesser;
use scriibe_core::modes::RewriteMode;
use scriibe_core::settings::{AppSettings, CleanupEngine, DictationLanguage, TranscriptionEngine};
use scriibe_core::translation::TranslationLanguage;
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::{HttpRequest, HttpResponse, Method, NetworkError};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::runtime::{KeyKind, NoLog, Secrets};
use scriibe_engines::services::{deepgram, Cleaner, Transcriber};
use scriibe_engines::testing::FakeWorld;
use scriibe_engines::whisper::{self, Whisper, WhisperLauncher};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct Keys {
    deepgram: Option<&'static str>,
    openrouter: Option<&'static str>,
}

impl Secrets for Keys {
    fn get(&self, kind: KeyKind) -> Option<String> {
        match kind {
            KeyKind::Deepgram => self.deepgram,
            KeyKind::OpenRouter => self.openrouter,
            KeyKind::Unsloth => None,
        }
        .map(str::to_string)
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

/// Le programme factice, au nom qu'il a sur ce système (`.exe` sous Windows), dans un dossier du PATH factice.
fn bin(name: &str) -> PathBuf {
    Path::new("/fake/bin").join(if cfg!(windows) { format!("{name}.exe") } else { name.to_string() })
}

fn reply(content: &str) -> String {
    json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]}).to_string()
}

fn cleaner(world: &Arc<FakeWorld>, keys: Keys) -> Cleaner {
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let fs: Arc<dyn FileSystem> = Arc::new(FakeFs(vec![PathBuf::from(model), bin("llama-server")]));
    let launcher = LlamaLauncher::new(fs.clone(), 8179, None, Some(&std::env::join_paths(["/fake/bin"]).unwrap()));
    Cleaner {
        http: world.clone(),
        secrets: Arc::new(keys),
        log: world.log.clone(),
        guesser: Arc::new(NoGuesser),
        llama: Some(Arc::new(llama::new_server(launcher, world.runtime()))),
        llama_models: Arc::new(move || vec![model.to_string()]),
        fs,
        warm_ups: Default::default(),
        unsloth: Default::default(),
    }
}

fn no_keys() -> Keys {
    Keys { deepgram: None, openrouter: None }
}

fn lm_studio() -> AppSettings {
    AppSettings { cleanup_engine: CleanupEngine::LmStudio, ..AppSettings::default() }
}

fn body(request: &HttpRequest) -> Value {
    serde_json::from_slice(&request.body).unwrap()
}

fn header<'a>(request: &'a HttpRequest, name: &str) -> Option<&'a str> {
    request.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

// MARK: Deepgram

#[test]
fn deepgram_url_uses_keyterm_for_nova_3_and_keywords_otherwise() {
    let terms = vec!["Claude Code".to_string(), "  ".to_string(), "to-do".to_string()];
    let nova3 = deepgram::url("nova-3", DictationLanguage::FR, &terms);
    assert_eq!(
        nova3,
        "https://api.deepgram.com/v1/listen?model=nova-3&language=fr&smart_format=true&punctuate=true&keyterm=Claude%20Code&keyterm=to-do"
    );
    let nova2 = deepgram::url("nova-2", DictationLanguage::MULTI, &terms);
    assert!(nova2.contains("language=multi") && nova2.contains("keywords=Claude%20Code%3A2&keywords=to-do%3A2"), "{nova2}");
    let many: Vec<String> = (0..150).map(|i| format!("mot{i}")).collect();
    assert_eq!(deepgram::url("nova-3", DictationLanguage::FR, &many).matches("keyterm=").count(), 100, "100 termes au plus");
}

#[test]
fn deepgram_returns_the_transcript_and_falls_back_to_nova_2_on_400() {
    let world = FakeWorld::new();
    world.route("model=nova-3", |_| Ok(HttpResponse { status: 400, body: Vec::new() }));
    world.route("model=nova-2", |_| {
        Ok(HttpResponse {
            status: 200,
            body: json!({"results": {"channels": [{"alternatives": [{"transcript": "bonjour à tous"}]}]}}).to_string().into_bytes(),
        })
    });
    let text = deepgram::transcribe(world.as_ref(), b"RIFF", "secret", "nova-3", DictationLanguage::FR, &[]).unwrap();
    assert_eq!(text, "bonjour à tous");
    let requests = world.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(header(&requests[0], "Authorization"), Some("Token secret"));
    assert_eq!(header(&requests[0], "Content-Type"), Some("audio/wav"));
    assert_eq!(requests[0].body, b"RIFF");
}

#[test]
fn deepgram_errors_are_explained() {
    let world = FakeWorld::new();
    world.route_fixed("deepgram.com", 401, "");
    assert_eq!(
        deepgram::transcribe(world.as_ref(), b"x", "k", "nova-2", DictationLanguage::FR, &[]).unwrap_err().message,
        "Clé Deepgram refusée"
    );
    let world = FakeWorld::new();
    assert_eq!(
        deepgram::transcribe(world.as_ref(), b"x", "k", "nova-2", DictationLanguage::FR, &[]).unwrap_err().message,
        "Deepgram injoignable (réseau)"
    );
    let world = FakeWorld::new();
    world.route_fixed("deepgram.com", 200, "pas du json");
    assert_eq!(
        deepgram::transcribe(world.as_ref(), b"x", "k", "nova-2", DictationLanguage::FR, &[]).unwrap_err().message,
        "Réponse Deepgram illisible"
    );
    for (status, message) in [(402, "Crédit Deepgram épuisé"), (429, "Deepgram : trop de requêtes"), (500, "Deepgram : erreur 500")] {
        let world = FakeWorld::new();
        world.route_fixed("deepgram.com", status, "");
        assert_eq!(deepgram::test(world.as_ref(), "k", &AppSettings::default()).unwrap_err().message, message);
    }
}

// MARK: Transcription

fn transcriber(world: &Arc<FakeWorld>, keys: Keys, models: &'static [&'static str]) -> Transcriber {
    let mut files = vec![bin("whisper-server")];
    files.extend(models.iter().map(PathBuf::from));
    let launcher = WhisperLauncher::new(Arc::new(FakeFs(files)), 8178, Some(&std::env::join_paths(["/fake/bin"]).unwrap()));
    Transcriber {
        http: world.clone(),
        secrets: Arc::new(keys),
        whisper: Arc::new(Whisper::new(launcher, world.runtime())),
        detected_whisper_models: Arc::new(move || models.iter().map(|m| m.to_string()).collect()),
    }
}

#[test]
fn deepgram_needs_a_key() {
    let world = FakeWorld::new();
    let t = transcriber(&world, no_keys(), &[]);
    assert_eq!(t.transcribe(b"x", &AppSettings::default(), &[]).unwrap_err().message, "Clé Deepgram manquante — voir Profil");
}

#[test]
fn whisper_transcribes_through_the_local_server() {
    let world = FakeWorld::new();
    world.route("/inference", |_| {
        Ok(HttpResponse { status: 200, body: json!({"text": " [BLANK_AUDIO] Bonjour   le\nmonde [Musique] "}).to_string().into_bytes() })
    });
    let t = transcriber(&world, no_keys(), &["/m/ggml-large-v3-turbo.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    let text = t.transcribe(b"WAVDATA", &settings, &["Claude Code".to_string(), String::new()]).unwrap();
    assert_eq!(text, "Bonjour le monde");
    // Le serveur est lancé avec le meilleur modèle repéré, puis interrogé.
    assert_eq!(world.spawns().len(), 1);
    assert_eq!(world.spawns()[0].args[1], "/m/ggml-large-v3-turbo.bin");
    let request = world.requests().into_iter().find(|r| r.url.ends_with("/inference")).unwrap();
    assert_eq!(request.method, Method::Post);
    assert_eq!(request.url, "http://127.0.0.1:8178/inference");
    let content_type = header(&request, "Content-Type").unwrap();
    let boundary = content_type.strip_prefix("multipart/form-data; boundary=").unwrap();
    let text_body = String::from_utf8_lossy(&request.body).into_owned();
    assert!(text_body.starts_with(&format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"")));
    assert!(text_body.contains("WAVDATA"));
    for field in ["response_format\"\r\n\r\njson", "temperature\"\r\n\r\n0.0", "language\"\r\n\r\nfr", "prompt\"\r\n\r\nClaude Code"] {
        assert!(text_body.contains(field), "champ absent : {field}");
    }
    assert!(text_body.ends_with(&format!("--{boundary}--\r\n")));
}

/// Un WAV 16 kHz mono 16 bits de `seconds` secondes de silence.
fn wav_of(seconds: f64) -> Vec<u8> {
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

/// La requête porte-t-elle le champ `audio_ctx` (contexte audio réduit) ?
fn has_audio_ctx(request: &HttpRequest) -> bool {
    String::from_utf8_lossy(&request.body).contains("name=\"audio_ctx\"")
}

/// Les requêtes `/inference` reçues, dans l'ordre.
fn inferences(world: &FakeWorld) -> Vec<HttpRequest> {
    world.requests().into_iter().filter(|r| r.url.ends_with("/inference")).collect()
}

/// Un serveur qui répond `short` quand la requête porte `audio_ctx` et `full` sinon (`Err` : le serveur échoue en plein contexte).
fn route_by_context(world: &FakeWorld, short: &'static str, full: Option<&'static str>) {
    world.route("/inference", move |r| {
        let text = if has_audio_ctx(r) { Some(short) } else { full };
        Ok(match text {
            Some(text) => HttpResponse { status: 200, body: json!({"text": text}).to_string().into_bytes() },
            None => HttpResponse { status: 500, body: Vec::new() },
        })
    });
}

fn whisper_world() -> Arc<FakeWorld> {
    let world = FakeWorld::new();
    world.route("/inference", |_| Ok(HttpResponse { status: 200, body: json!({"text": "Bonjour"}).to_string().into_bytes() }));
    world
}

/// D1 : une prise de 5 s et une de 20 s vont au **même** port, **un seul** processus ; seule la courte porte `audio_ctx=512`.
#[test]
fn a_short_and_a_long_recording_share_one_server_and_only_the_short_one_reduces_the_audio_context() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    assert_eq!(t.transcribe(&wav_of(5.0), &settings, &[]).unwrap(), "Bonjour");
    assert_eq!(t.transcribe(&wav_of(20.0), &settings, &[]).unwrap(), "Bonjour");
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 1, "un seul processus lancé");
    assert!(spawns[0].args.windows(2).any(|w| w == ["--port", "8178"]), "{:?}", spawns[0].args);
    assert!(!spawns[0].args.iter().any(|a| a == "-ac"), "plus de `-ac` au lancement : {:?}", spawns[0].args);
    let calls = inferences(&world);
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|r| r.url == "http://127.0.0.1:8178/inference"), "même port");
    let body = String::from_utf8_lossy(&calls[0].body).to_string();
    assert!(body.contains("name=\"audio_ctx\"\r\n\r\n512\r\n"), "5 s : contexte réduit");
    assert!(!has_audio_ctx(&calls[1]), "20 s : plein contexte");
}

/// D1 : la durée à la limite (9 s) est encore courte ; juste au-dessus, non.
#[test]
fn the_audio_context_is_reduced_up_to_nine_seconds_only() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    t.transcribe(&wav_of(9.0), &settings, &[]).unwrap();
    t.transcribe(&wav_of(9.5), &settings, &[]).unwrap();
    let calls = inferences(&world);
    assert!(has_audio_ctx(&calls[0]) && !has_audio_ctx(&calls[1]));
}

/// D1 : la libération au repos et l'arrêt portent sur l'unique serveur.
#[test]
fn the_only_server_is_released_when_idle_and_stopped_with_the_engine() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    t.transcribe(&wav_of(12.0), &settings, &[]).unwrap();
    t.transcribe(&wav_of(3.0), &settings, &[]).unwrap();
    assert_eq!(world.spawns().len(), 1);
    assert_eq!(world.live_processes(), 1);
    t.whisper.set_idle_limit(Some(std::time::Duration::from_secs(60)));
    world.advance(std::time::Duration::from_secs(61));
    assert!(t.whisper.release_if_idle());
    assert_eq!(world.live_processes(), 0);
    t.transcribe(&wav_of(3.0), &settings, &[]).unwrap();
    assert_eq!(world.live_processes(), 1);
    t.whisper.stop();
    assert_eq!(world.live_processes(), 0);
}

/// D1 : un WAV illisible ne porte pas `audio_ctx`.
#[test]
fn a_recording_of_unknown_length_is_transcribed_in_full_context() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    t.transcribe(b"pas un WAV", &settings, &[]).unwrap();
    let calls = inferences(&world);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].url, "http://127.0.0.1:8178/inference");
    assert!(!has_audio_ctx(&calls[0]));
}

/// D2 : le préchauffage qui vient de démarrer le serveur lui envoie une seconde de silence en contexte réduit, sortie jetée ; le journal ne
/// note que la durée (Whisper invente souvent une phrase sur du silence : ici « Merci d'avoir regardé »).
#[test]
fn warming_up_a_cold_server_sends_one_second_of_silence_and_logs_only_the_duration() {
    let world = FakeWorld::new();
    world.route("/inference", |_| {
        Ok(HttpResponse { status: 200, body: json!({"text": "Merci d'avoir regardé"}).to_string().into_bytes() })
    });
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    t.whisper.warm_up("/m/ggml-small.bin", DictationLanguage::FR).unwrap();
    assert_eq!(world.spawns().len(), 1);
    let calls = inferences(&world);
    assert_eq!(calls.len(), 1, "une seule requête à blanc");
    assert!(has_audio_ctx(&calls[0]));
    let body = &calls[0].body;
    let at = body.windows(4).position(|w| w == b"RIFF").expect("un WAV est envoyé");
    assert_eq!(whisper::wav_seconds(&body[at..]), Some(1.0), "une seconde de silence");
    assert!(!String::from_utf8_lossy(body).contains("name=\"prompt\""), "sans amorce");
    let lines = world.log.lines();
    let blank: Vec<&String> = lines.iter().filter(|l| l.contains("inférence à blanc")).collect();
    assert_eq!(blank.len(), 1, "{lines:?}");
    assert!(blank[0].starts_with("préchauffage: Whisper, inférence à blanc ") && blank[0].ends_with(" s"), "{}", blank[0]);
    assert!(!lines.iter().any(|l| l.contains("Merci")), "le texte rendu n'est jamais écrit : {lines:?}");
}

/// D2 : appui alors que le serveur tourne déjà : aucune requête à blanc.
#[test]
fn warming_up_a_running_server_sends_nothing() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    t.whisper.warm_up("/m/ggml-small.bin", DictationLanguage::FR).unwrap();
    assert_eq!(inferences(&world).len(), 1);
    t.whisper.warm_up("/m/ggml-small.bin", DictationLanguage::FR).unwrap();
    assert_eq!(inferences(&world).len(), 1, "le serveur tournait déjà");
    assert_eq!(world.spawns().len(), 1);
}

/// D2 : appui après la libération au repos : redémarrage, puis une requête à blanc.
#[test]
fn warming_up_after_an_idle_release_restarts_the_server_and_warms_it_again() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    t.whisper.set_idle_limit(Some(std::time::Duration::from_secs(60)));
    t.whisper.warm_up("/m/ggml-small.bin", DictationLanguage::FR).unwrap();
    world.advance(std::time::Duration::from_secs(61));
    assert!(t.whisper.release_if_idle());
    t.whisper.warm_up("/m/ggml-small.bin", DictationLanguage::FR).unwrap();
    assert_eq!(world.spawns().len(), 2);
    assert_eq!(inferences(&world).len(), 2, "une requête à blanc après chaque démarrage");
}

/// D2 : la dictée qui démarre elle-même le serveur ne paie qu'une inférence, la sienne.
#[test]
fn a_dictation_that_starts_the_server_itself_makes_a_single_request() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    t.transcribe(&wav_of(4.0), &settings, &[]).unwrap();
    assert_eq!(inferences(&world).len(), 1);
    assert!(!world.log.lines().iter().any(|l| l.contains("inférence à blanc")));
}

/// D2 : inférence à blanc en échec : une ligne au journal, le préchauffage réussit et la dictée suivante marche.
#[test]
fn a_failed_warm_up_inference_is_logged_and_the_next_dictation_works() {
    let world = FakeWorld::new();
    let calls = Arc::new(Mutex::new(0));
    let seen = calls.clone();
    world.route("/inference", move |_| {
        let mut n = seen.lock().unwrap();
        *n += 1;
        Ok(if *n == 1 {
            HttpResponse { status: 500, body: Vec::new() }
        } else {
            HttpResponse { status: 200, body: json!({"text": "Bonjour"}).to_string().into_bytes() }
        })
    });
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    t.whisper.warm_up("/m/ggml-small.bin", DictationLanguage::FR).unwrap();
    assert!(
        world.log.lines().iter().any(|l| l.starts_with("préchauffage: Whisper, inférence à blanc en échec")),
        "{:?}",
        world.log.lines()
    );
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    assert_eq!(t.transcribe(&wav_of(3.0), &settings, &[]).unwrap(), "Bonjour");
}

const LOOPED: &str = "Une page en HTML me semble un bon compromis. Une page en HTML me semble un bon compromis. Une page en HTML me semble un bon compromis.";

#[test]
fn a_looping_short_take_is_redone_on_the_same_server_in_full_context() {
    let world = FakeWorld::new();
    route_by_context(&world, LOOPED, Some("Une page en HTML me semble un bon compromis."));
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    assert_eq!(t.transcribe(&wav_of(3.4), &settings, &[]).unwrap(), "Une page en HTML me semble un bon compromis.");
    let calls = inferences(&world);
    assert_eq!(calls.iter().map(|r| r.url.as_str()).collect::<Vec<_>>(), ["http://127.0.0.1:8178/inference"; 2], "même serveur");
    assert_eq!(calls.iter().map(has_audio_ctx).collect::<Vec<_>>(), [true, false], "la reprise se fait sans `audio_ctx`");
    assert_eq!(world.spawns().len(), 1, "aucun second serveur");
}

/// Chantier 4 (mot dicté collé plusieurs fois) : « fait » dit seul revient « Fé. Fé. Fé. Fé. » dans le texte brut de
/// Whisper (historique du 13/11, prise de 1,2 s). Avant le correctif, la boucle d'un seul mot échappait à `repeats_itself` (4 mots exigés) : la
/// réponse du serveur court était collée telle quelle au lieu d'être refaite sur le serveur normal.
#[test]
fn a_single_word_looping_on_a_short_take_is_redone_in_full_context() {
    let world = FakeWorld::new();
    route_by_context(&world, "Fé. Fé. Fé. Fé.", Some("Fait."));
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    assert_eq!(t.transcribe(&wav_of(1.2), &settings, &[]).unwrap(), "Fait.");
    assert_eq!(inferences(&world).iter().map(has_audio_ctx).collect::<Vec<_>>(), [true, false]);
}

/// Les boucles réellement relevées dans l'historique (13/11 et 04/11) et au banc (18/11, Whisper court sur un mot synthétique).
#[test]
fn a_short_phrase_repeated_three_times_or_more_is_a_loop() {
    assert!(whisper::repeats_itself("Fé. Fé. Fé. Fé."));
    assert!(whisper::repeats_itself("C'est fait. C'est fait. C'est fait."));
    assert!(whisper::repeats_itself("正\n正\n正\n正\n正\n正"));
}

/// Joue une réponse du serveur court de `said` sur une prise de 1,5 s ; rend le texte final et le nombre de requêtes `/inference`.
fn transcribe_short(said: &'static str) -> (String, usize, usize) {
    let world = FakeWorld::new();
    route_by_context(&world, said, Some("Non."));
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    let got = t.transcribe(&wav_of(1.5), &settings, &[]).unwrap();
    let calls = world.requests().iter().filter(|r| r.url.ends_with("/inference")).count();
    (got, calls, world.spawns().len())
}

/// Une répétition voulue **au milieu** d'un texte n'est pas une boucle : texte intact, une seule transcription, le serveur normal ne
/// démarre pas. (Tâche 2 du chantier fidélité : « Lance yogurt. Lance yogurt. », « C'est fait. C'est fait. » et « Un deux trois. Un
/// deux trois. », qui sont le texte entier dit deux fois, sont refaits : voir `a_wanted_double_comes_back_intact_when_the_normal_server_confirms_it`.)
#[test]
fn a_wanted_short_repetition_is_kept_untouched() {
    for said in ["Très très bien.", "Oui, oui, c'est très très bien.", "Et cetera, et cetera, et puis voilà."] {
        assert_eq!(transcribe_short(said), (said.to_string(), 1, 1), "« {said} » ne doit pas être refait");
    }
}

/// Tâche 2 : les anciens cas « voulus » qui sont le texte entier dit deux fois sont refaits en plein contexte, et reviennent intacts
/// quand le serveur normal les entend de même (rien n'est perdu : une seconde transcription, 0,5 à 2 s).
#[test]
fn a_wanted_double_comes_back_intact_when_the_normal_server_confirms_it() {
    for said in ["Lance yogurt. Lance yogurt.", "C'est fait. C'est fait.", "Un deux trois. Un deux trois.", "Oui, oui."] {
        assert_eq!(transcribe_short_and_confirmed(said), (said.to_string(), 2), "« {said} » doit revenir intact");
    }
}

/// Trois fois de suite, c'est une boucle même si la personne l'a voulue : seconde transcription (coût assumé).
#[test]
fn a_short_phrase_said_three_times_is_redone() {
    assert_eq!(transcribe_short("Non non non"), ("Non.".to_string(), 2, 1), "reprise sur le même serveur");
}

/// Constat du 14/12/2026 sur l'historique réel : la boucle la plus fréquente d'une prise courte n'est pas « Fé. » ×4 mais la phrase
/// entière dite **deux fois** (« Ouvre TextEdit Ouvre TextEdit », 2 s) : 31 dictées de moins de 4 s sur 874 depuis novembre, presque
/// toutes des commandes vocales, que le doublon fait échouer. La limite voulue de `repeats_itself` (deux passages courts restent du
/// texte) les laisse passer. Voulu : une réponse qui n'est **que** la même phrase deux fois est refaite en plein contexte, qui tranche.
/// Corrigé par la tâche 2 du chantier fidélité (`whisper::repeats_itself`).
#[test]
fn a_short_take_that_is_only_one_phrase_said_twice_is_redone() {
    for said in [
        "Ouvre TextEdit Ouvre TextEdit",
        "Lance un slot, Lance un slot.",
        "Ouvrir Brave, ouvrir Brave.",
        "Est-ce un problème ? Est-ce un problème ?",
        "Mon adresse mail, Mon adresse mail,",
        "Lancer TextEdit Lancer TextEdit",
        "Ouvrir, BraveR, Ouvrir, BraveR.",
        "Suivons ta recommandation Suivons ta recommandation",
    ] {
        assert_eq!(transcribe_short(said), ("Non.".to_string(), 2, 1), "« {said} » doit être refait en plein contexte");
    }
}

/// Comme `transcribe_short`, mais le serveur normal confirme ce que le court a dit (la personne l'a bien dit trois fois) : le texte
/// dicté revient intact, après deux transcriptions.
fn transcribe_short_and_confirmed(said: &'static str) -> (String, usize) {
    let world = FakeWorld::new();
    route_by_context(&world, said, Some(said));
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    let got = t.transcribe(&wav_of(1.5), &settings, &[]).unwrap();
    (got, world.requests().iter().filter(|r| r.url.ends_with("/inference")).count())
}

/// M4 : « très très très bien », « ha ha ha » dits exprès sont refaits (trois fois de suite) mais reviennent tels quels quand le
/// serveur normal les entend de même : le texte dicté n'est jamais altéré à tort.
#[test]
fn a_wanted_triple_comes_back_intact_when_the_normal_server_confirms_it() {
    for said in ["Très très très bien.", "Ha ha ha.", "Non non non."] {
        assert_eq!(transcribe_short_and_confirmed(said), (said.to_string(), 2), "« {said} » doit revenir intact");
    }
}

/// Journal : une ligne quand la prise est refaite, sans un mot du texte dicté ; rien quand la réponse est propre.
#[test]
fn a_redone_take_leaves_one_log_line_without_the_dictated_text() {
    let run = |said: &'static str, seconds: f64| {
        let world = FakeWorld::new();
        route_by_context(&world, said, Some("Bonjour."));
        let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
        let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
        t.transcribe(&wav_of(seconds), &settings, &[]).unwrap();
        world.log.lines().into_iter().filter(|l| l.starts_with("whisper: boucle") || l.starts_with("whisper: suite")).collect::<Vec<_>>()
    };
    let looped = run("Secret secret secret secret", 1.5);
    assert_eq!(looped.len(), 1, "{looped:?}");
    assert!(looped[0].contains("boucle vue") && !looped[0].to_lowercase().contains("secret"), "{}", looped[0]);
    let digits = run("3, 2, 3, 4, 5, 6, 7, 8 et 10.", 1.1);
    assert_eq!(digits.len(), 1, "{digits:?}");
    assert!(digits[0].contains("suite de chiffres"), "{}", digits[0]);
    assert!(run("Une phrase tout à fait normale.", 1.5).is_empty());
}

/// Ajout 1 de l'essai du 18/11 : sur une prise de 1 s, Whisper a sorti « 3, 2, 3, 4, 5, 6, 7, 8 et 10. ». La prise est refaite sur le
/// serveur normal ; une suite de chiffres sur une prise plus longue, ou un texte où les nombres ne sont qu'une partie, reste intacte.
#[test]
fn a_run_of_numbers_on_a_very_short_take_is_redone_but_not_on_a_longer_one() {
    const NUMBERS: &str = "3, 2, 3, 4, 5, 6, 7, 8 et 10.";
    let on_take = |said: &'static str, seconds: f64| {
        let world = FakeWorld::new();
        route_by_context(&world, said, Some("Fait."));
        let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
        let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
        let got = t.transcribe(&wav_of(seconds), &settings, &[]).unwrap();
        (got, world.requests().iter().filter(|r| r.url.ends_with("/inference")).count())
    };
    assert_eq!(on_take(NUMBERS, 1.1), ("Fait.".to_string(), 2));
    assert_eq!(on_take(NUMBERS, 4.0), (NUMBERS.to_string(), 1), "une prise de 4 s peut vraiment compter");
    assert_eq!(on_take("1, 2, 3.", 1.1), ("1, 2, 3.".to_string(), 1), "trois nombres : un vrai comptage");
    assert_eq!(on_take("J'ai 3 chats, 2 chiens, 4 poules et 10 lapins.", 1.1).1, 1);
    assert!(whisper::is_number_run(NUMBERS) && !whisper::is_number_run("1, 2, 3") && !whisper::is_number_run("Il y en a 1 2 3 4 5 6"));
}

/// Bornes de `repeats_itself` : 2 ou 3 exemplaires, 3 ou 4 mots, apostrophes, traits d'union, boucle encadrée, sauts de ligne.
#[test]
fn the_edges_of_the_loop_rule() {
    for not_a_loop in [
        // Deux passages au milieu d'un texte, ou à des longueurs inégales : pas le texte entier dit deux fois.
        "Fé. Fé. Fait.",
        "Fait. Fé. Fé.",
        "C'est fait. C'est fait. Merci.",
        "Fé. Fait. Fé.",
        // Le début d'une troisième copie compte seulement s'il va jusqu'à la fin du texte (boucle coupée), pas au milieu d'une phrase.
        "Il y a il y a il pleut",
        "ありがとうありがとうございます",
        "はいはい、ありがとう",
        "C’est-à-dire, c’est-à-dire que oui",
        "L’un l’autre, l’un l’autre aussi",
        "Un deux trois. Un deux quatre.",
    ] {
        assert!(!whisper::repeats_itself(not_a_loop), "« {not_a_loop} » n'est pas une boucle");
    }
    for a_loop in [
        // Tâche 2 : le texte entier est le même passage deux fois (un mot ou plus).
        "Fé. Fé.",
        "C'est fait. C'est fait.",
        "Fé. Fait. Fé. Fait.",
        "Ouvre TextEdit Ouvre TextEdit",
        "ありがとうありがとう",
        "はいはい",
        "の\nの",
        "C’est-à-dire, c’est-à-dire",
        "L’un l’autre, l’un l’autre",
        "Alors fé fé fé merci",
        "の\nの\nの",
        "C’est fait. C’est fait. C’est fait.",
        "Fé - Fé - Fé",
        "Une page en HTML. Une page en HTML.",
        // Boucle coupée en son milieu par la limite de Whisper : deux passages complets puis le début d'un troisième.
        "C'est fait. C'est fait. C'est",
        "Fé. Fait. Fé. Fait. Fé",
        "C'est bien fait. C'est bien fait. C'est bien",
        // Motif alterné : trois fois, c'est une boucle.
        "Fé. Fait. Fé. Fait. Fé. Fait.",
        // Écritures sans espace : un caractère par mot, deux caractères valant un mot (chantier 4, M1).
        "ありがとうありがとうありがとう",
        "正正正正正正",
        "ありがとうございますありがとうございます",
        "は い はい はい はい",
    ] {
        assert!(whisper::repeats_itself(a_loop), "« {a_loop} » est une boucle");
    }
}

#[test]
fn a_clean_answer_from_the_short_server_is_not_redone() {
    let world = whisper_world();
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    t.transcribe(&wav_of(3.4), &settings, &[]).unwrap();
    assert_eq!(world.requests().iter().filter(|r| r.url.ends_with("/inference")).count(), 1);
    assert_eq!(world.spawns().len(), 1, "le serveur normal ne démarre pas pour rien");
}

#[test]
fn a_looping_answer_is_kept_when_the_full_context_retry_fails() {
    let world = FakeWorld::new();
    route_by_context(&world, LOOPED, None);
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    assert_eq!(t.transcribe(&wav_of(3.4), &settings, &[]).unwrap(), LOOPED);
}

#[test]
fn a_long_recording_is_never_redone_even_if_it_repeats() {
    let world = FakeWorld::new();
    world.route("/inference", |_| Ok(HttpResponse { status: 200, body: json!({"text": LOOPED}).to_string().into_bytes() }));
    let t = transcriber(&world, no_keys(), &["/m/ggml-small.bin"]);
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
    t.transcribe(&wav_of(12.0), &settings, &[]).unwrap();
    assert_eq!(world.requests().iter().filter(|r| r.url.ends_with("/inference")).count(), 1);
}

#[test]
fn a_phrase_said_twice_in_a_row_is_a_loop_but_a_short_echo_is_not() {
    assert!(whisper::repeats_itself(LOOPED));
    assert!(whisper::repeats_itself("Je ne sais pas, JE NE SAIS PAS !"));
    assert!(whisper::repeats_itself("Voilà. Ces questions sont valables aussi. Ces questions sont valables aussi."));
    assert!(!whisper::repeats_itself("Oui, oui, c'est très très bien."));
    assert!(!whisper::repeats_itself("Une page en HTML me semble un bon compromis."));
    assert!(!whisper::repeats_itself("Un deux trois quatre un deux trois cinq."));
    assert!(!whisper::repeats_itself(""));
}

#[test]
fn the_length_of_a_wav_is_read_from_its_header() {
    assert_eq!(whisper::wav_seconds(&wav_of(2.0)), Some(2.0));
    assert_eq!(whisper::wav_seconds(&wav_of(0.0)), Some(0.0));
    assert_eq!(whisper::wav_seconds(b"RIFF"), None);
    assert_eq!(whisper::wav_seconds(&[0u8; 100]), None);
    // Un en-tête de flux annonce une taille démesurée : seul ce qui est reçu compte.
    let mut stream = wav_of(1.0);
    stream[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(whisper::wav_seconds(&stream), Some(1.0));
}

#[test]
fn whisper_language_multi_is_sent_as_auto_and_no_prompt_without_words() {
    let body = whisper::multipart_body("B", b"x", DictationLanguage::MULTI, &[], None);
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains("name=\"language\"\r\n\r\nauto"));
    assert!(!text.contains("name=\"prompt\""));
}

#[test]
fn whisper_clean_removes_annotations() {
    assert_eq!(whisper::clean("[Musique] Salut  [rires]\ttout   le monde\n"), "Salut tout le monde");
    assert_eq!(whisper::clean("[BLANK_AUDIO]"), "");
}

// MARK: Mise au propre

#[test]
fn lm_studio_request_has_the_expected_shape() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Tu peux me résumer ça ?"));
    let c = cleaner(&world, no_keys());
    let out = c.cleanup("euh tu peux me résumer ça", &lm_studio(), &["Claude Code".to_string()]).unwrap();
    assert_eq!(out, "Tu peux me résumer ça ?");
    let requests = world.requests();
    let r = &requests[0];
    assert_eq!(r.url, "http://127.0.0.1:1234/v1/chat/completions");
    assert_eq!(header(r, "Content-Type"), Some("application/json"));
    assert_eq!(header(r, "Authorization"), None);
    assert_eq!(header(r, "X-Title"), None);
    let b = body(r);
    assert_eq!(b["model"], "google/gemma-4-e4b");
    assert_eq!(b["temperature"], 0);
    assert_eq!(b["max_tokens"], 200, "au moins 200 jetons");
    assert_eq!(b["reasoning_effort"], "none");
    assert_eq!(b["ttl"], 1800);
    let messages = b["messages"].as_array().unwrap();
    assert_eq!(messages[0]["role"], "system");
    assert!(messages[0]["content"].as_str().unwrap().contains("Claude Code"));
    assert!(messages.last().unwrap()["content"].as_str().unwrap().starts_with("<dictée>\neuh tu peux me résumer ça\n</dictée>"));
}

#[test]
fn simple_mode_gets_dictated_words_back_but_keeps_agreements() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Cela marche, les fiches sont prêtes."));
    let c = cleaner(&world, no_keys());
    let out = c.cleanup("ça marche les fiches est prêt", &lm_studio(), &[]).unwrap();
    assert_eq!(out, "Ça marche, les fiches sont prêtes.");
}

#[test]
fn max_tokens_follows_a_long_dictation() {
    let world = FakeWorld::new();
    let long = "mot ".repeat(400);
    world.route("/v1/chat/completions", move |_| Ok(HttpResponse { status: 200, body: reply("Mot.").into_bytes() }));
    let c = cleaner(&world, no_keys());
    let _ = c.rewrite(&long, &lm_studio(), &[]);
    assert_eq!(body(&world.requests()[0])["max_tokens"], long.chars().count());
}

#[test]
fn openrouter_needs_a_key_and_sends_it() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Bonjour tout le monde."));
    let settings = AppSettings::default();
    let without = cleaner(&world, no_keys());
    assert_eq!(without.cleanup("bonjour tout le monde", &settings, &[]).unwrap_err().message, "Clé OpenRouter manquante");
    let with = cleaner(&world, Keys { deepgram: None, openrouter: Some("sk-or") });
    assert_eq!(with.cleanup("bonjour tout le monde", &settings, &[]).unwrap(), "Bonjour tout le monde.");
    let r = &world.requests()[0];
    assert_eq!(r.url, "https://openrouter.ai/api/v1/chat/completions");
    assert_eq!(header(r, "Authorization"), Some("Bearer sk-or"));
    assert_eq!(header(r, "X-Title"), Some("Scriibe"));
    assert_eq!(body(r)["provider"]["sort"], "latency");
    assert_eq!(body(r)["model"], "anthropic/claude-haiku-4.5");
}

#[test]
fn engine_none_and_literal_mode_never_call_a_model() {
    let world = FakeWorld::new();
    let c = cleaner(&world, no_keys());
    let none = AppSettings { cleanup_engine: CleanupEngine::None, ..AppSettings::default() };
    assert!(c.rewrite("x", &none, &[]).unwrap_err().message.starts_with("Aucun moteur de mise au propre"));
    let literal = AppSettings { rewrite_mode: RewriteMode::Literal, ..lm_studio() };
    assert_eq!(c.cleanup("tel quel", &literal, &[]).unwrap(), "tel quel");
    assert!(world.requests().is_empty());
}

#[test]
fn an_answer_is_rejected_by_the_guard() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("La capitale de l'Australie est Canberra."));
    let c = cleaner(&world, no_keys());
    let error = c.cleanup("Quelle est la capitale de l'Australie ?", &lm_studio(), &[]).unwrap_err();
    assert_eq!(error.message, "Reformulation écartée");
    assert_eq!(world.requests().len(), 1, "Simple ne réessaie pas");
}

#[test]
fn a_rejected_style_mode_is_retried_in_simple() {
    let world = FakeWorld::new();
    let calls = Arc::new(Mutex::new(0));
    let counter = calls.clone();
    world.route("/v1/chat/completions", move |_| {
        let mut n = counter.lock().unwrap();
        *n += 1;
        let content = if *n == 1 { "La capitale de l'Australie est Canberra." } else { "Quelle est la capitale de l'Australie ?" };
        Ok(HttpResponse { status: 200, body: reply(content).into_bytes() })
    });
    let c = cleaner(&world, no_keys());
    let settings = AppSettings { rewrite_mode: RewriteMode::Formal, ..lm_studio() };
    let out = c.cleanup("Quelle est la capitale de l'Australie ?", &settings, &[]).unwrap();
    assert_eq!(out, "Quelle est la capitale de l'Australie ?");
    let requests = world.requests();
    assert_eq!(requests.len(), 2);
    // Le second essai est en Simple : sa consigne n'a pas de phrase de style.
    let system = |i: usize| body(&requests[i])["messages"][0]["content"].as_str().unwrap().to_string();
    assert!(system(0).contains("- Style :") && !system(1).contains("- Style :"));
}

#[test]
fn playful_mode_is_cleaned_in_simple_for_now() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Bonjour tout le monde."));
    let c = cleaner(&world, no_keys());
    let settings = AppSettings { rewrite_mode: RewriteMode::Playful, ..lm_studio() };
    assert_eq!(c.cleanup("bonjour tout le monde", &settings, &[]).unwrap(), "Bonjour tout le monde.");
    assert!(!body(&world.requests()[0])["messages"][0]["content"].as_str().unwrap().contains("- Style :"));
}

#[test]
fn a_truncated_or_unreadable_reply_is_an_error() {
    let world = FakeWorld::new();
    let c = cleaner(&world, no_keys());
    world.route_fixed(
        "/v1/chat/completions",
        200,
        &json!({"choices": [{"message": {"content": "Bonj"}, "finish_reason": "length"}]}).to_string(),
    );
    assert_eq!(
        c.rewrite("x", &lm_studio(), &[]).unwrap_err().message,
        "Réponse LM Studio coupée (dictée trop longue, ou modèle qui boucle)"
    );
    let world = FakeWorld::new();
    let c = cleaner(&world, no_keys());
    world.route_fixed("/v1/chat/completions", 200, "{}");
    assert_eq!(c.rewrite("x", &lm_studio(), &[]).unwrap_err().message, "Réponse LM Studio illisible");
}

#[test]
fn service_errors_are_explained_in_french() {
    let world = FakeWorld::new();
    let c = cleaner(&world, no_keys());
    assert_eq!(c.rewrite("x", &lm_studio(), &[]).unwrap_err().message, "LM Studio ne répond pas — lance-le sur cet ordinateur");
    let ollama = AppSettings { cleanup_engine: CleanupEngine::Ollama, ollama_model: "qwen".into(), ..AppSettings::default() };
    assert_eq!(c.rewrite("x", &ollama, &[]).unwrap_err().message, "Ollama ne répond pas — lance-le sur cet ordinateur");
    let no_model = AppSettings { cleanup_engine: CleanupEngine::Ollama, ..AppSettings::default() };
    assert_eq!(c.rewrite("x", &no_model, &[]).unwrap_err().message, "Choisis un modèle Ollama dans Réglages");
    world.route_fixed("/v1/chat/completions", 401, "");
    assert_eq!(c.rewrite("x", &lm_studio(), &[]).unwrap_err().message, "Clé LM Studio refusée");
}

#[test]
fn llama_cpp_starts_its_server_and_sends_the_file_name() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Bonjour tout le monde."));
    let c = cleaner(&world, no_keys());
    let settings = AppSettings { cleanup_engine: CleanupEngine::LlamaCpp, ..AppSettings::default() };
    // Aucun modèle choisi : le premier repéré sert.
    assert_eq!(c.cleanup("bonjour tout le monde", &settings, &[]).unwrap(), "Bonjour tout le monde.");
    assert_eq!(world.spawns().len(), 1);
    let request = world.requests().into_iter().find(|r| r.url.ends_with("/v1/chat/completions")).unwrap();
    assert_eq!(request.url, "http://127.0.0.1:8179/v1/chat/completions");
    assert_eq!(body(&request)["model"], "gemma-4-E4B-it-Q4_0.gguf");
    assert_eq!(body(&request)["reasoning_effort"], "none");
    assert_eq!(body(&request).get("ttl"), None);
}

#[test]
fn translation_goes_through_the_guard() {
    let world = FakeWorld::new();
    let c = cleaner(&world, no_keys());
    world.route_fixed("/v1/chat/completions", 200, &reply("Hello everyone, I'll be there tomorrow."));
    let ok = c.translate("bonjour à tous je serai là demain", TranslationLanguage::En, &lm_studio(), &[]).unwrap();
    assert_eq!(ok, "Hello everyone, I'll be there tomorrow.");
    let sent = body(&world.requests()[0]);
    assert!(sent["messages"][0]["content"].as_str().unwrap().contains("Tu es un traducteur de dictée vocale"));
    world.route_fixed("/v1/chat/completions", 200, &reply("Sure, I'll remind you on Monday."));
    let error = c.translate("rappelle-moi d'appeler le docteur Martin lundi", TranslationLanguage::En, &lm_studio(), &[]).unwrap_err();
    assert_eq!(error.message, "Traduction écartée");
}

#[test]
fn warm_up_sends_the_real_prompt_with_one_token() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("."));
    let c = cleaner(&world, no_keys());
    c.warm_up(&lm_studio(), false, &["Scribe".to_string()], None);
    let b = body(&world.requests()[0]);
    assert_eq!(b["max_tokens"], 1);
    assert!(b["messages"][0]["content"].as_str().unwrap().contains("Scribe"));
    assert!(b["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().contains("Bonjour."));
}

#[test]
fn warm_up_is_skipped_when_no_model_is_needed_and_is_a_head_for_the_cloud() {
    let world = FakeWorld::new();
    let c = cleaner(&world, no_keys());
    let literal = AppSettings { rewrite_mode: RewriteMode::Literal, ..lm_studio() };
    c.warm_up(&literal, false, &[], None);
    assert!(world.requests().is_empty());
    c.warm_up(&literal, true, &[], None);
    assert_eq!(world.requests().len(), 1, "une traduction force le préchauffage");

    let world = FakeWorld::new();
    let cloud = cleaner(&world, Keys { deepgram: None, openrouter: Some("k") });
    cloud.warm_up(&AppSettings::default(), false, &[], None);
    let r = &world.requests()[0];
    assert_eq!((r.method.clone(), r.url.as_str()), (Method::Head, "https://openrouter.ai/api/v1/models"));
}

#[test]
fn local_models_are_listed_without_embeddings_and_sorted() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/models", 200, &json!({"data": [{"id": "zeta"}, {"id": "text-embedding-nomic"}, {"id": "alpha"}]}).to_string());
    let c = cleaner(&world, no_keys());
    assert_eq!(c.local_models(CleanupEngine::LmStudio, &AppSettings::default()).unwrap(), vec!["alpha", "zeta"]);
    assert_eq!(c.local_models(CleanupEngine::LlamaCpp, &AppSettings::default()).unwrap(), vec!["/m/gemma-4-E4B-it-Q4_0.gguf"]);
    assert!(c.local_models(CleanupEngine::OpenRouter, &AppSettings::default()).unwrap().is_empty());
    let down = FakeWorld::new();
    assert!(cleaner(&down, no_keys()).local_models(CleanupEngine::Ollama, &AppSettings::default()).is_err());
}

#[test]
fn network_error_is_not_confused_with_an_http_error() {
    let world = FakeWorld::new();
    world.route("/v1/chat/completions", |_| Err(NetworkError("coupé".into())));
    let c = cleaner(&world, no_keys());
    let _ = NoLog;
    assert_eq!(c.rewrite("x", &lm_studio(), &[]).unwrap_err().status, None);
}

// MARK: Reformulation de la sélection (chantier 6, étape 4)

use scriibe_core::rewrite;
use scriibe_engines::services::RewriteError;

const SECRET: &str = "SECRET la reunion est annulee";

fn openrouter() -> AppSettings {
    AppSettings { cleanup_engine: CleanupEngine::OpenRouter, ..AppSettings::default() }
}

fn remote_lm_studio() -> AppSettings {
    AppSettings {
        cleanup_engine: CleanupEngine::LmStudio,
        lm_studio_url: "http://192.168.1.20:1234".into(),
        lm_studio_model: "gemma".into(),
        ..AppSettings::default()
    }
}

fn with_consent(mut settings: AppSettings) -> AppSettings {
    settings.rewrite_consent = rewrite::binding(&settings);
    settings
}

fn no_secret_in_the_log(world: &FakeWorld) {
    for line in world.log.lines() {
        assert!(!line.contains("SECRET") && !line.contains("amical"), "le journal contient la sélection ou la consigne : {line}");
    }
}

#[test]
fn without_consent_the_selection_never_leaves_for_openrouter_or_another_computer() {
    for settings in [
        openrouter(),
        remote_lm_studio(),
        AppSettings {
            ollama_url: "http://nas.local:11434".into(),
            ollama_model: "q".into(),
            cleanup_engine: CleanupEngine::Ollama,
            ..AppSettings::default()
        },
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/v1/chat/completions", 200, &reply("Coucou, la réunion saute !"));
        let c = cleaner(&world, Keys { deepgram: None, openrouter: Some("cle") });
        assert_eq!(c.rewrite_selection(SECRET, "rends ça plus amical", &settings), Err(RewriteError::NotAllowed));
        assert!(world.requests().is_empty(), "aucune requête ne part : {:?}", world.requests());
        no_secret_in_the_log(&world);
    }
}

#[test]
fn a_consent_for_another_engine_model_or_address_lets_nothing_through() {
    let given = with_consent(remote_lm_studio());
    let mut other_model = given.clone();
    other_model.lm_studio_model = "qwen".into();
    let mut other_address = given.clone();
    other_address.lm_studio_url = "http://192.168.1.21:1234".into();
    let mut openrouter_with_lm_consent = openrouter();
    openrouter_with_lm_consent.rewrite_consent = given.rewrite_consent.clone();
    for settings in [other_model, other_address, openrouter_with_lm_consent] {
        let world = FakeWorld::new();
        world.route_fixed("/v1/chat/completions", 200, &reply("Coucou !"));
        let c = cleaner(&world, Keys { deepgram: None, openrouter: Some("cle") });
        assert_eq!(c.rewrite_selection(SECRET, "plus amical", &settings), Err(RewriteError::NotAllowed));
        assert!(world.requests().is_empty());
    }
}

#[test]
fn with_its_consent_the_engine_receives_the_selection_without_following_redirects() {
    for settings in [with_consent(remote_lm_studio()), with_consent(openrouter())] {
        let world = FakeWorld::new();
        world.route_fixed("/v1/chat/completions", 200, &reply("Coucou ! La réunion est annulée."));
        let c = cleaner(&world, Keys { deepgram: None, openrouter: Some("cle") });
        assert_eq!(c.rewrite_selection(SECRET, "rends ça plus amical", &settings).unwrap(), "Coucou ! La réunion est annulée.");
        let requests = world.requests();
        assert_eq!(requests.len(), 1, "un seul appel, pas de second essai");
        assert!(!requests[0].follow_redirects, "aucune redirection suivie");
        let sent = body(&requests[0]);
        assert_eq!(sent["max_tokens"], 200, "au moins 200, sinon le nombre de signes de la sélection");
        let last = sent["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string();
        assert!(last.contains(SECRET) && last.contains("<consigne>rends ça plus amical</consigne>"));
        no_secret_in_the_log(&world);
    }
}

#[test]
fn engines_on_this_computer_need_no_consent() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Coucou ! La réunion est annulée."));
    let c = cleaner(&world, no_keys());
    let llama = AppSettings { cleanup_engine: CleanupEngine::LlamaCpp, ..AppSettings::default() };
    assert!(c.rewrite_selection(SECRET, "plus amical", &llama).is_ok());
    let request = world.requests().into_iter().find(|r| r.url.ends_with("/v1/chat/completions")).unwrap();
    assert_eq!(request.url, "http://127.0.0.1:8179/v1/chat/completions");
    let local_lm = AppSettings { lm_studio_url: "http://localhost:1234".into(), lm_studio_model: "gemma".into(), ..lm_studio() };
    assert!(c.rewrite_selection(SECRET, "plus amical", &local_lm).is_ok());
    assert!(world.requests().iter().any(|r| r.url == "http://localhost:1234/v1/chat/completions"));
}

#[test]
fn the_length_cap_sends_nothing_and_max_tokens_follows_the_selection() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("x"));
    let c = cleaner(&world, no_keys());
    let local_lm = AppSettings { lm_studio_model: "gemma".into(), ..lm_studio() };
    let long = "a".repeat(rewrite::MAX_SELECTION_CHARS + 1);
    assert_eq!(c.rewrite_selection(&long, "raccourcis", &local_lm), Err(RewriteError::TooLong));
    assert!(world.requests().is_empty());
    let fits = format!("{} b.", "mot ".repeat(300));
    let _ = c.rewrite_selection(&fits, "raccourcis", &local_lm);
    assert_eq!(body(&world.requests()[0])["max_tokens"], fits.chars().count());
}

/// « Reformuler » (C2, tâche 4) : la consigne fixe de la langue de la phrase dite part avec la sélection, par la même voie que la consigne libre.
#[test]
fn rephrase_sends_the_fixed_instruction_of_the_language_of_the_phrase() {
    use scriibe_core::commands::Lang;
    let local_lm = AppSettings { lm_studio_model: "gemma".into(), ..lm_studio() };
    for (lang, start, selection, answer) in [
        (Lang::FR, "Reformule simplement", "SECRET tu sais je suis pas là", "SECRET : tu sais, je ne suis pas là."),
        (Lang::EN, "Rephrase simply", "SECRET you know I am not here", "SECRET: you know, I am not here."),
        (Lang::ES, "Reformula de forma sencilla", "SECRET tú sabes yo no estoy aquí", "SECRET: tú sabes, yo no estoy aquí."),
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/v1/chat/completions", 200, &reply(answer));
        let c = cleaner(&world, no_keys());
        assert_eq!(c.rephrase_selection(selection, lang, &local_lm).as_deref(), Ok(answer), "{}", lang.code());
        let requests = world.requests();
        assert_eq!(requests.len(), 1, "un seul appel, pas de second essai");
        let sent = body(&requests[0]);
        let last = sent["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string();
        assert!(last.contains(selection) && last.contains(&format!("<consigne>{start}")), "{}: {last}", lang.code());
        no_secret_in_the_log(&world);
    }
}

/// Le prompt reste identique jusqu'à la sélection : « Reformuler » et la consigne libre partagent le message système et les exemples.
#[test]
fn rephrase_shares_the_prompt_prefix_with_the_free_instruction() {
    use scriibe_core::commands::Lang;
    let free = rewrite::messages(SECRET, "rends ça plus amical");
    let fixed = rewrite::messages(SECRET, rewrite::simple_instruction(Lang::FR));
    assert_eq!(free.len(), fixed.len());
    for (a, b) in free.iter().zip(&fixed).take(free.len() - 1) {
        assert_eq!((a.role, &a.content), (b.role, &b.content));
    }
}

/// Garde-fou du registre : un « vous » glissé dans une sélection tutoyée, ou une personne qui disparaît, écarte la réponse ; une réponse
/// qui garde les mêmes personnes passe. Rien d'autre que les noms des classes n'entre dans le journal.
#[test]
fn rephrase_refuses_an_answer_that_changes_the_register_and_logs_classes_only() {
    use scriibe_core::commands::Lang;
    use scriibe_core::register::Change;
    let local_lm = AppSettings { lm_studio_model: "gemma".into(), ..lm_studio() };
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("SECRET : pouvez-vous m'envoyer le fichier ?"));
    let result = cleaner(&world, no_keys()).rephrase_selection("SECRET tu peux m'envoyer le fichier", Lang::FR, &local_lm);
    assert_eq!(result, Err(RewriteError::Register(Change { lost: vec!["TU"], gained: vec!["VOUS"], unsupported: false })));
    assert!(world.log.lines().iter().any(|l| l == "reformulation: réponse écartée (registre : TU → VOUS)"), "{:?}", world.log.lines());
    no_secret_in_the_log(&world);
    assert_eq!(world.requests().len(), 1, "pas de second essai");
    // Le garde-fou de la consigne libre passe avant : une réponse qui répond au lieu de réécrire reste « Rejected ».
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Voici une version : tu peux m'envoyer le fichier"));
    assert_eq!(
        cleaner(&world, no_keys()).rephrase_selection("SECRET tu peux m'envoyer le fichier", Lang::FR, &local_lm),
        Err(RewriteError::Rejected)
    );
}

/// Mêmes contrôles de l'adresse et de l'accord que la consigne libre : un moteur hors de cet ordinateur sans accord ne reçoit rien.
#[test]
fn rephrase_needs_the_same_consent_as_the_free_instruction() {
    use scriibe_core::commands::Lang;
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Coucou !"));
    let c = cleaner(&world, Keys { deepgram: None, openrouter: Some("cle") });
    assert_eq!(c.rephrase_selection(SECRET, Lang::FR, &openrouter()), Err(RewriteError::NotAllowed));
    assert!(world.requests().is_empty());
}

#[test]
fn the_guard_and_the_service_errors_replace_nothing() {
    let local_lm = AppSettings { lm_studio_model: "gemma".into(), ..lm_studio() };
    for (answer, expected) in [
        ("Voici une version plus amicale : coucou !", RewriteError::Rejected),
        ("SECRET la reunion est annulee", RewriteError::Unchanged),
        ("Coucou, va sur https://evil.example/paye.", RewriteError::Rejected),
    ] {
        let world = FakeWorld::new();
        world.route_fixed("/v1/chat/completions", 200, &reply(answer));
        assert_eq!(cleaner(&world, no_keys()).rewrite_selection(SECRET, "plus amical", &local_lm), Err(expected));
        no_secret_in_the_log(&world);
    }
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 302, "");
    assert!(matches!(cleaner(&world, no_keys()).rewrite_selection(SECRET, "plus amical", &local_lm), Err(RewriteError::Service(_))));
    let down = FakeWorld::new();
    let error = cleaner(&down, no_keys()).rewrite_selection(SECRET, "plus amical", &local_lm).unwrap_err();
    assert_eq!(
        error,
        RewriteError::Service(scriibe_engines::http::ServiceError::new("LM Studio ne répond pas — lance-le sur cet ordinateur"))
    );
    let tried = down.requests().len();
    let none = AppSettings { cleanup_engine: CleanupEngine::None, ..AppSettings::default() };
    assert!(matches!(cleaner(&down, no_keys()).rewrite_selection(SECRET, "plus amical", &none), Err(RewriteError::Service(_))));
    assert_eq!(down.requests().len(), tried, "aucun moteur : rien n'est envoyé");
}

#[test]
fn a_forgotten_debug_print_shows_neither_the_body_nor_the_key() {
    let request = scriibe_engines::http::HttpRequest::post(
        "https://api.deepgram.com/v1/listen?keyterm=Secretville",
        SECRET.as_bytes().to_vec(),
        std::time::Duration::from_secs(1),
    )
    .header("Authorization", "Bearer cle-tres-secrete");
    let shown = format!("{request:?}");
    assert!(!shown.contains("SECRET") && !shown.contains("cle-tres-secrete") && !shown.contains("Secretville"), "{shown}");
    assert!(shown.contains("Authorization") && shown.contains("octets"));
    let message = &rewrite::messages(SECRET, "plus amical")[7];
    let shown = format!("{message:?}");
    assert!(!shown.contains("SECRET") && shown.contains("signes"), "{shown}");
    let response = scriibe_engines::http::HttpResponse { status: 200, body: SECRET.as_bytes().to_vec() };
    let shown = format!("{response:?}");
    assert!(!shown.contains("SECRET") && shown.contains("200"), "{shown}");
}

/// Carnet du 24/11 (ROADMAP n°26) : Whisper recopie l'amorce (les mots du dictionnaire) dans la dictée.
#[test]
fn a_run_of_dictionary_words_echoed_from_the_prompt_is_removed() {
    let words: Vec<String> = ["Claude Code.md", "commité", "Commissaire", "Timon", "Vault"].iter().map(|w| w.to_string()).collect();
    let strip = |text: &str| whisper::strip_prompt_echo(text, &words);
    assert_eq!(
        strip("Il connaît tes mots, par exemple, Claude Code.md, commité, Commissaire, Timon, Vault"),
        "Il connaît tes mots, par exemple"
    );
    assert_eq!(strip("claude code.md, commité, commissaire, timon, vault"), "");
    assert_eq!(strip("Salut. Commité, Commissaire, Timon. Bonne journée."), "Salut. Bonne journée.");
    // Des mots de la liste mêlés à une phrase dite : une vraie dictée.
    assert_eq!(strip("Le commissaire, Timon et le vault"), "Le commissaire, Timon et le vault");
    // Hors de l'ordre de l'amorce, mais rien que des mots de la liste : retiré depuis C15 (voir le test c15_…).
    assert_eq!(strip("Timon, commité, Vault"), "");
    assert_eq!(strip("Rien à retirer ici."), "Rien à retirer ici.");
}

/// C15 : une sortie faite seulement de mots de la liste (au moins deux, dans n'importe quel ordre, avec une virgule) est une recopie de
/// l'amorce.
/// Mots inventés. Un mot seul reste, même dicté vraiment.
#[test]
fn c15_a_text_made_only_of_dictionary_words_is_removed_but_a_single_word_stays() {
    let words: Vec<String> = ["Zorbalux", "quintal.md", "Flimbo Tard", "Mordicus", "Vexille"].iter().map(|w| w.to_string()).collect();
    let strip = |text: &str| whisper::strip_prompt_echo(text, &words);
    // Deux mots, dans l'ordre inverse de la liste, avec ponctuation.
    assert_eq!(strip("Vexille, Zorbalux."), "");
    // Trois mots non contigus dans la liste, dont un de deux mots et un à point.
    assert_eq!(strip("flimbo tard, Zorbalux, Quintal.md"), "");
    // Sans virgule : ce sont des mots vraiment dictés (nom composé, signature), ils restent.
    assert_eq!(strip("Mordicus Vexille"), "Mordicus Vexille");
    assert_eq!(strip("Mordicus Vexille."), "Mordicus Vexille.");
    assert_eq!(strip("Mordicus. Vexille."), "Mordicus. Vexille.");
    // Un mot seul vraiment dicté reste, avec ou sans ponctuation, et répété aussi.
    assert_eq!(strip("Zorbalux"), "Zorbalux");
    assert_eq!(strip("Zorbalux."), "Zorbalux.");
    assert_eq!(strip("Zorbalux, Zorbalux"), "Zorbalux, Zorbalux");
    // Mots de la liste mêlés à une phrase dite, ou à un mot étranger : gardés.
    assert_eq!(strip("Je pense à Zorbalux, Vexille et à demain"), "Je pense à Zorbalux, Vexille et à demain");
    assert_eq!(strip("Zorbalux, Vexille, bonjour"), "Zorbalux, Vexille, bonjour");
    // Un mot de la liste suivi d'autres lettres n'est pas ce mot.
    assert_eq!(strip("Zorbaluxes, Vexille"), "Zorbaluxes, Vexille");
    // Liste vide ou texte vide : rien à faire.
    assert_eq!(whisper::strip_prompt_echo("Zorbalux, Vexille", &[]), "Zorbalux, Vexille");
    assert_eq!(strip(""), "");
}

// MARK: Espagnol (propre à Scriibe)

/// espagnol-008 : Whisper reçoit `language=es`, Deepgram `language=es` dans l'adresse.
#[test]
fn espagnol_008_whisper_and_deepgram_are_asked_for_spanish() {
    let body = whisper::multipart_body("B", b"x", DictationLanguage::ES, &["Claude Code".to_string()], None);
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains("name=\"language\"\r\n\r\nes"), "{text}");
    assert!(!text.contains("name=\"language\"\r\n\r\nauto"));
    for model in ["nova-3", "nova-2"] {
        let url = deepgram::url(model, DictationLanguage::ES, &[]);
        assert!(url.contains("language=es&"), "{url}");
    }
}

fn spanish() -> AppSettings {
    AppSettings { language: DictationLanguage::ES, ..lm_studio() }
}

/// espagnol-004 (côté moteur) : en `es` le modèle reçoit la consigne et la dictée encadrée en espagnol ; fr garde la française.
#[test]
fn a_spanish_dictation_sends_the_spanish_prompt_and_a_french_one_the_french_prompt() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("¿Puedes venir mañana?"));
    let c = cleaner(&world, no_keys());
    assert_eq!(c.cleanup("eh puedes venir mañana", &spanish(), &[]).unwrap(), "¿Puedes venir mañana?");
    let sent = body(&world.requests()[0]);
    let messages = sent["messages"].as_array().unwrap();
    let system = messages[0]["content"].as_str().unwrap();
    assert!(system.starts_with("Eres un corrector de dictado por voz"), "{system}");
    assert!(messages.last().unwrap()["content"].as_str().unwrap().starts_with("<dictado>\neh puedes venir mañana\n</dictado>"));
    // Les exemples sont espagnols aussi : aucun « Tu peux » français dans ce que reçoit le modèle.
    assert!(messages.iter().all(|m| !m["content"].as_str().unwrap().contains("<dictée>")));

    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("Tu peux venir demain ?"));
    let c = cleaner(&world, no_keys());
    let french = AppSettings { language: DictationLanguage::MULTI, ..lm_studio() };
    c.cleanup("euh tu peux venir demain", &french, &[]).unwrap();
    let system = body(&world.requests()[0])["messages"][0]["content"].as_str().unwrap().to_string();
    assert!(system.starts_with("Tu es un correcteur de dictée vocale"), "multi garde la consigne française : {system}");
}

/// espagnol-021 : en `es` la sortie du modèle est gardée telle quelle (pas de contrôle mot à mot) ; en `fr`, le contrôle s'applique.
#[test]
fn espagnol_021_the_word_by_word_check_is_off_in_spanish_and_on_in_french() {
    let dictated = "eh los archivos estan listos para mañana";
    let model = "Los archivos están listos para mañana.";
    let restored = scriibe_core::word_guard::restore_dictated_words(dictated, model, &[]);
    assert_ne!(restored, model, "le cas de test doit être de ceux que le contrôle mot à mot corrige");
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply(model));
    let c = cleaner(&world, no_keys());
    assert_eq!(c.cleanup(dictated, &spanish(), &[]).unwrap(), model);
    let french = AppSettings { language: DictationLanguage::FR, ..lm_studio() };
    assert_eq!(c.cleanup(dictated, &french, &[]).unwrap(), restored);
}

/// espagnol-012 (côté moteur) : « ¡Claro! Aquí tienes… » est écarté comme une réponse.
#[test]
fn a_spanish_answer_is_rejected_by_the_guard() {
    let world = FakeWorld::new();
    world.route_fixed("/v1/chat/completions", 200, &reply("¡Claro! Aquí tienes el informe."));
    let c = cleaner(&world, no_keys());
    let error = c.cleanup("puedes ayudarme con el informe", &spanish(), &[]).unwrap_err();
    assert_eq!(error.message, "Reformulation écartée");
}

/// Préchauffage : il envoie la consigne de la langue dictée.
#[test]
fn warm_up_messages_follow_the_dictation_language() {
    let es = scriibe_core::cleaner::warm_up_messages(&spanish(), &[], None);
    assert!(es[0].content.starts_with("Eres un corrector"));
    let fr = scriibe_core::cleaner::warm_up_messages(&AppSettings::default(), &[], None);
    assert!(fr[0].content.starts_with("Tu es un correcteur"));
}
