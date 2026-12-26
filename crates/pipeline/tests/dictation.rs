//! Le chef d'orchestre de bout en bout, avec des faux du système (clavier, micro, collage) et un monde simulé pour le réseau.

use chrono::{DateTime, Utc};
use scriibe_core::dictionary::{Correction, UserDictionary};
use scriibe_core::history::Cleanup;
use scriibe_core::hotkey::Key;
use scriibe_core::lang::{LanguageGuesser, NoGuesser, Odds};
use scriibe_core::settings::{AppSettings, CleanupEngine, Hotkey, TranscriptionEngine};
use scriibe_core::translation::TranslationLanguage;
use scriibe_engines::fs::FileSystem;
use scriibe_engines::http::HttpResponse;
use scriibe_engines::runtime::{Clock, KeyKind, Log};
use scriibe_engines::services::{Cleaner, Transcriber};
use scriibe_engines::testing::FakeWorld;
use scriibe_engines::whisper::{Whisper, WhisperLauncher};
use scriibe_pipeline::{CommandSink, Controller, Deps, Executor, InlineExecutor};
use scriibe_platform::apps::AppInfo;
use scriibe_platform::indicator::{Failure, FailureKind, IndicatorState};
use scriibe_platform::keys::KeyEvent;
use scriibe_platform::paste::{Origin, PasteOutcome, SelectedText, Unreadable};
use scriibe_platform::testing::{
    FakeApps, FakeConfig, FakeIndicator, FakeMedia, FakePaster, FakeRecorder, FakeSelected, FakeSounds, MemoryHistory, StaticSecrets,
};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Le temps du chef d'orchestre : il n'avance que si un test (ou un faux service) le fait avancer.
#[derive(Default)]
struct TestClock(AtomicU64);

impl TestClock {
    fn advance(&self, duration: Duration) {
        self.0.fetch_add(duration.as_micros() as u64, Ordering::SeqCst);
    }
}

impl Clock for TestClock {
    fn now(&self) -> Duration {
        Duration::from_micros(self.0.load(Ordering::SeqCst))
    }

    fn sleep(&self, duration: Duration) {
        self.advance(duration);
    }
}

type Job = Box<dyn FnOnce() + Send>;

/// Garde les tâches de fond jusqu'à ce qu'un test les lance.
#[derive(Default)]
struct ManualExecutor {
    jobs: Mutex<VecDeque<(String, Job)>>,
}

impl ManualExecutor {
    fn run_all(&self, only: &str) {
        loop {
            let next = {
                let mut jobs = self.jobs.lock().unwrap();
                let position = jobs.iter().position(|(name, _)| name.contains(only));
                position.and_then(|i| jobs.remove(i))
            };
            match next {
                Some((_, job)) => job(),
                None => return,
            }
        }
    }
}

impl Executor for ManualExecutor {
    fn spawn(&self, name: &str, job: Job) {
        self.jobs.lock().unwrap().push_back((name.to_string(), job));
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

fn bin(name: &str) -> PathBuf {
    Path::new("/fake/bin").join(if cfg!(windows) { format!("{name}.exe") } else { name.to_string() })
}

/// Ce que les commandes vocales font de la sélection : elles la gardent ici, pour que les tests la voient arriver.
#[derive(Default)]
struct FakeCommands {
    heard: Mutex<Vec<String>>,
    origins: Mutex<Vec<Option<Origin>>>,
    fail_with: Mutex<Option<&'static str>>,
}

impl CommandSink for FakeCommands {
    fn add_to_dictionary(&self, heard: SelectedText, origin: Option<Origin>) -> Result<(), &'static str> {
        if let Some(why) = *self.fail_with.lock().unwrap() {
            return Err(why);
        }
        self.origins.lock().unwrap().push(origin);
        self.heard.lock().unwrap().push(heard.expose().to_string());
        Ok(())
    }
}

struct Rig {
    commands: Arc<FakeCommands>,
    world: Arc<FakeWorld>,
    clock: Arc<TestClock>,
    controller: Controller,
    recorder: Arc<FakeRecorder>,
    paster: Arc<FakePaster>,
    media: Arc<FakeMedia>,
    indicator: Arc<FakeIndicator>,
    sounds: Arc<FakeSounds>,
    history: Arc<MemoryHistory>,
    config: Arc<FakeConfig>,
    executor: Arc<ManualExecutor>,
    /// Le moteur de mise au propre répond « erreur serveur ».
    cleanup_fails: Arc<AtomicBool>,
    /// Le moteur de transcription (Deepgram) répond « erreur serveur ».
    transcription_fails: Arc<AtomicBool>,
    /// Millisecondes que prend un appel de mise au propre (350 par défaut).
    cleanup_delay_ms: Arc<AtomicU64>,
    /// L'appli au premier plan (modifiable).
    apps: Arc<FakeApps>,
    /// Si présente, l'appli au premier plan devient celle-ci pendant l'appel au modèle (la personne a changé de fenêtre entre-temps).
    switch_app_during_model: Arc<Mutex<Option<AppInfo>>>,
    /// Si présente, l'appli au premier plan devient celle-ci pendant la transcription (avant la lecture de la sélection).
    switch_app_during_transcription: Arc<Mutex<Option<AppInfo>>>,
}

fn transcript(text: &str) -> HttpResponse {
    let body = json!({"results": {"channels": [{"alternatives": [{"transcript": text}]}]}});
    HttpResponse { status: 200, body: body.to_string().into_bytes() }
}

fn completion(text: &str) -> HttpResponse {
    let body = json!({"choices": [{"message": {"content": text}, "finish_reason": "stop"}]});
    HttpResponse { status: 200, body: body.to_string().into_bytes() }
}

fn local_settings() -> AppSettings {
    AppSettings { hotkey: Hotkey::RightControl, cleanup_engine: CleanupEngine::LmStudio, ..AppSettings::default() }
}

/// Deepgram répond `heard` en 0,3 s ; LM Studio répond `cleaned` en 0,35 s. `inline` : les tâches de fond s'exécutent tout de suite.
fn rig_with(settings: AppSettings, heard: &'static str, cleaned: &'static str, inline: bool) -> Rig {
    rig_full(settings, heard, cleaned, inline, StaticSecrets::with(KeyKind::Deepgram, "cle-deepgram"), Arc::new(NoGuesser))
}

fn rig_full(
    settings: AppSettings,
    heard: &'static str,
    cleaned: &'static str,
    inline: bool,
    secrets: StaticSecrets,
    guesser: Arc<dyn LanguageGuesser + Send + Sync>,
) -> Rig {
    let world = FakeWorld::new();
    let cleanup_fails = Arc::new(AtomicBool::new(false));
    let cleanup_delay_ms = Arc::new(AtomicU64::new(350));
    let clock = Arc::new(TestClock::default());
    let apps = Arc::new(FakeApps::new(AppInfo { name: "notepad".into(), id: Some("notepad.exe".into()) }));
    let switch_app_during_transcription: Arc<Mutex<Option<AppInfo>>> = Arc::default();
    let (switch, switched) = (switch_app_during_transcription.clone(), apps.clone());
    let c = clock.clone();
    let transcription_fails = Arc::new(AtomicBool::new(false));
    let t_fails = transcription_fails.clone();
    world.route("api.deepgram.com/v1/listen?", move |_| {
        if let Some(app) = switch.lock().unwrap().clone() {
            switched.set(app);
        }
        if t_fails.load(Ordering::SeqCst) {
            return Ok(HttpResponse { status: 500, body: Vec::new() });
        }
        c.advance(Duration::from_millis(300));
        Ok(transcript(heard))
    });
    let c = clock.clone();
    let fails = cleanup_fails.clone();
    let delay = cleanup_delay_ms.clone();
    let switch_app_during_model: Arc<Mutex<Option<AppInfo>>> = Arc::default();
    let (switch, switched) = (switch_app_during_model.clone(), apps.clone());
    world.route("/v1/chat/completions", move |request| {
        // Pas pendant le préchauffage (un jeton, à l'appui) : seulement pendant l'appel qui porte le texte.
        let warm_up = serde_json::from_slice::<Value>(&request.body).is_ok_and(|b| b["max_tokens"] == 1);
        if let Some(app) = switch.lock().unwrap().clone().filter(|_| !warm_up) {
            switched.set(app);
        }
        if fails.load(Ordering::SeqCst) {
            return Ok(HttpResponse { status: 500, body: Vec::new() });
        }
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        // Le préchauffage (un jeton) ne coûte rien à la dictée : seul l'appel de la dictée prend 0,35 s.
        if body["max_tokens"] != 1 {
            c.advance(Duration::from_millis(delay.load(Ordering::SeqCst)));
        }
        Ok(completion(cleaned))
    });
    // Le préchauffage de Deepgram (HEAD) n'a pas de route : il échoue sans bruit.
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let fs: Arc<dyn FileSystem> = Arc::new(FakeFs(vec![
        PathBuf::from(model),
        bin("llama-server"),
        bin("whisper-server"),
        PathBuf::from("/m/ggml-large-v3-turbo.bin"),
    ]));
    let path = std::env::join_paths(["/fake/bin"]).unwrap();
    let secrets = Arc::new(secrets);
    let whisper = Arc::new(Whisper::new(WhisperLauncher::new(fs.clone(), 8178, Some(&path)), world.runtime()));
    let transcriber = Arc::new(Transcriber {
        http: world.clone(),
        secrets: secrets.clone(),
        whisper,
        detected_whisper_models: Arc::new(|| vec!["/m/ggml-large-v3-turbo.bin".to_string()]),
    });
    let cleaner = Arc::new(Cleaner {
        http: world.clone(),
        secrets,
        log: world.log.clone(),
        guesser,
        llama: None,
        llama_models: Arc::new(Vec::new),
        fs,
        warm_ups: Default::default(),
        unsloth: Default::default(),
    });
    let recorder = Arc::new(FakeRecorder::default());
    let paster = Arc::new(FakePaster::default());
    let media = Arc::new(FakeMedia::default());
    let indicator = Arc::new(FakeIndicator::default());
    let sounds = Arc::new(FakeSounds::default());
    let history = Arc::new(MemoryHistory::default());
    let config = Arc::new(FakeConfig::new(settings));
    let executor = Arc::new(ManualExecutor::default());
    let commands = Arc::new(FakeCommands::default());
    let executor_dyn: Arc<dyn Executor> = if inline { Arc::new(InlineExecutor) } else { executor.clone() };
    let wall: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync> = Arc::new(|| DateTime::from_timestamp(1_790_000_000, 0).unwrap());
    let controller = Controller::new(Deps {
        recorder: recorder.clone(),
        paster: paster.clone(),
        media: media.clone(),
        apps: apps.clone(),
        sounds: sounds.clone(),
        indicator: indicator.clone(),
        config: config.clone(),
        history: history.clone(),
        transcriber,
        cleaner,
        clock: clock.clone(),
        wall_clock: wall,
        log: world.log.clone() as Arc<dyn Log>,
        executor: executor_dyn,
        commands: commands.clone(),
    });
    Rig {
        commands,
        world,
        clock,
        controller,
        recorder,
        paster,
        media,
        indicator,
        sounds,
        history,
        config,
        executor,
        cleanup_fails,
        transcription_fails,
        cleanup_delay_ms,
        apps,
        switch_app_during_model,
        switch_app_during_transcription,
    }
}

/// Dictée complète : tout s'exécute tout de suite.
fn rig(heard: &'static str, cleaned: &'static str) -> Rig {
    rig_with(local_settings(), heard, cleaned, true)
}

impl Rig {
    /// Les dictées de l'historique, sans les commandes vocales (qui y ont leur propre entrée depuis le 14/12/2026).
    fn dictations(&self) -> Vec<scriibe_core::history::Dictation> {
        self.history.items().into_iter().filter(|d| !d.is_command()).collect()
    }

    /// Les commandes vocales de l'historique.
    fn command_entries(&self) -> Vec<scriibe_core::history::Dictation> {
        self.history.items().into_iter().filter(|d| d.is_command()).collect()
    }

    fn key_down(&self) {
        self.controller.handle_key(KeyEvent::Changed { changed: Key::RightControl, down: true, held: vec![Key::RightControl] });
    }

    fn key_up(&self) {
        self.controller.handle_key(KeyEvent::Changed { changed: Key::RightControl, down: false, held: vec![] });
    }

    fn shift_down(&self) {
        self.controller.handle_key(KeyEvent::Changed {
            changed: Key::LeftShift,
            down: true,
            held: vec![Key::RightControl, Key::LeftShift],
        });
    }

    fn dictate(&self) {
        self.key_down();
        self.key_up();
    }

    fn cleanup_requests(&self) -> Vec<Value> {
        self.world
            .requests()
            .iter()
            .filter(|r| r.url.contains("/v1/chat/completions"))
            .map(|r| serde_json::from_slice::<Value>(&r.body).unwrap())
            .filter(|b| b["max_tokens"] != 1)
            .collect()
    }

    fn warm_up_requests(&self) -> Vec<Value> {
        self.world
            .requests()
            .iter()
            .filter(|r| r.url.contains("/v1/chat/completions"))
            .map(|r| serde_json::from_slice::<Value>(&r.body).unwrap())
            .filter(|b| b["max_tokens"] == 1)
            .collect()
    }

    fn transcription_requests(&self) -> usize {
        self.world.requests().iter().filter(|r| r.url.contains("api.deepgram.com/v1/listen?")).count()
    }
}

fn message(text: &str) -> IndicatorState {
    IndicatorState::Message(text.to_string())
}

#[test]
fn a_normal_dictation_is_transcribed_cleaned_pasted_and_recorded() {
    let r = rig("euh bonjour tout le monde on se voit demain", "Bonjour tout le monde, on se voit demain.");
    r.dictate();
    assert_eq!(r.paster.pasted(), vec![("Bonjour tout le monde, on se voit demain. ".to_string(), true)]);
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Working, IndicatorState::Done]);
    assert_eq!(r.sounds.played(), vec!["Tink", "Pop"]);
    assert_eq!(r.media.calls(), vec!["pause(false)", "resume"]);
    assert_eq!((r.recorder.starts().len(), r.recorder.stops()), (1, 1));
    assert!(!r.controller.is_recording() && !r.controller.is_busy());

    let saved = r.history.items();
    assert_eq!(saved.len(), 1);
    let d = &saved[0];
    assert_eq!(d.raw_text, "euh bonjour tout le monde on se voit demain");
    assert_eq!(d.final_text, "Bonjour tout le monde, on se voit demain.");
    assert_eq!((d.app_name.as_str(), d.bundle_id.as_deref(), d.words, d.duration), ("notepad", Some("notepad.exe"), 8, 2.0));
    assert_eq!(d.mode.as_deref(), Some("Simple"), "le mode en cours est gardé avec la dictée");
    let timing = d.timing.as_ref().unwrap();
    assert_eq!(timing.outcome, Cleanup::Model);
    assert!((timing.transcription - 0.3).abs() < 1e-6, "transcription {}", timing.transcription);
    assert!((timing.cleanup - 0.35).abs() < 1e-6, "mise au propre {}", timing.cleanup);
    assert!((timing.total - 0.65).abs() < 1e-6, "total {}", timing.total);
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("transcription 0.30 s (deepgram)") && log.contains("total après relâche 0.65 s"), "{log}");
    assert!(log.contains("collage: 42 signes envoyés à notepad (à l'appui : notepad)"), "{log}");
}

#[test]
fn text_replacing_a_selection_has_no_capital_and_no_final_period() {
    let r = rig("euh bonjour tout le monde on se voit demain", "Bonjour tout le monde, on se voit demain.");
    r.paster.set_selection(true);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "bonjour tout le monde, on se voit demain");
    assert_eq!(r.history.items()[0].final_text, "bonjour tout le monde, on se voit demain", "l'historique garde ce qui a été collé");
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("sur une sélection"), "{log}");
}

#[test]
fn without_a_selection_the_text_is_pasted_as_written() {
    let r = rig("euh bonjour tout le monde on se voit demain", "Bonjour tout le monde, on se voit demain.");
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde, on se voit demain. ");
}

#[test]
fn the_history_never_gets_a_key_or_a_wav_in_the_log() {
    let r = rig("bonjour à toute l'équipe ce matin", "Bonjour à toute l'équipe ce matin.");
    r.dictate();
    let log = r.world.log.lines().join("\n");
    assert!(!log.contains("cle-deepgram") && !log.contains("Bonjour"), "le journal ne contient ni clé ni texte dicté : {log}");
}

#[test]
fn french_typography_is_applied_after_the_model() {
    let r = rig("tu viens ce soir on mange a dix neuf heures", "Tu viens ce soir? On mange à 19h.");
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Tu viens ce soir\u{a0}? On mange à 19\u{a0}h. ");
}

#[test]
fn another_key_while_holding_cancels_without_a_trace() {
    let r = rig("jamais utilisé", "jamais utilisé");
    r.key_down();
    r.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x41), down: true, held: vec![Key::RightControl, Key::Vk(0x41)] });
    r.key_up();
    assert!(!r.controller.is_recording());
    assert_eq!(r.recorder.stops(), 1);
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Hidden]);
    assert_eq!(r.media.calls(), vec!["pause(false)", "resume"]);
    assert_eq!(r.transcription_requests(), 0);
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
}

#[test]
fn typing_without_holding_the_key_does_nothing() {
    let r = rig("x", "x");
    r.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x41), down: true, held: vec![Key::RightControl, Key::Vk(0x41)] });
    assert!(r.indicator.states().is_empty() && r.recorder.starts().is_empty());
}

#[test]
fn a_brush_of_the_key_is_ignored() {
    let r = rig("x", "x");
    r.recorder.set_recording(0.2, 0.05);
    r.dictate();
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Hidden]);
    assert_eq!(r.transcription_requests(), 0);
    assert!(r.sounds.played() == vec!["Tink"], "pas de son de fin pour un effleurement");
}

#[test]
fn a_silent_microphone_sends_nothing() {
    let r = rig("x", "x");
    r.recorder.set_recording(2.0, 0.0005);
    r.dictate();
    let last = r.indicator.last().unwrap();
    assert!(matches!(&last, IndicatorState::Message(m) if m.starts_with("Aucun son capté — vérifie le micro (micro simulé)")), "{last:?}");
    assert_eq!(r.transcription_requests(), 0);
    assert!(r.dictations().is_empty());
}

#[test]
fn an_empty_transcript_says_nothing_was_heard() {
    let r = rig("   ", "x");
    r.dictate();
    assert_eq!(r.indicator.last(), Some(message("Rien entendu")));
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    assert!(!r.controller.is_busy());
}

#[test]
fn a_weak_microphone_is_named_when_nothing_was_heard() {
    let r = rig("", "x");
    r.recorder.set_recording(2.0, 0.008);
    r.dictate();
    assert_eq!(r.indicator.last(), Some(message("Rien entendu — micro faible : rapproche-toi")));
}

#[test]
fn a_weak_microphone_is_flagged_after_a_good_paste() {
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    r.recorder.set_recording(2.0, 0.008);
    r.dictate();
    assert_eq!(r.paster.pasted().len(), 1);
    let last = r.indicator.last().unwrap();
    assert!(matches!(&last, IndicatorState::Message(m) if m.starts_with("Collé — micro faible")), "{last:?}");
}

#[test]
fn a_model_that_fails_leaves_the_raw_text_and_says_so() {
    let r = rig("Bonjour tout le monde on commence.", "x");
    r.cleanup_fails.store(true, Ordering::SeqCst);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde on commence. ", "le texte brut est collé");
    let last = r.indicator.last().unwrap();
    assert!(matches!(&last, IndicatorState::Message(m) if m.starts_with("Collé sans mise au propre")), "{last:?}");
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Failed);
    assert!(!r.controller.is_busy());
}

/// D3 : prise de 35 s, seuil de 30 s : aucun appel au modèle, issue `long`, texte passé au dictionnaire et aux signes dictés, typographie.
#[test]
fn a_take_over_the_cleanup_limit_skips_the_model_and_keeps_the_dictionary_and_signs() {
    let settings = AppSettings { cleanup_max_seconds: 30, ..local_settings() };
    let r = rig_with(settings, "Bonjour tout le monde on commence la réunion point d'exclamation", "ne doit pas être utilisé", true);
    r.recorder.set_recording(35.0, 0.05);
    r.dictate();
    assert!(r.cleanup_requests().is_empty(), "aucun appel au modèle");
    let pasted = r.paster.pasted()[0].0.clone();
    assert!(!pasted.contains("exclamation"), "signe dictés appliqué : {pasted}");
    assert!(pasted.trim_end().ends_with('!'), "le signe dicté devient « ! » : {pasted}");
    assert!(
        pasted.trim_end().ends_with(" !") || pasted.trim_end().ends_with("\u{a0}!") || pasted.trim_end().ends_with("\u{202f}!"),
        "typographie française : {pasted}"
    );
    let timing = r.history.items()[0].timing.clone().unwrap();
    assert_eq!(timing.outcome, Cleanup::Long);
    assert_eq!(timing.cleanup, 0.0);
    assert!(r.history.items()[0].model.is_none(), "aucun modèle cité");
    assert!(r.world.log.lines().iter().any(|l| l.contains("sautée (prise de 35 s)")), "{:?}", r.world.log.lines());
}

/// D3 : sous le seuil (25 s pour 30 s), ou seuil à « Jamais » : le modèle travaille.
#[test]
fn a_take_under_the_limit_or_without_a_limit_is_cleaned() {
    for (limit, seconds) in [(30, 25.0), (0, 600.0)] {
        let settings = AppSettings { cleanup_max_seconds: limit, ..local_settings() };
        let r = rig_with(settings, "bonjour tout le monde on commence la réunion", "Bonjour tout le monde, on commence la réunion.", true);
        r.recorder.set_recording(seconds, 0.05);
        r.dictate();
        assert_eq!(r.cleanup_requests().len(), 1, "seuil {limit}, prise de {seconds} s");
        assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Model);
    }
}

/// D3 : la traduction n'est jamais sautée (le texte resterait en français).
#[test]
fn a_long_translation_is_never_skipped() {
    let settings = AppSettings { cleanup_max_seconds: 30, ..local_settings() };
    let r = rig_with(settings, "bonjour tout le monde on commence", "Hello everyone, let's begin.", true);
    r.recorder.set_recording(35.0, 0.05);
    r.key_down();
    r.shift_down();
    r.key_up();
    assert_eq!(r.cleanup_requests().len(), 1, "le modèle traduit");
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Translated);
    assert!(r.paster.pasted()[0].0.starts_with("Hello everyone"));
}

/// D3 : mode Littéral : rien à sauter, l'issue reste « sans modèle » (pas « sautée »).
#[test]
fn a_long_take_in_literal_mode_stays_without_model() {
    let settings = AppSettings { cleanup_max_seconds: 30, rewrite_mode: scriibe_core::modes::RewriteMode::Literal, ..local_settings() };
    let r = rig_with(settings, "bonjour tout le monde on commence la réunion", "x", true);
    r.recorder.set_recording(35.0, 0.05);
    r.dictate();
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::None);
}

fn is_slow_cleanup_tip(state: &IndicatorState) -> bool {
    matches!(state, IndicatorState::Message(m) if m.starts_with("Mise au propre lente ("))
}

/// D4 : mise au propre de 9 s : conseil à la pastille avec la durée ; une seconde de 9 s : plus de conseil jusqu'au prochain lancement.
#[test]
fn a_slow_cleanup_shows_a_tip_once_per_launch() {
    let r = rig("bonjour tout le monde on commence la réunion", "Bonjour tout le monde, on commence la réunion.");
    r.cleanup_delay_ms.store(9_000, Ordering::SeqCst);
    r.dictate();
    let last = r.indicator.last().unwrap();
    assert!(is_slow_cleanup_tip(&last), "{last:?}");
    assert!(
        matches!(&last, IndicatorState::Message(m) if m.starts_with("Mise au propre lente (9 s).") && m.contains("Littéral")),
        "{last:?}"
    );
    r.dictate();
    let last = r.indicator.last().unwrap();
    assert!(!is_slow_cleanup_tip(&last), "une seule fois par lancement : {last:?}");
    assert_eq!(r.paster.pasted().len(), 2);
}

/// D4 : 7 s : rien ; seuil D3 déjà réglé : rien ; traduction lente : rien.
#[test]
fn a_cleanup_under_eight_seconds_or_with_the_limit_set_or_a_translation_shows_no_tip() {
    let fast = rig("bonjour tout le monde on commence la réunion", "Bonjour tout le monde, on commence la réunion.");
    fast.cleanup_delay_ms.store(7_000, Ordering::SeqCst);
    fast.dictate();
    assert!(!is_slow_cleanup_tip(&fast.indicator.last().unwrap()));

    let settings = AppSettings { cleanup_max_seconds: 60, ..local_settings() };
    let set = rig_with(settings, "bonjour tout le monde on commence la réunion", "Bonjour tout le monde, on commence la réunion.", true);
    set.cleanup_delay_ms.store(9_000, Ordering::SeqCst);
    set.dictate();
    assert!(!is_slow_cleanup_tip(&set.indicator.last().unwrap()), "seuil déjà réglé");

    let translating = rig("bonjour tout le monde on commence", "Hello everyone, let's begin.");
    translating.cleanup_delay_ms.store(9_000, Ordering::SeqCst);
    translating.key_down();
    translating.shift_down();
    translating.key_up();
    assert!(!is_slow_cleanup_tip(&translating.indicator.last().unwrap()), "traduction");
}

/// D4 : un autre message de la pastille (échec du modèle) passe devant, et ne consomme pas le conseil.
#[test]
fn another_message_comes_before_the_slow_cleanup_tip_and_keeps_it_for_later() {
    let r = rig("Bonjour tout le monde on commence.", "Bonjour tout le monde, on commence.");
    r.cleanup_delay_ms.store(9_000, Ordering::SeqCst);
    r.cleanup_fails.store(true, Ordering::SeqCst);
    r.dictate();
    let last = r.indicator.last().unwrap();
    assert!(matches!(&last, IndicatorState::Message(m) if m.starts_with("Collé sans mise au propre")), "{last:?}");
    r.cleanup_fails.store(false, Ordering::SeqCst);
    r.dictate();
    assert!(is_slow_cleanup_tip(&r.indicator.last().unwrap()), "le conseil n'avait pas été montré");
}

#[test]
fn a_rewrite_the_guard_rejects_leaves_the_raw_text() {
    let r = rig("bonjour tout le monde on commence la réunion", "Je suis un assistant, voici une réponse sans rapport avec la dictée.");
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "bonjour tout le monde on commence la réunion ");
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Rejected);
    let last = r.indicator.last().unwrap();
    assert!(matches!(&last, IndicatorState::Message(m) if m.contains("Reformulation écartée")), "{last:?}");
}

#[test]
fn three_words_or_fewer_skip_the_model_in_simple_mode() {
    let r = rig("bonjour à tous", "ne doit pas être utilisé");
    r.dictate();
    assert!(r.cleanup_requests().is_empty(), "aucun appel au modèle");
    assert_eq!(r.paster.pasted()[0].0, "bonjour à tous ");
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Short);
}

#[test]
fn a_spelled_code_cut_by_a_decimal_comma_is_pasted_joined_and_the_history_keeps_what_was_heard() {
    // Dictée réelle du 03/11/2026 : « zéro neuf deux six F A 6 » écrit « 0,926FA6 » par Whisper (docs/ECARTS.md).
    let r = rig("0,926FA6", "ne doit pas être utilisé");
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "0926FA6 ");
    assert_eq!(r.history.items()[0].raw_text, "0,926FA6");
}

#[test]
fn literal_mode_pastes_what_was_heard_with_the_dictionary_applied() {
    let r = rig_with(
        AppSettings { rewrite_mode: scriibe_core::modes::RewriteMode::Literal, ..local_settings() },
        "voir le projet scribe demain matin",
        "x",
        true,
    );
    r.config.set_dictionary(UserDictionary {
        words: vec![],
        corrections: vec![Correction { heard: "scribe".into(), written: "Scriibe".into() }],
    });
    r.dictate();
    assert!(r.cleanup_requests().is_empty());
    assert_eq!(r.paster.pasted()[0].0, "voir le projet Scriibe demain matin ");
    let d = &r.history.items()[0];
    assert_eq!((d.corrections, d.timing.as_ref().unwrap().outcome), (1, Cleanup::None));
}

#[test]
fn the_dictionary_is_applied_before_and_after_the_model() {
    let r = rig("on parle de scribe ce matin avec lui", "On parle de scribe ce matin avec lui.");
    r.config.set_dictionary(UserDictionary {
        words: vec!["Scriibe".into()],
        corrections: vec![Correction { heard: "scribe".into(), written: "Scriibe".into() }],
    });
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "On parle de Scriibe ce matin avec lui. ");
    // Le modèle rend « scribe » : le contrôle mot à mot rétablit déjà « Scriibe » (dicté, corrigé avant le modèle), reste une seule correction.
    assert_eq!(r.history.items()[0].corrections, 1);
}

#[test]
fn a_missing_deepgram_key_is_explained() {
    let r = rig_full(local_settings(), "x", "x", true, StaticSecrets::default(), Arc::new(NoGuesser));
    r.dictate();
    assert_eq!(r.indicator.last(), Some(message("Clé Deepgram manquante — voir Profil")));
    assert!(!r.controller.is_busy() && r.paster.pasted().is_empty() && r.dictations().is_empty());
}

#[test]
fn a_refused_microphone_shows_the_clear_message_and_the_journal_keeps_the_system_text() {
    let r = rig("x", "x");
    r.recorder.fail_to_start(scriibe_platform::mic_open::MIC_UNAVAILABLE);
    r.recorder.set_open_failure_trace("étape « ouverture » : The requested stream configuration is not supported by the device");
    r.key_down();
    assert!(!r.controller.is_recording());
    assert_eq!(r.indicator.states(), vec![message(scriibe_platform::mic_open::MIC_UNAVAILABLE)]);
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("not supported by the device"), "{log}");
    assert!(!format!("{:?}", r.indicator.states()).contains("not supported"));
}

#[test]
fn a_microphone_that_times_out_shows_the_message_of_the_system() {
    let r = rig("x", "x");
    r.recorder.fail_to_start(scriibe_platform::mic_open::MIC_TIMEOUT);
    r.key_down();
    assert!(!r.controller.is_recording());
    assert_eq!(r.indicator.states(), vec![message(scriibe_platform::mic_open::MIC_TIMEOUT)]);
}

#[test]
fn a_microphone_that_will_not_open_is_reported_and_nothing_starts() {
    let r = rig("x", "x");
    r.recorder.fail_to_start("Aucun micro disponible");
    r.key_down();
    assert!(!r.controller.is_recording());
    assert_eq!(r.indicator.states(), vec![message("Aucun micro disponible")]);
    assert!(r.media.calls().is_empty() && r.sounds.played().is_empty());
    r.key_up();
    assert_eq!(r.recorder.stops(), 0);
}

#[test]
fn the_pressed_key_is_ignored_while_a_dictation_is_being_processed() {
    let r = rig_with(local_settings(), "bonjour tout le monde on commence", "Bonjour tout le monde, on commence.", false);
    r.dictate();
    assert!(r.controller.is_busy(), "le traitement attend son tour dans l'exécuteur");
    r.key_down();
    assert!(!r.controller.is_recording());
    assert_eq!(r.recorder.starts().len(), 1, "le micro ne s'ouvre pas deux fois");
    r.executor.run_all("");
    assert!(!r.controller.is_busy());
    assert_eq!(r.paster.pasted().len(), 1);
    r.key_up();
    // Une fois libre, une nouvelle dictée démarre.
    r.dictate();
    assert_eq!(r.recorder.starts().len(), 2);
}

#[test]
fn warm_up_starts_while_the_person_is_still_speaking() {
    let r = rig_with(local_settings(), "x", "x", false);
    r.key_down();
    r.executor.run_all("prechauffage");
    assert_eq!(r.warm_up_requests().len(), 1, "le modèle de mise au propre est préchauffé avec le vrai prompt");
    assert_eq!(r.transcription_requests(), 0);
    let prompt = r.warm_up_requests()[0]["messages"].to_string();
    assert!(!prompt.is_empty());
}

#[test]
fn preload_reads_both_prompts_at_launch_without_any_key() {
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..local_settings() };
    let r = rig_with(settings, "x", "x", true);
    r.controller.preload();
    r.executor.run_all("");
    assert_eq!(r.warm_up_requests().len(), 2, "mise au propre puis traduction");
    assert!(!r.warm_up_requests()[0]["messages"].to_string().contains("anglais"));
    assert!(r.warm_up_requests()[1]["messages"].to_string().contains("anglais"));
    assert!(r.world.spawns().iter().any(|s| s.args.iter().any(|a| a.contains("ggml-large-v3-turbo"))), "Whisper est lancé");
    assert!(r.recorder.starts().is_empty(), "aucun micro ouvert");
}

#[test]
fn a_changed_model_or_mode_reloads_the_preload_once_the_change_is_stable() {
    let r = rig_with(local_settings(), "x", "x", true);
    let tick = |millis: u64| {
        r.clock.advance(Duration::from_millis(millis));
        r.controller.tick();
        r.executor.run_all("prechargement");
    };
    tick(600); // premier relevé : celui du lancement
    tick(600);
    assert!(r.warm_up_requests().is_empty(), "rien n'a changé : rien n'est relancé");
    r.config.change(|s| s.rewrite_mode = scriibe_core::modes::RewriteMode::Formal);
    tick(600); // vu pour la première fois
    tick(600);
    assert!(r.warm_up_requests().is_empty(), "le changement doit durer 1,5 s");
    r.config.change(|s| s.rewrite_mode = scriibe_core::modes::RewriteMode::Tech);
    tick(600); // un autre choix repart de zéro
    tick(600);
    assert!(r.warm_up_requests().is_empty(), "un autre choix repart de zéro");
    tick(1000);
    assert_eq!(r.warm_up_requests().len(), 2, "mise au propre puis traduction rechargées, une seule fois");
    tick(600);
    tick(1600);
    assert_eq!(r.warm_up_requests().len(), 2, "plus de changement : plus de rechargement");
}

#[test]
fn whisper_is_started_at_the_press_and_reused_for_the_transcription() {
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..local_settings() };
    let r = rig_with(settings, "x", "Bonjour tout le monde, on commence.", false);
    r.world.route_fixed("/inference", 200, r#"{"text": " bonjour tout le monde on commence"}"#);
    r.key_down();
    r.executor.run_all("prechauffage");
    let launches = r.world.spawns().len();
    assert!(
        r.world.spawns().iter().any(|s| s.args.iter().any(|a| a.contains("ggml-large-v3-turbo"))),
        "Whisper est lancé avec le modèle repéré"
    );
    r.key_up();
    r.executor.run_all("");
    assert_eq!(r.world.spawns().len(), launches, "la transcription réutilise le serveur déjà lancé");
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde, on commence. ");
}

/// D5 (`docs/ECARTS.md`) : le filtre des phrases connues vaut pour tous les moteurs, Deepgram compris.
#[test]
fn a_known_invented_phrase_is_dropped_whatever_the_engine() {
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Deepgram, ..local_settings() };
    let r = rig_with(settings, "Thank you for watching", "x", true);
    r.dictate();
    assert_eq!(r.indicator.last(), Some(message("Rien entendu")));
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("phrase inventée par Deepgram"), "{log}");
}

#[test]
fn a_phrase_invented_by_whisper_is_dropped() {
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..local_settings() };
    let r = rig_with(settings, "x", "x", true);
    r.world.route_fixed("/inference", 200, r#"{"text": " Sous-titres réalisés para la communauté d'Amara.org"}"#);
    r.dictate();
    assert_eq!(r.indicator.last(), Some(message("Rien entendu")));
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("phrase inventée par Whisper"), "{log}");
}

#[test]
fn shift_added_while_holding_translates_the_dictation() {
    let r = rig("bonjour tout le monde on commence", "Hello everyone, let's get started.");
    r.key_down();
    r.shift_down();
    assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())]);
    r.key_up();
    let sent = r.cleanup_requests();
    assert_eq!(sent.len(), 1);
    assert!(sent[0]["messages"].to_string().contains("anglais"), "{}", sent[0]["messages"]);
    // Pas de typographie française sur un texte traduit.
    assert_eq!(r.paster.pasted()[0].0, "Hello everyone, let's get started. ");
    let d = &r.history.items()[0];
    assert_eq!(d.translation, Some(TranslationLanguage::En));
    assert_eq!(d.timing.as_ref().unwrap().outcome, Cleanup::Translated);
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("traduction anglais"), "{log}");
}

#[test]
fn shift_held_before_the_key_also_translates() {
    let r = rig("bonjour tout le monde on commence", "Hello everyone, let's get started.");
    r.controller.handle_key(KeyEvent::Changed { changed: Key::LeftShift, down: true, held: vec![Key::LeftShift] });
    r.controller.handle_key(KeyEvent::Changed { changed: Key::RightControl, down: true, held: vec![Key::LeftShift, Key::RightControl] });
    assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())]);
    r.controller.handle_key(KeyEvent::Changed { changed: Key::RightControl, down: false, held: vec![Key::LeftShift] });
    assert_eq!(r.history.items()[0].translation, Some(TranslationLanguage::En));
}

/// Carnet du 24/11 (ROADMAP n°25) : le modèle ne rend pas le saut de ligne de tête ; le garde-fou « les signes restent » écartait
/// alors la traduction et le texte partait en français.
#[test]
fn a_translation_keeps_a_leading_line_break_the_model_drops() {
    let r = rig("retour à la ligne et il parle aussi anglais", "And he also speaks English.");
    r.key_down();
    r.shift_down();
    r.key_up();
    assert_eq!(r.paster.pasted()[0].0, "\nAnd he also speaks English. ");
    let d = &r.history.items()[0];
    assert_eq!(d.translation, Some(TranslationLanguage::En));
    assert_eq!(d.timing.as_ref().unwrap().outcome, Cleanup::Translated);
}

/// Un détecteur de langue qui voit du français partout : la « traduction » est restée en français.
struct AlwaysFrench;

impl LanguageGuesser for AlwaysFrench {
    fn odds(&self, _: &str, _: TranslationLanguage) -> Odds {
        Odds { french: 0.95, target: 0.02 }
    }
}

#[test]
fn a_translation_the_guard_rejects_is_pasted_in_french() {
    let r = rig_full(
        local_settings(),
        "bonjour tout le monde on commence",
        "Bonjour tout le monde, on commence.",
        true,
        StaticSecrets::with(KeyKind::Deepgram, "k"),
        Arc::new(AlwaysFrench),
    );
    r.key_down();
    r.shift_down();
    r.key_up();
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde, on commence. ");
    assert_eq!(r.history.items()[0].translation, None);
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Fallback);
    assert_eq!(r.indicator.last(), Some(message("Traduction écartée — collé en français")));
    assert_eq!(r.indicator.translations().last(), Some(&None));
}

#[test]
fn the_translation_model_is_loaded_400_ms_after_shift_and_only_if_still_translating() {
    let r = rig_with(local_settings(), "x", "x", true);
    r.key_down();
    let before = r.warm_up_requests().len();
    r.shift_down();
    r.controller.tick();
    assert_eq!(r.warm_up_requests().len(), before, "trop tôt : Ctrl+Maj+lettre est un raccourci");
    r.clock.advance(Duration::from_millis(450));
    r.controller.tick();
    assert_eq!(r.warm_up_requests().len(), before + 1);
    assert!(r.warm_up_requests().last().unwrap()["messages"].to_string().contains("anglais"));
    r.controller.tick();
    assert_eq!(r.warm_up_requests().len(), before + 1, "une seule fois");
}

#[test]
fn a_shortcut_right_after_shift_never_loads_the_translation_model() {
    let r = rig_with(local_settings(), "x", "x", true);
    r.key_down();
    r.shift_down();
    let before = r.warm_up_requests().len();
    r.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x41), down: true, held: vec![Key::RightControl, Key::Vk(0x41)] });
    r.clock.advance(Duration::from_secs(1));
    r.controller.tick();
    assert_eq!(r.warm_up_requests().len(), before);
}

#[test]
fn without_a_cleanup_engine_shift_does_not_translate() {
    let settings = AppSettings { cleanup_engine: CleanupEngine::None, ..local_settings() };
    let r = rig_with(settings, "bonjour tout le monde on commence", "x", true);
    r.key_down();
    r.shift_down();
    assert!(r.indicator.translations().is_empty());
    r.key_up();
    assert_eq!(r.paster.pasted()[0].0, "bonjour tout le monde on commence ");
    assert_eq!(r.history.items()[0].translation, None);
}

#[test]
fn a_failed_translation_pastes_the_french_text_and_says_so() {
    let r = rig("bonjour tout le monde on commence", "x");
    r.cleanup_fails.store(true, Ordering::SeqCst);
    r.key_down();
    r.shift_down();
    r.key_up();
    assert_eq!(r.paster.pasted()[0].0, "bonjour tout le monde on commence ");
    let last = r.indicator.last().unwrap();
    assert!(matches!(&last, IndicatorState::Message(m) if m.starts_with("Collé en français, sans traduction")), "{last:?}");
    assert_eq!(r.history.items()[0].timing.as_ref().unwrap().outcome, Cleanup::Failed);
    assert_eq!(r.history.items()[0].translation, None);
    assert_eq!(r.indicator.translations().last(), Some(&None));
}

#[test]
fn a_silent_microphone_is_flagged_after_two_seconds_and_the_flag_clears() {
    let r = rig_with(local_settings(), "x", "x", true);
    r.recorder.set_recording(5.0, 0.0005);
    r.key_down();
    r.clock.advance(Duration::from_millis(1500));
    r.controller.tick();
    assert!(r.indicator.mic_levels().is_empty(), "pas avant 2 s");
    r.clock.advance(Duration::from_millis(600));
    r.controller.tick();
    assert_eq!(r.indicator.mic_levels(), vec![scriibe_core::microphone::MicLevel::Silent]);
    // La voix revient.
    r.recorder.set_recording(5.0, 0.05);
    r.controller.tick();
    r.controller.tick();
    assert_eq!(r.indicator.mic_levels(), vec![scriibe_core::microphone::MicLevel::Silent, scriibe_core::microphone::MicLevel::Ok]);
}

#[test]
fn the_level_meter_follows_the_microphone() {
    let r = rig("x", "x");
    r.key_down();
    r.recorder.emit_level(0.4);
    r.recorder.emit_level(0.9);
    assert_eq!(r.indicator.levels(), vec![0.4, 0.9]);
}

#[test]
fn a_paste_that_cannot_be_done_keeps_the_text_in_the_clipboard_and_says_so() {
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    r.paster.set_outcome(PasteOutcome::CopiedOnly("fenêtre en administrateur".into()));
    r.dictate();
    let shortcut = if cfg!(target_os = "macos") { "⌘V" } else { "Ctrl+V" };
    assert_eq!(r.indicator.last(), Some(message(&format!("Copié, à coller avec {shortcut} — fenêtre en administrateur"))));
    assert_eq!(r.history.items().len(), 1, "la dictée est gardée même si le collage a échoué");
}

#[test]
fn the_pause_media_setting_reaches_the_media_control() {
    let r = rig_with(AppSettings { pause_media: true, ..local_settings() }, "x", "x", true);
    r.key_down();
    r.key_up();
    assert_eq!(r.media.calls(), vec!["pause(true)", "resume"]);
}

#[test]
fn restoring_the_clipboard_follows_the_setting() {
    let r = rig_with(
        AppSettings { restore_clipboard: false, ..local_settings() },
        "bonjour tout le monde on commence",
        "Bonjour tout le monde, on commence.",
        true,
    );
    r.dictate();
    assert!(!r.paster.pasted()[0].1);
}

#[test]
fn a_hotkey_changed_in_the_settings_applies_to_the_next_event() {
    let r = rig("x", "x");
    r.config.change(|s| s.hotkey = Hotkey::RightCommand);
    // Ctrl droit ne dicte plus.
    r.key_down();
    assert!(!r.controller.is_recording());
    // ⌘ droite (Mac) dicte.
    r.controller.handle_key(KeyEvent::Changed { changed: Key::RightCommand, down: true, held: vec![Key::RightCommand] });
    assert!(r.controller.is_recording());
}

/// Les touches choisies dans les réglages ne s'appliquent que sous Windows (les identifiants sont ceux de ses codes de touche).
#[cfg(windows)]
#[test]
fn a_chosen_key_combination_dictates_and_the_default_key_no_longer_does() {
    let r = rig("x", "x");
    r.config.change(|s| s.dictation_keys = vec!["left_control".into(), "f9".into()]);
    r.key_down();
    assert!(!r.controller.is_recording(), "Ctrl droit ne dicte plus");
    let f9 = Key::Vk(0x78);
    r.controller.handle_key(KeyEvent::Changed { changed: Key::LeftControl, down: true, held: vec![Key::LeftControl] });
    assert!(!r.controller.is_recording(), "Ctrl gauche seul non plus");
    r.controller.handle_key(KeyEvent::Changed { changed: f9, down: true, held: vec![Key::LeftControl, f9] });
    assert!(r.controller.is_recording());
}

#[test]
fn a_capture_notes_the_keys_held_and_does_not_dictate() {
    let r = rig("x", "x");
    r.controller.start_capture();
    assert_eq!(r.controller.capture().map(|c| (c.keys.len(), c.finished)), Some((0, false)));
    // Ctrl droit (la touche par défaut) ne dicte pas pendant la capture.
    r.key_down();
    assert!(!r.controller.is_recording());
    let f9 = Key::Vk(0x78);
    r.controller.handle_key(KeyEvent::Changed { changed: f9, down: true, held: vec![Key::RightControl, f9] });
    r.controller.handle_key(KeyEvent::Changed { changed: f9, down: false, held: vec![Key::RightControl] });
    assert!(!r.controller.capture().unwrap().finished, "une touche est encore tenue");
    r.controller.handle_key(KeyEvent::Changed { changed: Key::RightControl, down: false, held: vec![] });
    let capture = r.controller.capture().unwrap();
    assert!(capture.finished);
    assert_eq!(capture.keys, vec![Key::RightControl, f9]);
    // Ce qui suit ne change plus le résultat, et rien n'a dicté.
    r.controller.handle_key(KeyEvent::Changed { changed: Key::LeftShift, down: true, held: vec![Key::LeftShift] });
    assert_eq!(r.controller.capture().unwrap().keys.len(), 2);
    assert!(!r.controller.is_recording());
    r.controller.stop_capture();
    assert!(r.controller.capture().is_none());
    r.key_down();
    assert!(r.controller.is_recording(), "la touche dicte de nouveau");
}

/// Une combinaison de touches de modification seules n'ouvre le micro qu'après une courte attente (Windows : les touches réglées).
#[cfg(windows)]
#[test]
fn a_modifier_only_combination_waits_before_listening_and_a_shortcut_never_opens_the_microphone() {
    let r = rig("x", "x");
    r.config.change(|s| s.dictation_keys = vec!["left_control".into(), "left_win".into()]);
    let (control, win) = (Key::LeftControl, Key::Vk(0x5B));
    // Un raccourci : une autre touche arrive avant la fin de l'attente.
    r.controller.handle_key(KeyEvent::Changed { changed: control, down: true, held: vec![control] });
    r.controller.handle_key(KeyEvent::Changed { changed: win, down: true, held: vec![control, win] });
    assert!(!r.controller.is_recording(), "pas tout de suite");
    r.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x41), down: true, held: vec![control, win, Key::Vk(0x41)] });
    std::thread::sleep(std::time::Duration::from_millis(900));
    assert!(!r.controller.is_recording(), "raccourci : le micro ne s'est pas ouvert");
    // Les touches sont relâchées, puis tenues assez longtemps : l'écoute commence.
    r.controller.handle_key(KeyEvent::Changed { changed: control, down: false, held: vec![win] });
    r.controller.handle_key(KeyEvent::Changed { changed: win, down: false, held: vec![] });
    r.controller.handle_key(KeyEvent::Changed { changed: control, down: true, held: vec![control] });
    r.controller.handle_key(KeyEvent::Changed { changed: win, down: true, held: vec![control, win] });
    std::thread::sleep(std::time::Duration::from_millis(900));
    assert!(r.controller.is_recording(), "tenue assez longtemps : l'écoute a commencé");
    r.controller.handle_key(KeyEvent::Changed { changed: win, down: false, held: vec![control] });
    assert!(!r.controller.is_recording());
}

#[test]
fn a_recording_from_a_file_goes_through_the_same_chain() {
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    let wav = scriibe_platform::audio::wav(&vec![1000i16; 32_000]);
    let recording = scriibe_platform::audio::read_wav(&wav).unwrap();
    r.controller.process_recording(recording, scriibe_pipeline::Intent::Dictation, "fichier");
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde, on commence. ");
    assert_eq!(r.history.items().len(), 1);
    assert!(r.recorder.starts().is_empty(), "le micro n'est pas ouvert");
    assert!(r.world.log.lines().join("\n").contains("micro : fichier"));
}

/// Ctrl droit (la touche par défaut), telle que la page le relaie.
const RIGHT_CONTROL_VK: Key = Key::RightControl;

/// Dans la fenêtre de Scriibe, le crochet du système ne reçoit rien : la page relaie les touches et elles dictent.
#[test]
fn keys_relayed_by_the_page_dictate_when_the_system_hook_is_silent() {
    let r = rig("x", "x");
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert!(r.controller.is_recording());
    // Une répétition de la touche tenue ne change rien.
    assert!(!r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, false));
    assert!(!r.controller.is_recording());
    let log = r.world.log.lines().join("\n");
    assert_eq!(log.matches("touches: relayées par la page").count(), 1, "le journal le dit une seule fois");
}

/// Quand le crochet parle (autre fenêtre, ou page ouverte dans un navigateur), la page ne double pas les événements.
/// Dictée dans la fenêtre de Scriibe sans champ de texte : rien n'est collé, le texte est copié et l'indice le dit (n°40 f).
#[test]
fn a_dictation_in_scriibes_own_window_without_a_text_field_is_copied_with_a_hint() {
    let r = rig("bonjour", "Bonjour.");
    r.apps.set(AppInfo { name: "Scriibe".into(), id: Some("scriibe.exe".into()) });
    r.controller.set_own_app_id(Some("scriibe.exe"));
    r.controller.set_page_text_field(false);
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, false));
    assert!(r.paster.pasted().is_empty(), "rien n'est collé");
    assert_eq!(r.paster.copied().len(), 1, "le texte est copié, une fois");
    assert!(r.paster.copied()[0].to_lowercase().starts_with("bonjour"));
    assert!(
        r.indicator.states().contains(&message("Cliquez d'abord dans une autre application — texte copié")),
        "{:?}",
        r.indicator.states()
    );
}

/// Avec un champ de texte au premier plan de la fenêtre de Scriibe (Dictionnaire, mode), la dictée se colle comme avant (S08).
#[test]
fn a_dictation_in_scriibes_own_window_with_a_text_field_is_pasted() {
    let r = rig("bonjour", "Bonjour.");
    r.apps.set(AppInfo { name: "Scriibe".into(), id: Some("scriibe.exe".into()) });
    r.controller.set_own_app_id(Some("scriibe.exe"));
    r.controller.set_page_text_field(true);
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, false));
    assert_eq!(r.paster.pasted().len(), 1);
    assert!(r.paster.copied().is_empty());
}

#[test]
fn keys_relayed_by_the_page_are_ignored_while_the_system_hook_speaks() {
    let r = rig("x", "x");
    r.key_down();
    assert!(r.controller.is_recording());
    assert!(!r.controller.handle_page_key(RIGHT_CONTROL_VK, true), "doublon du crochet");
    r.key_up();
    assert!(!r.controller.handle_page_key(RIGHT_CONTROL_VK, false));
    assert!(!r.controller.is_recording());
    // Le crochet se tait depuis plus d'une seconde (la personne a changé de fenêtre) : la page reprend.
    r.clock.advance(Duration::from_millis(1100));
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert!(r.controller.is_recording());
}

#[test]
fn keys_relayed_by_the_page_do_not_dictate_during_a_capture() {
    let r = rig("x", "x");
    r.controller.start_capture();
    assert!(!r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert_eq!(r.controller.capture().map(|c| c.keys.len()), Some(0), "la capture a son propre relais");
    assert!(!r.controller.is_recording());
}

/// La fenêtre perd le focus pendant l'appui : le relâchement ne sera jamais vu, la dictée doit se terminer.
#[test]
fn losing_the_focus_releases_the_keys_relayed_by_the_page() {
    let r = rig("x", "x");
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
    assert!(r.controller.is_recording());
    r.controller.release_page_keys();
    assert!(!r.controller.is_recording());
    // Sans touche tenue, ne fait rien.
    r.controller.release_page_keys();
}

/// Bug Windows de l'enquête C7 : la touche de dictée est enfoncée **avant** que la fenêtre de Scriibe prenne
/// le focus (le crochet voit l'appui), puis relâchée **dedans** (le crochet se tait, la page ne l'avait pas vue s'enfoncer). Le relâchement
/// n'arrive jamais : la pastille restait sur « j'écoute » jusqu'à l'appui d'une autre touche. Corrigé : la page relaie aussi ce relâchement.
#[test]
fn a_key_pressed_before_the_page_got_the_focus_ends_the_dictation_when_the_page_sees_it_released() {
    let r = rig("x", "x");
    r.key_down();
    assert!(r.controller.is_recording());
    // Le crochet se tait : la fenêtre de Scriibe a pris le focus pendant l'appui.
    r.clock.advance(Duration::from_millis(1100));
    r.controller.handle_page_key(RIGHT_CONTROL_VK, false);
    assert!(!r.controller.is_recording(), "le relâchement vu par la page doit finir la dictée commencée par le crochet");
}

/// Relecture C7, I1 : un appui court (tenir, cliquer sur Scriibe, relâcher en moins d'une seconde) laisse le crochet muet depuis moins de la
/// fenêtre d'écho : le relâchement relayé de la touche de dictée doit quand même finir la dictée.
#[test]
fn a_short_press_released_in_the_page_within_a_second_ends_the_dictation() {
    let r = rig("x", "x");
    r.key_down();
    assert!(r.controller.is_recording());
    r.clock.advance(Duration::from_millis(300));
    assert!(r.controller.handle_page_key(RIGHT_CONTROL_VK, false));
    assert!(!r.controller.is_recording(), "le crochet avait parlé 300 ms plus tôt : le relâchement de la page compte quand même");
    // Une touche qui n'est pas celle de la dictée ne finit rien dans la fenêtre d'écho.
    r.key_down();
    r.clock.advance(Duration::from_millis(300));
    assert!(!r.controller.handle_page_key(Key::Vk(0x41), false));
    assert!(r.controller.is_recording());
    // Un appui relayé dans la fenêtre d'écho reste un doublon ignoré.
    assert!(!r.controller.handle_page_key(RIGHT_CONTROL_VK, true));
}

/// Le relâchement relayé d'une touche inconnue de la page ne sert à rien quand aucune dictée n'est en cours : il est ignoré (et ne change rien).
#[test]
fn a_release_seen_only_by_the_page_is_ignored_without_a_dictation() {
    let r = rig("x", "x");
    assert!(!r.controller.handle_page_key(RIGHT_CONTROL_VK, false));
    assert!(!r.controller.is_recording());
    // Une touche qui n'est pas celle de la dictée, relâchée pendant une dictée : la dictée continue.
    r.key_down();
    r.clock.advance(Duration::from_millis(1100));
    r.controller.handle_page_key(Key::Vk(0x41), false);
    assert!(r.controller.is_recording());
}

/// Relecture C7, M3 : le repli de `handle_page_key` quand la page relaie le relâchement de Maj (touche de traduction) alors que la dictée
/// a commencé par le crochet. Maj n'est pas la touche de dictée : ni dans la fenêtre d'écho ni après, ce relâchement ne finit rien et ne
/// traduit rien ; la dictée finit au relâchement de sa propre touche.
#[test]
fn a_shift_released_in_the_page_during_a_dictation_neither_ends_it_nor_translates() {
    for silent_for in [300, 1100] {
        let r = rig("bonjour", "bonjour");
        r.key_down();
        r.clock.advance(Duration::from_millis(silent_for));
        r.controller.handle_page_key(Key::LeftShift, false);
        r.controller.handle_page_key(Key::RightShift, false);
        assert!(r.controller.is_recording(), "Maj relâchée à {silent_for} ms : la dictée continue");
        assert!(r.indicator.translations().is_empty(), "un relâchement ne traduit pas");
        r.controller.handle_page_key(RIGHT_CONTROL_VK, false);
        assert!(!r.controller.is_recording(), "le relâchement de la touche de dictée finit la dictée ({silent_for} ms)");
    }
}

/// Maj enfoncée **dans** la page pendant une dictée commencée par le crochet : la traduction démarre (la page relaie l'appui, hors fenêtre
/// d'écho) ; son relâchement ne l'annule pas ; la dictée finit au relâchement de sa touche et reste traduite.
#[test]
fn a_shift_pressed_and_released_in_the_page_translates_the_dictation_the_hook_started() {
    let r = rig("bonjour tout le monde on commence", "Hello everyone, let's get started.");
    r.key_down();
    r.clock.advance(Duration::from_millis(1100));
    assert!(r.controller.handle_page_key(Key::LeftShift, true));
    assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())]);
    r.controller.handle_page_key(Key::LeftShift, false);
    assert!(r.controller.is_recording(), "relâcher Maj ne finit pas la dictée");
    assert_eq!(r.indicator.translations().len(), 1, "ni ne défait la traduction");
    r.controller.handle_page_key(RIGHT_CONTROL_VK, false);
    assert!(!r.controller.is_recording());
    assert_eq!(r.history.items()[0].translation, Some(TranslationLanguage::En));
}

/// M3 : dictée à combinaison (Ctrl gauche + F9, tenue par le crochet) dont **une seule** touche est relâchée dans la page : n'importe
/// laquelle finit la dictée, dans la fenêtre d'écho comme après ; une autre touche relâchée ne la touche pas. Sous Windows et sur Mac
/// seulement (les identifiants du réglage sont ceux de leurs codes de touche).
#[cfg(any(windows, target_os = "macos"))]
#[test]
fn releasing_one_key_of_a_combination_in_the_page_ends_the_dictation() {
    let (control, f9) = (Key::LeftControl, Key::Vk(0x78));
    for (released, silent_for) in [(f9, 300), (control, 300), (f9, 1100), (control, 1100)] {
        let r = rig("x", "x");
        r.config.change(|s| s.dictation_keys = vec!["left_control".into(), "f9".into()]);
        r.controller.handle_key(KeyEvent::Changed { changed: control, down: true, held: vec![control] });
        r.controller.handle_key(KeyEvent::Changed { changed: f9, down: true, held: vec![control, f9] });
        assert!(r.controller.is_recording(), "la combinaison est tenue");
        r.clock.advance(Duration::from_millis(silent_for));
        r.controller.handle_page_key(Key::Vk(0x41), false);
        assert!(r.controller.is_recording(), "une touche étrangère relâchée ne finit rien ({silent_for} ms)");
        r.controller.handle_page_key(released, false);
        assert!(!r.controller.is_recording(), "{released:?} relâchée à {silent_for} ms : la dictée est finie");
    }
}

/// Journal ajouté par l'enquête C7 : une écoute de plus de 15 s laisse **une** ligne (état du crochet et de la page, appli au premier plan),
/// sans rien de ce qui est dit ni des touches tapées.
#[test]
fn a_long_listening_leaves_one_journal_line() {
    let r = rig("x", "x");
    r.key_down();
    r.clock.advance(Duration::from_secs(5));
    r.controller.tick();
    assert!(!r.world.log.lines().join("\n").contains("écoute depuis plus de 15 s"), "pas avant 15 s");
    r.clock.advance(Duration::from_secs(11));
    r.controller.tick();
    r.controller.tick();
    let log = r.world.log.lines().join("\n");
    assert_eq!(log.matches("écoute depuis plus de 15 s").count(), 1, "une seule fois par dictée");
    assert!(log.contains("dernier événement du crochet il y a 16 s"));
    assert!(log.contains("touches tenues vues par la page : 0"));
    // Une dictée suivante a droit à sa ligne.
    r.key_up();
    r.key_down();
    r.clock.advance(Duration::from_secs(16));
    r.controller.tick();
    assert_eq!(r.world.log.lines().join("\n").matches("écoute depuis plus de 15 s").count(), 2);
}

/// La dictée annulée par une autre touche dit depuis combien de temps elle écoutait (sans nommer la touche tapée).
#[test]
fn a_cancelled_dictation_says_how_long_it_listened() {
    let r = rig("x", "x");
    r.key_down();
    r.clock.advance(Duration::from_millis(21_500));
    r.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x41), down: true, held: vec![Key::RightControl, Key::Vk(0x41)] });
    assert!(!r.controller.is_recording());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("dictée: annulée (une autre touche a été tapée) après 21.5 s d'écoute"), "{log}");
}

// --- Mode mains libres (tâche 11) : un appui court lance l'écoute, un second appui l'arrête.

fn hands_free_rig() -> Rig {
    rig_with(AppSettings { hands_free: true, ..local_settings() }, "bonjour tout le monde", "Bonjour tout le monde.", true)
}

impl Rig {
    fn escape(&self) {
        self.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x1B), down: true, held: vec![Key::Vk(0x1B)] });
    }
}

#[test]
fn hands_free_a_short_press_starts_listening_and_keeps_listening_after_the_key_is_released() {
    let r = hands_free_rig();
    r.key_down();
    r.clock.advance(Duration::from_millis(120));
    r.key_up();
    assert!(r.controller.is_recording(), "l'écoute continue sans la touche");
    assert_eq!((r.recorder.starts().len(), r.recorder.stops()), (1, 0));
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening]);
    assert_eq!(r.transcription_requests(), 0);
    assert!(r.paster.pasted().is_empty());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("appui court (0.12 s) — mains libres"), "{log}");
}

#[test]
fn hands_free_a_second_press_stops_listening_and_starts_the_transcription() {
    let r = hands_free_rig();
    r.key_down();
    r.key_up();
    r.clock.advance(Duration::from_secs(5));
    r.key_down();
    assert!(!r.controller.is_recording());
    assert_eq!(r.recorder.stops(), 1);
    assert_eq!(r.paster.pasted(), vec![("Bonjour tout le monde. ".to_string(), true)]);
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Working, IndicatorState::Done]);
    // Le relâchement de ce second appui ne relance ni n'annule rien.
    r.key_up();
    assert_eq!((r.recorder.starts().len(), r.recorder.stops(), r.paster.pasted().len()), (1, 1, 1));
    assert_eq!(r.history.items().len(), 1);
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("second appui — fin de l'écoute mains libres"), "{log}");
}

#[test]
fn hands_free_a_held_press_keeps_the_current_behaviour() {
    let r = hands_free_rig();
    r.key_down();
    r.clock.advance(Duration::from_millis(900));
    r.key_up();
    assert!(!r.controller.is_recording());
    assert_eq!(r.paster.pasted(), vec![("Bonjour tout le monde. ".to_string(), true)]);
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Working, IndicatorState::Done]);
}

#[test]
fn hands_free_the_press_is_short_up_to_the_threshold_and_held_from_it() {
    let just_under = hands_free_rig();
    just_under.key_down();
    just_under.clock.advance(Duration::from_millis(399));
    just_under.key_up();
    assert!(just_under.controller.is_recording());
    let at_threshold = hands_free_rig();
    at_threshold.key_down();
    at_threshold.clock.advance(Duration::from_millis(400));
    at_threshold.key_up();
    assert!(!at_threshold.controller.is_recording());
}

#[test]
fn hands_free_escape_cancels_the_listening_without_a_trace() {
    let r = hands_free_rig();
    r.key_down();
    r.key_up();
    r.clock.advance(Duration::from_secs(3));
    r.escape();
    assert!(!r.controller.is_recording());
    assert_eq!(r.recorder.stops(), 1);
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Hidden]);
    assert_eq!(r.media.calls(), vec!["pause(false)", "resume"]);
    assert_eq!(r.transcription_requests(), 0);
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("dictée: annulée (Échap) après 3.0 s d'écoute"), "{log}");
    // Le prochain appui court recommence normalement.
    r.key_down();
    r.key_up();
    assert!(r.controller.is_recording());
}

#[test]
fn hands_free_typing_while_listening_hands_free_does_not_cancel() {
    let r = hands_free_rig();
    r.key_down();
    r.key_up();
    r.controller.handle_key(KeyEvent::Changed { changed: Key::Vk(0x41), down: true, held: vec![Key::Vk(0x41)] });
    assert!(r.controller.is_recording(), "on peut écrire ailleurs pendant que Scriibe écoute");
}

#[test]
fn escape_does_nothing_without_a_hands_free_listening() {
    // Sans mains libres, et pendant un appui maintenu, Échap reste une touche ordinaire : l'appui maintenu se comporte comme avant.
    let r = rig("x", "x");
    r.escape();
    assert!(r.indicator.states().is_empty() && r.recorder.starts().is_empty());
    let on = hands_free_rig();
    on.escape();
    assert!(on.indicator.states().is_empty() && on.recorder.starts().is_empty());
}

#[test]
fn hands_free_is_off_by_default_so_a_short_press_is_a_brush_of_the_key() {
    assert!(!AppSettings::default().hands_free);
    let r = rig("x", "x");
    r.recorder.set_recording(0.2, 0.05);
    r.key_down();
    r.key_up();
    assert!(!r.controller.is_recording());
    assert_eq!(r.indicator.states(), vec![IndicatorState::Listening, IndicatorState::Hidden]);
}

// --- Espace entre deux dictées. La règle elle-même est testée dans `scriibe_core::spacing` ;
// ici, le branchement : espace après le collage, historique intact, sélection, collage manqué, appli inconnue.

/// Deux dictées à la suite (la seconde `delay` secondes après la fin de la première) : ce qui a été collé.
fn two_dictations(r: &Rig, delay: u64) -> Vec<String> {
    r.dictate();
    r.clock.advance(Duration::from_secs(delay));
    r.dictate();
    r.paster.pasted().into_iter().map(|(text, _)| text).collect()
}

#[test]
fn spacing_every_dictation_is_pasted_with_a_trailing_space_but_the_history_is_not() {
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    let pasted = two_dictations(&r, 10);
    assert_eq!(pasted, vec!["Bonjour tout le monde, on commence. ", "Bonjour tout le monde, on commence. "]);
    assert!(pasted.iter().all(|p| !p.starts_with(' ')), "rien n'est ajouté devant la dictée suivante");
    let items = r.history.items();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|d| d.final_text == "Bonjour tout le monde, on commence."), "l'historique n'a pas l'espace ajoutée");
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("collage: 36 signes"), "{log}");
}

#[test]
fn spacing_the_space_does_not_depend_on_the_app_nor_on_the_delay() {
    // Sous Linux (Wayland) l'appli est « Inconnue » : la règle ne la regarde pas.
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    r.apps.set(AppInfo { name: "Inconnue".into(), id: None });
    let pasted = two_dictations(&r, 600);
    assert_eq!(pasted, vec!["Bonjour tout le monde, on commence. ", "Bonjour tout le monde, on commence. "]);
}

#[test]
fn spacing_a_translation_into_english_gets_the_space_too() {
    let r = rig("bonjour tout le monde on commence", "Hello everyone, let's get started.");
    r.key_down();
    r.shift_down();
    r.key_up();
    r.key_down();
    r.shift_down();
    r.key_up();
    let pasted = r.paster.pasted();
    assert_eq!(pasted[0].0, "Hello everyone, let's get started. ");
    assert_eq!(pasted[1].0, "Hello everyone, let's get started. ");
    assert_eq!(r.history.items()[1].final_text, "Hello everyone, let's get started.");
}

#[test]
fn spacing_a_selection_replacement_gets_no_space() {
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    r.paster.set_selection(true);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "bonjour tout le monde, on commence");
}

#[test]
fn spacing_a_paste_that_only_copied_gets_the_same_text_and_the_next_one_is_unchanged() {
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde, on commence.");
    r.paster.set_outcome(PasteOutcome::CopiedOnly("fenêtre en administrateur".into()));
    r.dictate();
    r.paster.set_outcome(PasteOutcome::Pasted);
    r.dictate();
    assert_eq!(r.paster.pasted()[1].0, "Bonjour tout le monde, on commence. ");
}

#[test]
fn spacing_a_model_that_writes_no_final_stop_does_not_glue_the_phrases() {
    // Essai de l'auteur : Whisper « small » n'écrit pas toujours de point final.
    let r = rig("bonjour tout le monde on commence", "Bonjour tout le monde on commence");
    let pasted = two_dictations(&r, 10);
    assert_eq!(pasted, vec!["Bonjour tout le monde on commence ", "Bonjour tout le monde on commence "]);
    assert!(r.history.items().iter().all(|d| d.final_text == "Bonjour tout le monde on commence"));
}

// ---- Commandes vocales sur du texte sélectionné ----

const SECRET: &str = "SECRET-123 mot";

/// Cas 1 et 2 : phrase de commande (avec ponctuation et majuscule) sur une sélection → la commande s'exécute, rien n'est collé ni gardé.
#[test]
fn commands_101_the_phrase_on_a_selection_adds_it_to_the_dictionary_and_pastes_nothing() {
    let r = rig("Ajoute au Dictionnaire !", "ne doit pas servir");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);
    assert!(r.paster.pasted().is_empty(), "rien n'est collé");
    assert!(r.dictations().is_empty(), "une commande n'entre pas dans l'historique");
    assert!(r.cleanup_requests().is_empty(), "le modèle de mise au propre n'est pas appelé");
    assert!(r.indicator.states().contains(&message("Ajouter au dictionnaire — complète « Écrit »")), "{:?}", r.indicator.states());
    assert!(!r.controller.is_busy());
}

/// Cas 3 : une phrase plus longue n'est pas une commande ; la dictée remplace la sélection, et la sélection n'est même pas lue.
#[test]
fn commands_103_a_longer_sentence_is_dictated_and_the_selection_is_not_read() {
    let r = rig("ajouter au dictionnaire le mot cri be", "Ajouter au dictionnaire le mot cri be.");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(r.paster.pasted().len(), 1);
    assert_eq!(r.paster.selected_reads(), 0, "pas de ⌘C pour une dictée qui n'est pas une commande");
    assert!(r.commands.heard.lock().unwrap().is_empty());
}

/// Une dictée ordinaire ne lit jamais la sélection (pas de ⌘C inutile).
#[test]
fn commands_101b_an_ordinary_dictation_never_reads_the_selection() {
    let r = rig("bonjour tout le monde", "Bonjour tout le monde.");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(r.paster.selected_reads(), 0);
    assert_eq!(r.paster.pasted().len(), 1);
}

/// Cas 4 : sans sélection, la phrase est collée comme du texte, sans message de commande.
#[test]
fn commands_104_without_a_selection_the_phrase_is_pasted_as_text() {
    let r = rig("Ajouter au dictionnaire", "Ajouter au dictionnaire.");
    r.dictate();
    assert_eq!(r.paster.selected_reads(), 1);
    assert_eq!(
        r.paster.pasted(),
        vec![("Ajouter au dictionnaire ".to_string(), true)],
        "la phrase est collée telle quelle, comme un texte"
    );
    assert_eq!(r.history.items().len(), 1);
    assert!(r.commands.heard.lock().unwrap().is_empty());
    assert_eq!(r.indicator.states().last(), Some(&IndicatorState::Done));
}

/// Cas 5 : en anglais, avec la langue anglaise.
#[test]
fn commands_105_the_english_phrase_works_with_the_english_language() {
    let settings = AppSettings { language: scriibe_core::settings::DictationLanguage::EN, ..local_settings() };
    let r = rig_with(settings, "Add to dictionary.", "x", true);
    r.paster.set_selected(FakeSelected::Text("scree bee".into()));
    r.dictate();
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["scree bee".to_string()]);
}

/// Cas 6 : une phrase choisie dans les réglages remplace celles par défaut ; l'interrupteur général coupe tout.
#[test]
fn commands_106_custom_phrase_and_the_general_switch() {
    let mut settings = local_settings();
    settings
        .voice_commands
        .for_language_mut(scriibe_core::commands::Lang::FR)
        .insert("dictionnaire.ajouter".into(), vec!["mémorise ça".into()]);
    let r = rig_with(settings.clone(), "Mémorise ça.", "x", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);

    let r = rig_with(settings, "Ajouter au dictionnaire", "Ajouter au dictionnaire.", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert!(r.commands.heard.lock().unwrap().is_empty(), "l'ancienne phrase ne marche plus");

    let off = AppSettings { voice_commands_enabled: false, ..local_settings() };
    let r = rig_with(off, "Ajouter au dictionnaire", "Ajouter au dictionnaire.", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!((r.paster.selected_reads(), r.paster.pasted().len()), (0, 1), "interrupteur coupé : texte ordinaire");
}

/// Cas 7 : presse-papiers non textuel (ou autre lecture impossible) → la commande n'est pas faite, la phrase est collée, la pastille le dit.
#[test]
fn commands_107_an_unreadable_selection_pastes_the_phrase_and_says_why() {
    let r = rig("Ajouter au dictionnaire", "Ajouter au dictionnaire.");
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::ClipboardNotText));
    r.dictate();
    assert_eq!(r.paster.pasted().len(), 1);
    assert!(r.commands.heard.lock().unwrap().is_empty());
    let states = r.indicator.states();
    assert!(
        states
            .contains(&message("Commande non faite : le presse-papiers contient autre chose que du texte — phrase collée comme du texte")),
        "{states:?}"
    );
}

/// Une sélection trop longue ou sur plusieurs lignes ne va pas au dictionnaire : rien n'est collé (la sélection reste intacte).
#[test]
fn commands_108_a_long_or_multiline_selection_is_refused_without_pasting() {
    for selected in ["un\ndeux", &"a".repeat(81)] {
        let r = rig("Ajouter au dictionnaire", "x");
        r.paster.set_selected(FakeSelected::Text(selected.to_string()));
        r.dictate();
        assert!(r.paster.pasted().is_empty() && r.commands.heard.lock().unwrap().is_empty());
        assert!(r.indicator.states().iter().any(|s| matches!(s, IndicatorState::Message(m) if m.starts_with("Sélection trop longue"))));
    }
}

/// Une erreur de la page (fenêtre impossible à ouvrir) est dite par un texte fixe.
#[test]
fn commands_109_a_failure_of_the_window_is_said_with_a_fixed_message() {
    let r = rig("Ajouter au dictionnaire", "x");
    *r.commands.fail_with.lock().unwrap() = Some("Scriibe n'a pas pu ouvrir sa fenêtre");
    r.paster.set_selected(FakeSelected::Text(SECRET.into()));
    r.dictate();
    assert!(r.paster.pasted().is_empty());
    assert!(r.indicator.states().contains(&message("Scriibe n'a pas pu ouvrir sa fenêtre")));
}

/// Cas 8 : aucune trace de la sélection dans le journal, l'historique, la pastille, ce qui est collé ou les requêtes envoyées aux services.
#[test]
fn commands_110_no_trace_of_the_selection_anywhere() {
    for failure in [None, Some("Scriibe n'a pas pu ouvrir sa fenêtre")] {
        let r = rig("Ajouter au dictionnaire", "x");
        *r.commands.fail_with.lock().unwrap() = failure;
        r.paster.set_selected(FakeSelected::Text(SECRET.into()));
        r.dictate();
        let log = r.world.log.lines().join("\n");
        assert!(log.contains("commande: dictionnaire.ajouter (sélection : 14 signes)"), "le journal ne garde que la longueur : {log}");
        let everything = format!(
            "{log}|{:?}|{:?}|{:?}|{:?}",
            r.history.items(),
            r.indicator.states(),
            r.paster.pasted(),
            r.world.requests().iter().map(|q| String::from_utf8_lossy(&q.body).to_string() + &q.url).collect::<Vec<_>>()
        );
        assert!(!everything.contains("SECRET"), "la sélection a laissé une trace : {everything}");
    }
    // Lecture impossible : la raison est un texte fixe, pas la sélection.
    let r = rig("Ajouter au dictionnaire", "x");
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::NotTrusted));
    r.dictate();
    assert!(r.world.log.lines().join("\n").contains("autorisation Accessibilité manquante"));
    // Le type lui-même ne montre pas son contenu.
    assert!(!format!("{:?}", SelectedText::new(SECRET)).contains("SECRET"));
}

// ---- Commandes « caractères autour » (tâche 7) ----

/// Ce que la commande colle : un seul collage (donc un seul ⌘Z), qui remplace la sélection restée active.
fn surrounded(raw: &'static str, selected: &str, language: scriibe_core::settings::DictationLanguage) -> (Vec<String>, Rig) {
    let r = rig_with(AppSettings { language, ..local_settings() }, raw, "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text(selected.into()));
    r.dictate();
    (r.paster.pasted().into_iter().map(|(t, _)| t).collect(), r)
}

#[test]
fn commands_201_parentheses_replace_the_selection_with_one_paste() {
    use scriibe_core::settings::DictationLanguage as Lang;
    let (pasted, r) = surrounded("Entre parenthèses.", "cri be", Lang::FR);
    assert_eq!(pasted, vec!["(cri be)".to_string()], "un seul collage : un seul ⌘Z annule");
    assert!(r.dictations().is_empty(), "une commande n'entre pas dans l'historique");
    assert!(r.cleanup_requests().is_empty(), "le modèle de mise au propre n'est pas appelé");
    assert_eq!(r.paster.selected_reads(), 1);
    assert!(r.indicator.states().contains(&IndicatorState::Done), "{:?}", r.indicator.states());
    assert_eq!(surrounded("Put it in parentheses.", "cri be", Lang::EN).0, vec!["(cri be)".to_string()]);
}

#[test]
fn commands_202_quotes_are_french_guillemets_or_english_marks_by_the_language_spoken() {
    use scriibe_core::settings::DictationLanguage as Lang;
    assert_eq!(surrounded("Entre guillemets", "cri be", Lang::FR).0, vec!["«\u{a0}cri be\u{a0}»".to_string()]);
    assert_eq!(surrounded("In quotes.", "cri be", Lang::EN).0, vec!["\"cri be\"".to_string()]);
    // « Plusieurs langues » : la langue de la phrase dite décide, pas celle des réglages.
    assert_eq!(surrounded("Mets entre guillemets", "cri be", Lang::MULTI).0, vec!["«\u{a0}cri be\u{a0}»".to_string()]);
    assert_eq!(surrounded("Put in quotation marks", "cri be", Lang::MULTI).0, vec!["\"cri be\"".to_string()]);
}

#[test]
fn commands_203_brackets_and_braces() {
    use scriibe_core::settings::DictationLanguage as Lang;
    assert_eq!(surrounded("Entre crochets", "cri be", Lang::FR).0, vec!["[cri be]".to_string()]);
    assert_eq!(surrounded("In square brackets", "cri be", Lang::EN).0, vec!["[cri be]".to_string()]);
    assert_eq!(surrounded("Entre accolades", "cri be", Lang::FR).0, vec!["{cri be}".to_string()]);
    assert_eq!(surrounded("In curly brackets", "cri be", Lang::EN).0, vec!["{cri be}".to_string()]);
}

#[test]
fn commands_204_blanks_at_the_edges_stay_outside_and_lines_are_kept() {
    use scriibe_core::settings::DictationLanguage as Lang;
    assert_eq!(surrounded("Entre parenthèses", "un mot ", Lang::FR).0, vec!["(un mot) ".to_string()]);
    assert_eq!(
        surrounded("Entre crochets", "\n une ligne\net une autre\n", Lang::FR).0,
        vec!["\n [une ligne\net une autre]\n".to_string()]
    );
}

#[test]
fn commands_205_without_a_selection_or_with_a_longer_sentence_the_phrase_is_dictated() {
    use scriibe_core::settings::DictationLanguage as Lang;
    let r = rig("Entre parenthèses", "Entre parenthèses.");
    r.dictate(); // aucune sélection
    assert_eq!(r.paster.pasted().len(), 1);
    assert_eq!(r.paster.pasted()[0].0, "Entre parenthèses ");
    let (pasted, r) = surrounded("Mets le tout entre parenthèses", "cri be", Lang::FR);
    assert_eq!(pasted, vec!["Mets le tout entre parenthèses ".to_string()]);
    assert_eq!(r.paster.selected_reads(), 0, "pas de ⌘C pour une dictée qui n'est pas une commande");
}

#[test]
fn commands_206_a_blank_selection_is_not_wrapped() {
    use scriibe_core::settings::DictationLanguage as Lang;
    let (pasted, r) = surrounded("Entre parenthèses", "  \n ", Lang::FR);
    assert!(pasted.is_empty());
    assert!(r.indicator.states().contains(&message("Rien à entourer (la sélection est vide)")), "{:?}", r.indicator.states());
}

#[test]
fn commands_207_an_unreadable_selection_pastes_the_phrase_and_says_why() {
    let r = rig("Entre guillemets", "Entre guillemets.");
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::NotTrusted));
    r.dictate();
    assert_eq!(r.paster.pasted().len(), 1);
    assert_eq!(r.paster.pasted()[0].0, "Entre guillemets ");
    assert!(r
        .indicator
        .states()
        .contains(&message("Commande non faite : autorisation Accessibilité manquante — phrase collée comme du texte")));
}

/// M1 (chantier 5) : une commande ratée sans la touche (sélection illisible) garde sa capsule persistante et son son d'erreur
/// même si la traduction échoue et remplace la note : la décision ne dépend plus d'une comparaison de chaînes.
#[test]
fn commands_213_a_failed_command_stays_an_error_even_when_the_translation_overwrites_the_note() {
    let r = rig("Entre guillemets", "x");
    r.cleanup_fails.store(true, Ordering::SeqCst);
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::NotTrusted));
    r.key_down();
    r.shift_down();
    r.key_up();
    let failures = r.indicator.failures();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(
        failures[0],
        failure(FailureKind::NotDone, "Commande non faite : autorisation Accessibilité manquante — phrase collée comme du texte")
    );
    assert_eq!(error_sounds(&r), 1);
}

/// M2 : la même commande ratée, quand le collage se fait en simple copie : l'erreur reste affichée (avec le son) et dit aussi « copié ».
#[test]
fn commands_214_a_failed_command_stays_an_error_when_the_paste_is_only_a_copy() {
    let r = rig("Entre guillemets", "Entre guillemets.");
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::NotTrusted));
    r.paster.set_outcome(PasteOutcome::CopiedOnly("autorisation manquante".into()));
    r.dictate();
    let failures = r.indicator.failures();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].kind, FailureKind::NotDone);
    assert!(failures[0].message.starts_with("Commande non faite : autorisation Accessibilité manquante"), "{failures:?}");
    assert!(failures[0].message.contains("Copié, à coller avec"), "{failures:?}");
    assert_eq!(error_sounds(&r), 1);
}

/// 23/11 : sans sélection lisible (l'appli ne la rend pas, ou elle a disparu après un ⌘Z), la commande porte sur la dernière dictée collée :
/// un ⌘Z retire ce collage, puis le texte entouré est collé à sa place. (La phrase « Entre guillemets » sert ici de première dictée.)
#[test]
fn commands_211_without_a_selection_the_last_pasted_dictation_is_wrapped() {
    let r = rig("Entre guillemets", "Entre guillemets.");
    r.dictate(); // aucune sélection, rien à reprendre : la phrase est collée comme du texte
    assert_eq!(r.paster.pasted().len(), 1);
    r.dictate(); // aucune sélection, mais un collage récent dans la même appli
    let pasted: Vec<String> = r.paster.pasted().into_iter().map(|(t, _)| t).collect();
    assert_eq!(pasted.last().map(String::as_str), Some("«\u{a0}Entre guillemets\u{a0}» "), "{pasted:?}");
    assert_eq!(r.paster.shortcuts().len(), 1, "un seul ⌘Z : {:?}", r.paster.shortcuts());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: entourer.guillemets sur la dernière dictée collée (17 signes)"), "{log}");
    assert!(!log.contains("Entre guillemets "), "le texte ne va pas au journal");
}

#[test]
fn commands_212_the_last_paste_is_not_taken_in_another_app_or_when_too_old() {
    let r = rig("Entre guillemets", "Entre guillemets.");
    r.dictate();
    r.apps.set(AppInfo { name: "autre".into(), id: Some("autre.exe".into()) });
    r.dictate();
    assert!(r.paster.shortcuts().is_empty(), "pas de ⌘Z dans une autre appli");
    let r = rig("Entre guillemets", "Entre guillemets.");
    r.dictate();
    r.clock.advance(Duration::from_secs(300));
    r.dictate();
    assert!(r.paster.shortcuts().is_empty(), "pas de ⌘Z sur un collage vieux de 5 minutes");
}

#[test]
fn commands_208_a_paste_that_only_copied_says_so() {
    let r = rig_with(local_settings(), "Entre parenthèses", "x", true);
    r.paster.set_outcome(PasteOutcome::CopiedOnly("fenêtre en administrateur".into()));
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert!(r.indicator.states().iter().any(|s| matches!(s, IndicatorState::Message(m) if m.starts_with("Copié, à coller avec"))));
}

/// Cas 8 : le journal ne garde que l'identifiant et la longueur ; ni historique, ni pastille, ni requête ne contiennent la sélection (le collage,
/// lui, la contient forcément : c'est son travail).
#[test]
fn commands_209_no_trace_of_the_selection_outside_the_paste() {
    use scriibe_core::settings::DictationLanguage as Lang;
    let (pasted, r) = surrounded("Entre guillemets", SECRET, Lang::FR);
    assert_eq!(pasted, vec![format!("«\u{a0}{SECRET}\u{a0}»")]);
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: entourer.guillemets (sélection : 14 signes)"), "{log}");
    let everything = format!(
        "{log}|{:?}|{:?}|{:?}",
        r.history.items(),
        r.indicator.states(),
        r.world.requests().iter().map(|q| String::from_utf8_lossy(&q.body).to_string() + &q.url).collect::<Vec<_>>()
    );
    assert!(!everything.contains("SECRET"), "la sélection a laissé une trace : {everything}");
}

#[test]
fn commands_210_custom_phrase_replaces_the_default_for_a_wrapping_command() {
    let mut settings = local_settings();
    settings
        .voice_commands
        .for_language_mut(scriibe_core::commands::Lang::FR)
        .insert("entourer.parentheses".into(), vec!["parenthèse autour".into()]);
    let r = rig_with(settings.clone(), "Parenthèse autour.", "x", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "(cri be)");
    let r = rig_with(settings, "Entre parenthèses", "Entre parenthèses.", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Entre parenthèses ", "l'ancienne phrase ne marche plus");
}

// ---- Gras, italique, souligné (tâche 8) ----

/// Ce que la commande fait : aucun collage, un raccourci appuyé (sous sa forme lue, « Ctrl+B » ici : ces tests ne tournent pas sur Mac seulement).
fn formatted(raw: &'static str, language: scriibe_core::settings::DictationLanguage, settings: AppSettings) -> Rig {
    let r = rig_with(AppSettings { language, ..settings }, raw, "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    r
}

fn mod_key(letter: char) -> String {
    scriibe_core::shortcut::Shortcut::parse(&format!("Mod+{letter}")).unwrap().to_string()
}

#[test]
fn commands_301_bold_italic_underline_press_the_app_shortcut_and_paste_nothing() {
    use scriibe_core::settings::DictationLanguage as Lang;
    for (raw, language, letter) in [
        ("Mets en gras.", Lang::FR, 'B'),
        ("Mets en italique", Lang::FR, 'I'),
        ("Mets en souligné !", Lang::FR, 'U'),
        ("Make it bold.", Lang::EN, 'B'),
        ("Make it italic", Lang::EN, 'I'),
        ("Underline it", Lang::EN, 'U'),
    ] {
        let r = formatted(raw, language, local_settings());
        assert_eq!(r.paster.shortcuts(), vec![mod_key(letter)], "{raw}");
        assert!(r.paster.pasted().is_empty(), "rien n'est collé : le raccourci agit sur la sélection restée active ({raw})");
        assert!(r.dictations().is_empty(), "une commande n'entre pas dans l'historique");
        assert!(r.cleanup_requests().is_empty());
        assert!(r.indicator.states().contains(&IndicatorState::Done), "{:?}", r.indicator.states());
    }
}

#[test]
fn commands_302_the_shortcut_is_the_one_in_the_settings() {
    let mut settings = local_settings();
    settings.format_shortcuts.bold = "Ctrl+Alt+G".into();
    let r = formatted("Mets en gras", scriibe_core::settings::DictationLanguage::FR, settings);
    let expected = scriibe_core::shortcut::Shortcut::parse("Ctrl+Alt+G").unwrap().to_string();
    assert_eq!(r.paster.shortcuts(), vec![expected]);
}

#[test]
fn commands_303_an_unreadable_shortcut_in_the_settings_is_said_and_nothing_is_sent() {
    let mut settings = local_settings();
    settings.format_shortcuts.bold = "G".into(); // construit à la main : le fichier de réglages le corrigerait à la lecture
    let r = formatted("Mets en gras", scriibe_core::settings::DictationLanguage::FR, settings);
    assert!(r.paster.shortcuts().is_empty() && r.paster.pasted().is_empty());
    assert!(
        r.indicator.states().contains(&message("Raccourci invalide dans les réglages (exemple : Mod+B)")),
        "{:?}",
        r.indicator.states()
    );
}

#[test]
fn commands_304_a_shortcut_that_cannot_be_sent_says_why_with_a_fixed_text() {
    let r = rig_with(local_settings(), "Mets en gras", "x", true);
    r.paster.set_selected(FakeSelected::Text(SECRET.into()));
    r.paster.set_shortcut_error(Some("autorisation Accessibilité manquante"));
    r.dictate();
    assert!(r.paster.pasted().is_empty());
    let states = r.indicator.states();
    assert!(states.contains(&message("Raccourci non envoyé — autorisation Accessibilité manquante")), "{states:?}");
    assert!(!format!("{states:?}{:?}", r.world.log.lines()).contains("SECRET"));
}

#[test]
fn commands_305_without_a_selection_or_with_a_longer_sentence_the_phrase_is_dictated() {
    let r = rig("Mets en gras", "Mets en gras.");
    r.dictate();
    assert!(r.paster.shortcuts().is_empty());
    assert_eq!(r.paster.pasted().len(), 1);
    let r = rig("Mets en gras le titre", "Mets en gras le titre.");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert!(r.paster.shortcuts().is_empty());
    assert_eq!(r.paster.selected_reads(), 0, "pas de ⌘C pour une dictée qui n'est pas une commande");
}

#[test]
fn commands_306_no_trace_of_the_selection_for_a_format_command() {
    let r = rig("Mets en italique", "x");
    r.paster.set_selected(FakeSelected::Text(SECRET.into()));
    r.dictate();
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: format.italique (sélection : 14 signes)"), "{log}");
    let everything = format!("{log}|{:?}|{:?}|{:?}|{:?}", r.history.items(), r.indicator.states(), r.paster.pasted(), r.paster.shortcuts());
    assert!(!everything.contains("SECRET"), "{everything}");
}

#[test]
fn commands_307_the_general_switch_turns_the_format_commands_off() {
    let off = AppSettings { voice_commands_enabled: false, ..local_settings() };
    let r = rig_with(off, "Mets en gras", "Mets en gras.", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!((r.paster.selected_reads(), r.paster.shortcuts().len(), r.paster.pasted().len()), (0, 0, 1));
}

fn custom(id: &str, phrase: &str, shortcut: &str, needs_selection: bool) -> scriibe_core::commands::CustomCommand {
    scriibe_core::commands::CustomCommand {
        id: id.into(),
        name: "Mon raccourci".into(),
        phrases: vec![phrase.into()],
        shortcut: shortcut.into(),
        needs_selection,
    }
}

#[test]
fn commands_309_a_custom_command_presses_its_own_shortcut_on_a_selection() {
    let settings = AppSettings { custom_commands: vec![custom("perso.1", "appliquer le titre", "Mod+Alt+1", true)], ..local_settings() };
    let r = formatted("Appliquer le titre.", scriibe_core::settings::DictationLanguage::FR, settings);
    let expected = scriibe_core::shortcut::Shortcut::parse("Mod+Alt+1").unwrap().to_string();
    assert_eq!(r.paster.shortcuts(), vec![expected]);
    assert!(r.paster.pasted().is_empty());
    assert!(r.dictations().is_empty());
}

#[test]
fn commands_310_a_custom_command_without_selection_requirement_acts_with_nothing_selected() {
    let settings = AppSettings { custom_commands: vec![custom("perso.2", "enregistrer le fichier", "Mod+S", false)], ..local_settings() };
    let r = rig_with(settings, "Enregistrer le fichier", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::NoSelection);
    r.dictate();
    let expected = scriibe_core::shortcut::Shortcut::parse("Mod+S").unwrap().to_string();
    assert_eq!((r.paster.shortcuts(), r.paster.selected_reads(), r.paster.pasted().len()), (vec![expected], 0, 0));
}

#[test]
fn commands_311_a_custom_command_that_needs_a_selection_stays_text_without_one() {
    let settings = AppSettings { custom_commands: vec![custom("perso.1", "appliquer le titre", "Mod+Alt+1", true)], ..local_settings() };
    let r = rig_with(settings, "Appliquer le titre", "Appliquer le titre.", true);
    r.paster.set_selected(FakeSelected::NoSelection);
    r.dictate();
    assert!(r.paster.shortcuts().is_empty());
    assert_eq!(r.paster.pasted().len(), 1);
}

#[test]
fn libreoffice_mac_trailing_new_line_is_a_real_return_key() {
    let r = rig("bonjour retour à la ligne", "Bonjour, retour à la ligne.");
    r.apps.set(AppInfo { name: "LibreOffice".into(), id: Some("org.libreoffice.script".into()) });
    r.dictate();
    assert!(
        r.history.items()[0].final_text.ends_with('\n'),
        "le signe est bien rendu en saut de ligne : {:?}",
        r.history.items()[0].final_text
    );
    let pasted = r.paster.pasted();
    assert!(!pasted[0].0.ends_with('\n'), "Writer ignorerait ce saut de ligne final : {:?}", pasted[0].0);
    assert_eq!(r.paster.shortcuts(), vec!["Entrée".to_string()]);
}

#[test]
fn other_apps_keep_the_trailing_new_line_in_the_pasted_text() {
    let r = rig("bonjour retour à la ligne", "Bonjour, retour à la ligne.");
    r.dictate();
    assert!(r.paster.pasted()[0].0.ends_with('\n'));
    assert!(r.paster.shortcuts().is_empty(), "Entrée enverrait le message dans une messagerie");
}

#[test]
fn a_mode_changed_while_listening_applies_to_that_dictation_and_one_changed_while_it_is_processed_waits_for_the_next() {
    // Une dictée prend une photo des réglages au relâchement de la touche (mode du prompt et mode gardé dans l'historique vont ensemble).
    let r = rig_with(local_settings(), "euh bonjour tout le monde on se voit demain", "Bonjour tout le monde, on se voit demain.", false);
    r.key_down();
    r.config.change(|s| s.rewrite_mode = scriibe_core::modes::RewriteMode::Formal);
    r.key_up();
    r.config.change(|s| s.rewrite_mode = scriibe_core::modes::RewriteMode::Tech);
    r.executor.run_all("");
    assert_eq!(r.history.items()[0].mode.as_deref(), Some("Soutenu"), "le mode du relâchement, pas celui d'après");
    r.dictate();
    r.executor.run_all("");
    assert_eq!(r.history.items()[1].mode.as_deref(), Some("Pro · Informatique et IA"), "la dictée suivante prend le nouveau mode");
}

// ---- Touche de commande (chantier 6, étape 1a) : sous la touche, rien n'est jamais collé ----

/// Option droite dicte sur tous les systèmes (`from_hotkey`) ; la touche de commande et celle de traduction sont celles du système.
fn command_settings() -> AppSettings {
    AppSettings { hotkey: Hotkey::RightOption, cleanup_engine: CleanupEngine::LmStudio, ..AppSettings::default() }
}

fn command_rig(heard: &'static str) -> Rig {
    rig_with(command_settings(), heard, "ne doit pas servir", true)
}

impl Rig {
    fn binding(&self) -> scriibe_core::hotkey::Binding {
        scriibe_platform::keys::binding(&scriibe_platform::storage::ConfigSource::settings(self.config.as_ref()))
    }

    fn option_down(&self) {
        self.controller.handle_key(KeyEvent::Changed { changed: Key::RightOption, down: true, held: vec![Key::RightOption] });
    }

    fn option_up(&self, still_held: Vec<Key>) {
        self.controller.handle_key(KeyEvent::Changed { changed: Key::RightOption, down: false, held: still_held });
    }

    /// La touche de commande tenue pendant la dictée.
    fn command_down(&self) {
        let command = self.binding().command[0];
        self.controller.handle_key(KeyEvent::Changed { changed: command, down: true, held: vec![Key::RightOption, command] });
    }

    /// Dicte sous la touche de commande : Option droite, puis la touche de commande, puis le relâchement.
    fn dictate_under_key(&self) {
        let command = self.binding().command[0];
        self.option_down();
        self.command_down();
        self.option_up(vec![command]);
    }
}

#[test]
fn the_default_command_key_is_never_the_dictation_or_translation_key_and_dictation_is_unchanged_without_it() {
    let r = command_rig("bonjour tout le monde");
    let binding = r.binding();
    assert!(!binding.command.is_empty(), "une touche de commande existe par défaut");
    assert!(binding.command.iter().all(|k| !binding.dictation.contains(k) && !binding.translate.contains(k)));
    // Sans la touche de commande, une dictée est une dictée : collée, dans l'historique.
    r.dictate_without_command();
    assert_eq!(r.paster.pasted().len(), 1);
    assert_eq!(r.history.items().len(), 1);
}

impl Rig {
    fn dictate_without_command(&self) {
        self.option_down();
        self.option_up(vec![]);
    }
}

#[test]
fn under_the_command_key_a_known_command_runs_and_nothing_is_pasted_or_recorded() {
    let r = command_rig("Ajoute au Dictionnaire !");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);
    assert!(r.paster.pasted().is_empty());
    assert!(r.dictations().is_empty(), "une commande n'entre pas dans l'historique");
    assert!(r.cleanup_requests().is_empty(), "le modèle de mise au propre n'est pas appelé");
    assert!(!r.controller.is_busy());
}

#[test]
fn under_the_command_key_the_switch_of_voice_commands_does_not_apply() {
    let settings = AppSettings { voice_commands_enabled: false, ..command_settings() };
    // Sans la touche, l'interrupteur coupé laisse la phrase en texte à coller (comme avant).
    let r = rig_with(settings.clone(), "Ajoute au dictionnaire", "Ajoute au dictionnaire.", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_without_command();
    assert_eq!(r.paster.pasted().len(), 1);
    assert!(r.commands.heard.lock().unwrap().is_empty());
    // Sous la touche, la personne demande une commande : elle se fait.
    let r = rig_with(settings, "Ajoute au dictionnaire", "x", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);
    assert!(r.paster.pasted().is_empty());
}

/// Les phrases qui ne sont pas des commandes, sous la touche : un message fixe, ni collage, ni lecture de la sélection, ni historique, ni
/// modèle. (Une consigne possible, avec une sélection, est une reformulation depuis l'étape 4 : tests « rewrite » plus bas.)
#[test]
fn under_the_command_key_a_phrase_that_is_no_command_gives_a_fixed_message_and_pastes_nothing() {
    let long = "un deux trois quatre cinq six sept huit neuf dix onze douze treize quatorze quinze seize dix-sept dix-huit dix-neuf vingt \
                vingt-et-un vingt-deux vingt-trois vingt-quatre vingt-cinq vingt-six";
    let cases: [(&'static str, &str); 3] = [
        ("mets ça en rouge et en gras", "Commande non reconnue"),
        ("ajouter au dictionnaire ici", "Commande non reconnue"),
        (long, "Commande trop longue"),
    ];
    for (heard, expected) in cases {
        let r = command_rig(heard);
        r.paster.set_selected(FakeSelected::Text("cri be".into()));
        r.dictate_under_key();
        assert!(r.paster.pasted().is_empty(), "{expected} : rien n'est collé");
        assert!(r.paster.shortcuts().is_empty());
        assert!(r.dictations().is_empty());
        assert!(r.cleanup_requests().is_empty());
        assert_eq!(r.paster.selected_reads(), 0, "{expected} : la sélection n'est pas lue");
        assert!(r.indicator.states().contains(&message(expected)), "{expected} : {:?}", r.indicator.states());
        assert!(!r.controller.is_busy());
    }
}

/// Sans sélection ou avec une sélection illisible, une commande sur sélection donne un message fixe sous la touche (sans la touche, la
/// phrase est collée comme du texte : cas `commands_104`).
#[test]
fn under_the_command_key_no_selection_or_an_unreadable_one_never_pastes_the_phrase() {
    let r = command_rig("Mets en gras");
    r.dictate_under_key();
    assert!(r.paster.pasted().is_empty() && r.paster.shortcuts().is_empty() && r.dictations().is_empty());
    assert!(r.indicator.states().contains(&message("Aucune sélection")), "{:?}", r.indicator.states());
    for why in [Unreadable::NotTrusted, Unreadable::ClipboardNotText, Unreadable::Failed] {
        let r = command_rig("Mets en gras");
        r.paster.set_selected(FakeSelected::Unreadable(why));
        r.dictate_under_key();
        assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
        assert!(r.indicator.states().contains(&message("Sélection illisible")), "{:?}", r.indicator.states());
    }
    // Une commande sur sélection qui a sa sélection appuie son raccourci, sans rien coller.
    let r = command_rig("Mets en gras");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert_eq!(r.paster.shortcuts().len(), 1);
    assert!(r.paster.pasted().is_empty());
}

/// Ni le journal, ni la pastille, ni l'historique, ni ce qui est collé, ni les requêtes ne contiennent les mots dits sous la touche.
#[test]
fn under_the_command_key_the_words_said_leave_no_trace() {
    for heard in [
        "SECRET-123 mot de passe",
        "SECRET-123 mets en gras",
        "SECRET-123 ajouter au dictionnaire ici",
        "Mets en gras",
        "SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 \
         SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 SECRET-123 \
         SECRET-123 SECRET-123",
    ] {
        for selection in [FakeSelected::NoSelection, FakeSelected::Text("SECRET-456".into())] {
            let r = command_rig(heard);
            r.paster.set_selected(selection);
            r.dictate_under_key();
            let everything = format!(
                "{}|{:?}|{:?}|{:?}|{:?}|{:?}",
                r.world.log.lines().join("\n"),
                r.history.items(),
                r.indicator.states(),
                r.paster.pasted(),
                r.paster.shortcuts(),
                r.world
                    .requests()
                    .iter()
                    .filter(|q| !q.url.contains("deepgram") && !q.url.contains("/v1/chat/completions"))
                    .map(|q| String::from_utf8_lossy(&q.body).to_string() + &q.url)
                    .collect::<Vec<_>>()
            );
            assert!(!everything.contains("SECRET"), "{heard} : les mots dits ont laissé une trace : {everything}");
            // Une consigne avec une sélection est une reformulation (étape 4) : la sélection et la consigne ne partent qu'au moteur de cet
            // ordinateur (ici LM Studio en 127.0.0.1), dans le corps de la requête, et nulle part ailleurs.
            for request in r.world.requests().iter().filter(|q| q.url.contains("/v1/chat/completions")) {
                assert!(request.url.starts_with("http://127.0.0.1:"), "{}", request.url);
            }
        }
    }
}

/// Variante de la précédente avec « Garder le texte des commandes vocales » coché : la phrase entendue n'est alors que dans l'historique ;
/// ni le journal, ni la pastille, ni ce qui est collé, ni les requêtes ne la contiennent (tâche 4 du chantier C1).
#[test]
fn under_the_command_key_ticked_the_words_said_are_only_in_the_history() {
    for heard in ["SECRET-123 mot de passe", "SECRET-123 mets en gras", "Mets en gras SECRET-123"] {
        let r = rig_with(keep_commands(), heard, "ne doit pas servir", true);
        r.paster.set_selected(FakeSelected::NoSelection);
        r.dictate_under_key();
        let stored = r.history.items();
        assert!(stored.iter().any(|d| d.raw_text.contains("SECRET-123")), "{heard} : la phrase devrait être gardée : {stored:?}");
        let elsewhere = format!(
            "{}|{:?}|{:?}|{:?}|{:?}",
            r.world.log.lines().join("\n"),
            r.indicator.states(),
            r.paster.pasted(),
            r.paster.shortcuts(),
            r.world.requests().iter().map(|q| String::from_utf8_lossy(&q.body).to_string() + &q.url).collect::<Vec<_>>()
        );
        assert!(!elsewhere.contains("SECRET"), "{heard} : trace hors de l'historique : {elsewhere}");
    }
}

/// La commande décide de ce qui se passe : tenue avec la touche de traduction (dans un sens ou dans l'autre), une commande qui n'est pas
/// une recherche s'exécute comme sans traduction (le modèle n'est jamais appelé, rien n'est collé ni gardé). Depuis C11 (tâche 1) la
/// traduction demandée est retenue et montrée avec la commande (indicateur de traduction gardé, plus effacé).
#[test]
fn the_command_key_wins_over_the_translation_key() {
    let r = command_rig("Ajoute au dictionnaire");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    let binding = r.binding();
    let (translate, command) = (binding.translate[0], binding.command[0]);
    r.option_down();
    r.controller.handle_key(KeyEvent::Changed { changed: translate, down: true, held: vec![Key::RightOption, translate] });
    assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())]);
    r.controller.handle_key(KeyEvent::Changed { changed: command, down: true, held: vec![Key::RightOption, translate, command] });
    assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())], "la traduction reste demandée avec la commande");
    assert_eq!(r.indicator.commands(), vec![true], "la pastille montre la commande en même temps");
    r.option_up(vec![translate, command]);
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()], "la commande s'exécute comme sans traduction");
    assert!(r.cleanup_requests().is_empty() && r.paster.pasted().is_empty() && r.dictations().is_empty());
    // La traduction demandée après la commande est retenue de la même façon.
    let r = command_rig("Ajoute au dictionnaire");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.option_down();
    r.command_down();
    r.controller.handle_key(KeyEvent::Changed { changed: translate, down: true, held: vec![Key::RightOption, command, translate] });
    assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())], "traduction retenue sous la touche de commande");
    assert_eq!(r.indicator.commands(), vec![true]);
    r.option_up(vec![command, translate]);
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);
    assert!(r.cleanup_requests().is_empty() && r.paster.pasted().is_empty() && r.dictations().is_empty());
    // Une autre commande (ici « mets en gras ») garde son comportement : son raccourci part, sans traduction.
    let r = command_rig("Mets en gras");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.option_down();
    r.controller.handle_key(KeyEvent::Changed { changed: translate, down: true, held: vec![Key::RightOption, translate] });
    r.controller.handle_key(KeyEvent::Changed { changed: command, down: true, held: vec![Key::RightOption, translate, command] });
    r.option_up(vec![translate, command]);
    assert_eq!(r.paster.shortcuts().len(), 1);
    assert!(r.cleanup_requests().is_empty() && r.paster.pasted().is_empty() && r.paster.opened().is_empty());
}

// ---- C11, tâche 1 : recherche traduite (touches de dictée, de traduction et de commande tenues ensemble) ----

/// Appuie les touches de dictée, de traduction et de commande dans l'ordre `order` (« d », « t », « c »), une touche à la fois ; rend les
/// touches tenues. Les touches sont celles du système en cours (`binding`).
fn press_in_order(r: &Rig, order: [char; 3]) -> Vec<Key> {
    let b = r.binding();
    let mut held: Vec<Key> = Vec::new();
    for group in order {
        let keys = match group {
            'd' => b.dictation.clone(),
            't' => vec![b.translate[0]],
            _ => vec![b.command[0]],
        };
        for key in keys {
            held.push(key);
            r.controller.handle_key(KeyEvent::Changed { changed: key, down: true, held: held.clone() });
        }
    }
    held
}

/// Relâche la touche de dictée (les autres restent tenues) : la prise est traitée.
fn release_dictation(r: &Rig, mut held: Vec<Key>) {
    let first = r.binding().dictation[0];
    held.retain(|k| *k != first);
    r.controller.handle_key(KeyEvent::Changed { changed: first, down: false, held });
}

/// Deepgram entend `heard` ; le moteur de mise au propre et de traduction (LM Studio) répond `translated`.
fn translating_search_rig(heard: &'static str, translated: &'static str, settings: AppSettings) -> Rig {
    rig_with(settings, heard, translated, true)
}

const ALL_ORDERS: [[char; 3]; 6] = [['d', 't', 'c'], ['d', 'c', 't'], ['t', 'd', 'c'], ['c', 'd', 't'], ['t', 'c', 'd'], ['c', 't', 'd']];

/// Les trois touches tenues dans n'importe quel ordre : « nouvelle recherche Google recette de pain » ouvre Google avec les seuls mots
/// cherchés traduits (anglais par défaut). Le modèle ne reçoit que ces mots, jamais le nom du site ni la phrase de commande ; ni le
/// journal ni la pastille ne contiennent les mots cherchés ni leur traduction ; la pastille montre commande et traduction ensemble.
#[test]
fn a_translated_search_opens_the_site_with_the_translated_words_in_any_key_order() {
    for order in ALL_ORDERS {
        let r = translating_search_rig("Nouvelle recherche Google recette de pain", "bread recipe", command_settings());
        let held = press_in_order(&r, order);
        release_dictation(&r, held);
        assert_eq!(r.paster.opened(), vec!["https://www.google.com/search?q=bread%20recipe".to_string()], "{order:?}");
        let sent = r.cleanup_requests();
        assert_eq!(sent.len(), 1, "{order:?} : un seul appel au moteur de traduction");
        let messages = sent[0]["messages"].as_array().unwrap();
        assert!(
            messages.last().unwrap()["content"].as_str().unwrap().starts_with("<dictée>\nrecette de pain\n</dictée>\n"),
            "{order:?} : seuls les mots cherchés sont traduits : {messages:?}"
        );
        let prompt = sent[0]["messages"].to_string().to_lowercase();
        assert!(!prompt.contains("google") && !prompt.contains("nouvelle recherche"), "{order:?} : ni le site ni la phrase de commande");
        assert!(sent[0]["messages"].to_string().contains("anglais"), "{order:?} : consigne de traduction vers l'anglais");
        assert!(r.paster.pasted().is_empty() && r.dictations().is_empty() && !r.controller.is_busy(), "{order:?}");
        assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())], "{order:?} : traduction annoncée, jamais effacée");
        assert_eq!(r.indicator.commands(), vec![true], "{order:?} : commande annoncée en même temps");
        assert!(r.indicator.states().contains(&IndicatorState::Done), "{order:?}");
        let entries = r.command_entries();
        assert_eq!(entries.len(), 1, "{order:?}");
        assert_eq!(entries[0].command.as_ref().map(|c| (c.id.as_str(), c.ok)), Some(("recherche.1", true)));
        let log = r.world.log.lines().join("\n");
        assert!(log.contains("commande: recherche.1 — traduction des mots cherchés en anglais (15 signes)"), "{log}");
        assert!(
            !log.contains("recette") && !log.contains("bread") && !log.contains("pain"),
            "{order:?} : les mots cherchés sont dans le journal : {log}"
        );
        let shown = format!("{:?}|{:?}", r.indicator.states(), r.history.items());
        assert!(!shown.contains("recette") && !shown.contains("bread"), "{order:?} : {shown}");
    }
}

/// La langue de traduction réglée vaut (espagnol) et Wikipédia s'ouvre dans la langue de la traduction ; tout site de recherche est traduit,
/// y compris ceux de la personne.
#[test]
fn a_translated_search_follows_the_translation_language_and_works_for_every_site() {
    let settings = AppSettings {
        translation_language: scriibe_core::translation::TranslationLanguage::Es,
        web_searches: vec![amazon()],
        ..command_settings()
    };
    let r = translating_search_rig("Nouvelle recherche Wikipédia recette de pain", "receta de pan", settings.clone());
    let held = press_in_order(&r, ['d', 't', 'c']);
    release_dictation(&r, held);
    assert_eq!(r.paster.opened(), vec!["https://es.wikipedia.org/w/index.php?search=receta%20de%20pan".to_string()]);
    assert_eq!(r.indicator.translations(), vec![Some("espagnol".to_string())]);
    let r = translating_search_rig("Nouvelle recherche Amazon stylo bleu", "bolígrafo azul", settings);
    let held = press_in_order(&r, ['d', 'c', 't']);
    release_dictation(&r, held);
    assert_eq!(r.paster.opened(), vec!["https://www.amazon.fr/s?k=bol%C3%ADgrafo%20azul".to_string()]);
    let sent = r.cleanup_requests();
    assert!(sent[0]["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_str()
        .unwrap()
        .starts_with("<dictée>\nstylo bleu\n</dictée>"));
    assert!(!sent[0]["messages"].to_string().to_lowercase().contains("amazon"), "le nom du site n'est pas traduit");
}

/// Sans la touche de traduction, la recherche reste telle quelle (mots dits, aucun appel au modèle).
#[test]
fn a_search_without_the_translation_key_is_not_translated() {
    let r = translating_search_rig("Nouvelle recherche Google recette de pain", "bread recipe", command_settings());
    r.dictate_under_key();
    assert_eq!(r.paster.opened(), vec!["https://www.google.com/search?q=recette%20de%20pain".to_string()]);
    assert!(r.cleanup_requests().is_empty());
    assert!(r.indicator.translations().is_empty());
}

/// Traduction ratée (moteur en erreur) ou écartée par le garde-fou : rien ne s'ouvre, un message clair le dit, l'historique note un échec.
#[test]
fn a_failed_or_rejected_translation_opens_nothing_and_says_so() {
    let r = translating_search_rig("Nouvelle recherche Google recette de pain", "bread recipe", command_settings());
    r.cleanup_fails.store(true, Ordering::SeqCst);
    let held = press_in_order(&r, ['d', 't', 'c']);
    release_dictation(&r, held);
    assert!(r.paster.opened().is_empty() && r.paster.pasted().is_empty());
    let states = r.indicator.states();
    assert!(
        states.iter().any(|s| matches!(s, IndicatorState::Message(m) if m.starts_with("Recherche non ouverte : traduction impossible — "))),
        "{states:?}"
    );
    assert_eq!(r.command_entries()[0].command.as_ref().map(|c| (c.id.as_str(), c.ok)), Some(("recherche.1", false)));
    assert!(!r.world.log.lines().join("\n").contains("recette"));
    assert!(!r.controller.is_busy());
    // Réponse écartée par le garde-fou (bien trop longue pour trois mots) : même résultat, message propre.
    let long = "Here is a very long answer that is certainly not the translation of three small words, so it is rejected.";
    let r = translating_search_rig("Nouvelle recherche Google recette de pain", long, command_settings());
    let held = press_in_order(&r, ['d', 'c', 't']);
    release_dictation(&r, held);
    assert!(r.paster.opened().is_empty() && r.paster.pasted().is_empty());
    assert!(r.indicator.states().contains(&message("Recherche non ouverte : traduction écartée")), "{:?}", r.indicator.states());
    assert_eq!(r.command_entries()[0].command.as_ref().map(|c| c.ok), Some(false));
}

/// Aucun moteur de mise au propre (décision du 22/12) : la recherche dite avec la touche de traduction ne s'ouvre pas non traduite ;
/// un message dit qu'il faut un moteur, avec le jeton du menu ; rien n'est envoyé ; l'historique note un échec ; le journal n'a pas les
/// mots. Quel que soit l'ordre des touches.
#[test]
fn a_translated_search_without_a_cleanup_engine_opens_nothing_and_says_where_to_choose_one() {
    for order in ALL_ORDERS {
        let settings = AppSettings { cleanup_engine: CleanupEngine::None, ..command_settings() };
        let r = translating_search_rig("Nouvelle recherche Google recette de pain", "ne doit pas servir", settings);
        let held = press_in_order(&r, order);
        release_dictation(&r, held);
        assert!(r.paster.opened().is_empty() && r.paster.pasted().is_empty(), "{order:?}");
        let wanted = message("Recherche non ouverte : traduire demande un moteur de mise au propre, à choisir dans {page:engines}");
        assert!(r.indicator.states().contains(&wanted), "{order:?} {:?}", r.indicator.states());
        assert!(r.cleanup_requests().is_empty(), "aucun moteur n'est appelé");
        assert_eq!(r.command_entries()[0].command.as_ref().map(|c| (c.id.as_str(), c.ok)), Some(("recherche.1", false)));
        let log = r.world.log.lines().join("\n");
        assert!(!log.contains("recette") && !log.contains("pain") && log.contains("aucun moteur de mise au propre"), "{log}");
        assert!(!r.controller.is_busy());
    }
}

/// Sans moteur, une recherche sans la touche de traduction et les autres commandes (sous les trois touches) ne changent pas.
#[test]
fn without_a_cleanup_engine_a_plain_search_and_other_commands_are_unchanged() {
    let none = AppSettings { cleanup_engine: CleanupEngine::None, ..command_settings() };
    let r = translating_search_rig("Nouvelle recherche Google recette de pain", "x", none.clone());
    r.dictate_under_key();
    assert_eq!(r.paster.opened(), vec!["https://www.google.com/search?q=recette%20de%20pain".to_string()]);
    let r = rig_with(none, "Mets en gras", "x", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    let held = press_in_order(&r, ['d', 't', 'c']);
    release_dictation(&r, held);
    assert_eq!(r.paster.shortcuts().len(), 1);
}

/// Hors ligne strict : un moteur de mise au propre en ligne refuse la traduction des mots cherchés comme celle d'une dictée (rien ne part,
/// rien ne s'ouvre, le message dit pourquoi), mais une autre commande reste possible.
#[test]
fn strict_offline_refuses_the_translation_of_a_search_but_not_another_command() {
    // Littéral : l'appui n'appelle aucun moteur (il est permis) ; seule la traduction appellerait OpenRouter.
    let strict =
        AppSettings { hotkey: Hotkey::RightOption, rewrite_mode: scriibe_core::modes::RewriteMode::Literal, ..strict_whisper_openrouter() };
    let r = rig_with(strict.clone(), "x", "bread recipe", true);
    r.world.route_fixed("/inference", 200, r#"{"text": " Nouvelle recherche Google recette de pain"}"#);
    let held = press_in_order(&r, ['d', 't', 'c']);
    assert!(r.controller.is_recording(), "l'appui est permis : la traduction n'est refusée qu'au moment de la recherche");
    release_dictation(&r, held);
    assert!(r.paster.opened().is_empty() && r.paster.pasted().is_empty());
    assert!(
        r.indicator.states().iter().any(|s| matches!(s, IndicatorState::Message(m) if m.contains(scriibe_core::offline::OPENROUTER))),
        "{:?}",
        r.indicator.states()
    );
    assert!(went_online(&r).is_empty(), "rien ne sort de l'ordinateur : {:?}", went_online(&r));
    // Une autre commande n'est pas concernée par la traduction : elle s'exécute.
    let r = rig_with(strict, "x", "x", true);
    r.world.route_fixed("/inference", 200, r#"{"text": " Mets en gras"}"#);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    let held = press_in_order(&r, ['d', 't', 'c']);
    release_dictation(&r, held);
    assert_eq!(r.paster.shortcuts().len(), 1);
    assert!(went_online(&r).is_empty());
}

/// Avec l'appui long (combinaison de touches de modification seules, Mac), les trois touches tenues dans n'importe quel ordre donnent la
/// même recherche traduite : les demandes faites pendant l'attente sont toutes retenues.
#[cfg(target_os = "macos")]
#[test]
fn a_translated_search_works_with_the_long_press_in_any_key_order() {
    let settings = AppSettings {
        dictation_keys: vec!["right_option".into(), "left_control".into()],
        translate_keys: vec!["left_shift".into()],
        command_keys: vec!["right_command".into()],
        ..command_settings()
    };
    for order in ALL_ORDERS {
        let r = translating_search_rig("Nouvelle recherche Google recette de pain", "bread recipe", settings.clone());
        assert_eq!(r.binding().hold_ms, scriibe_platform::keys::HOLD_MS, "l'essai suppose l'appui long");
        let held = press_in_order(&r, order);
        assert!(!r.controller.is_recording(), "{order:?} : pas avant la fin de l'attente");
        std::thread::sleep(Duration::from_millis(u64::from(scriibe_platform::keys::HOLD_MS) + 400));
        assert!(r.controller.is_recording(), "{order:?} : l'écoute a commencé");
        release_dictation(&r, held);
        assert_eq!(r.paster.opened(), vec!["https://www.google.com/search?q=bread%20recipe".to_string()], "{order:?}");
        assert_eq!(r.indicator.translations(), vec![Some("anglais".to_string())], "{order:?}");
        assert_eq!(r.indicator.commands(), vec![true], "{order:?}");
    }
}

/// Le préchauffage de la mise au propre, inutile sous la touche, n'est pas fait quand la touche de commande est déjà tenue à l'appui.
#[test]
fn a_command_key_held_before_the_dictation_key_skips_the_cleanup_warm_up() {
    let r = command_rig("Ajoute au dictionnaire");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    let command = r.binding().command[0];
    r.controller.handle_key(KeyEvent::Changed { changed: command, down: true, held: vec![command] });
    r.controller.handle_key(KeyEvent::Changed { changed: Key::RightOption, down: true, held: vec![command, Key::RightOption] });
    assert!(r.warm_up_requests().is_empty(), "pas de préchauffage de la mise au propre sous la touche de commande");
    r.option_up(vec![command]);
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);
    // Sans la touche de commande, le préchauffage a lieu comme avant.
    let r = command_rig("bonjour tout le monde");
    r.dictate_without_command();
    assert!(!r.warm_up_requests().is_empty(), "le préchauffage a lieu sans la touche de commande");
}

/// Un essai (banc, ligne de commande) peut aussi passer par l'intention « commande » : même aiguillage, même absence de collage.
#[test]
fn a_recording_processed_as_a_command_never_pastes() {
    let r = command_rig("Mets en gras");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    let recording = scriibe_platform::audio::read_wav(&scriibe_platform::audio::wav(&vec![1000i16; 32_000])).unwrap();
    r.controller.process_recording(recording, scriibe_pipeline::Intent::Command, "fichier");
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    assert_eq!(r.paster.shortcuts().len(), 1);
}

// ---- Recherches vocales (chantier 6, étape 1b) : sous la touche seulement, adresse contrôlée, rien dans l'historique ----

fn search_rig(heard: &'static str, settings: AppSettings) -> Rig {
    rig_with(settings, heard, "ne doit pas servir", true)
}

fn amazon() -> scriibe_core::web_search::WebSearch {
    scriibe_core::web_search::WebSearch {
        id: "recherche.10".into(),
        name: "Amazon".into(),
        url: "https://www.amazon.fr/s?k={q}".into(),
        phrases: vec!["nouvelle recherche amazon".into()],
    }
}

/// Une recherche dite sous la touche ouvre l'adresse du site avec la requête **encodée** ; rien n'est collé, rien n'entre dans l'historique,
/// le modèle n'est pas appelé, la sélection n'est pas lue, et ni le journal ni la pastille ne contiennent la requête ni le nom du site.
#[test]
fn under_the_command_key_a_search_opens_the_encoded_address_and_leaves_no_trace() {
    let r = search_rig(
        "Nouvelle recherche YouTube SECRET-123 chats & a/b ?",
        AppSettings { web_searches: vec![amazon()], ..command_settings() },
    );
    r.paster.set_selected(FakeSelected::Text("SECRET-456".into()));
    r.dictate_under_key();
    assert_eq!(r.paster.opened(), vec!["https://www.youtube.com/results?search_query=SECRET-123%20chats%20%26%20a%2Fb".to_string()]);
    assert!(r.paster.pasted().is_empty() && r.paster.shortcuts().is_empty());
    assert!(r.dictations().is_empty(), "une recherche n'est pas une dictée");
    assert!(r.cleanup_requests().is_empty(), "le modèle de mise au propre n'est pas appelé");
    assert_eq!(r.paster.selected_reads(), 0, "une recherche ne lit pas la sélection");
    assert!(r.indicator.states().contains(&IndicatorState::Done), "{:?}", r.indicator.states());
    assert!(!r.controller.is_busy());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: recherche.2 (requête : 22 signes)"), "{log}");
    // L'entrée de commande (identifiant seul) ne garde ni la requête ni la phrase entendue qui la contient.
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].command.as_ref().map(|c| c.id.as_str()), Some("recherche.2"));
    let everything = format!("{log}|{:?}|{:?}", r.indicator.states(), r.history.items());
    for forbidden in ["SECRET", "chats", "YouTube", "youtube"] {
        assert!(!everything.contains(forbidden), "{forbidden} : trace dans le journal ou la pastille : {everything}");
    }
}

/// Le site de la personne est lu dans les réglages ; le journal ne garde que son numéro. Wikipédia s'ouvre dans la langue de la phrase dite.
#[test]
fn a_search_on_a_site_of_the_person_and_wikipedia_in_the_language_said() {
    let r = search_rig("Nouvelle recherche Amazon stylo bleu", AppSettings { web_searches: vec![amazon()], ..command_settings() });
    r.dictate_under_key();
    assert_eq!(r.paster.opened(), vec!["https://www.amazon.fr/s?k=stylo%20bleu".to_string()]);
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: recherche.10 ") && !log.to_lowercase().contains("amazon") && !log.contains("stylo"), "{log}");
    for (heard, url) in [
        ("New search Wikipedia cats", "https://en.wikipedia.org/w/index.php?search=cats"),
        ("Nouvelle recherche Wikipédia chats", "https://fr.wikipedia.org/w/index.php?search=chats"),
    ] {
        let settings = AppSettings { language: scriibe_core::settings::DictationLanguage::MULTI, ..command_settings() };
        let r = search_rig(heard, settings);
        r.dictate_under_key();
        assert_eq!(r.paster.opened(), vec![url.to_string()], "{heard}");
    }
}

/// Site inconnu, rien à chercher, adresse refusée ou ouverture en échec : un message fixe, rien n'est ouvert de travers, rien n'est collé.
#[test]
fn a_search_that_cannot_be_done_gives_a_fixed_message_and_opens_nothing_wrong() {
    // (ce qui est dit, message, nombre d'ouvertures)
    let cases: [(&'static str, &str); 4] = [
        ("Nouvelle recherche Bing chats rigolos", "Site de recherche inconnu"),
        ("Nouvelle recherche Bing", "Site de recherche inconnu"),
        ("Nouvelle recherche YouTube", "Rien à chercher"),
        ("Nouvelle recherche", "Site de recherche inconnu"),
    ];
    for (heard, expected) in cases {
        let r = search_rig(heard, command_settings());
        r.paster.set_selected(FakeSelected::Text("SECRET-456".into()));
        r.dictate_under_key();
        assert!(r.paster.opened().is_empty() && r.paster.pasted().is_empty() && r.dictations().is_empty(), "{heard}");
        assert!(r.cleanup_requests().is_empty(), "{heard} : le modèle n'est pas appelé, ce n'est pas une consigne");
        assert_eq!(r.paster.selected_reads(), 0);
        assert!(r.indicator.states().contains(&message(expected)), "{heard} : {:?}", r.indicator.states());
    }
    // Ouverture en échec : message fixe, rien de collé.
    let r = search_rig("Nouvelle recherche Google chats", command_settings());
    r.paster.set_open_error(Some("ouverture impossible"));
    r.dictate_under_key();
    assert!(r.paster.pasted().is_empty() && r.paster.opened().is_empty());
    assert!(r.indicator.states().contains(&message("Recherche non ouverte")), "{:?}", r.indicator.states());
    // Un modèle refusé qui aurait échappé à la lecture des réglages (réglage construit sans passer par elle) n'ouvre rien non plus.
    for url in ["https://{q}", "http://example.com/?q={q}", "https://example.com{q}", "javascript:{q}", "https://user@example.com/{q}"] {
        let trap = scriibe_core::web_search::WebSearch { url: url.into(), ..amazon() };
        let r = search_rig("Nouvelle recherche Amazon evil.com", AppSettings { web_searches: vec![trap], ..command_settings() });
        r.dictate_under_key();
        assert!(r.paster.opened().is_empty() && r.paster.pasted().is_empty(), "{url}");
        assert!(r.indicator.states().contains(&message("Recherche impossible")), "{url} : {:?}", r.indicator.states());
    }
}

/// Sans la touche de commande, une phrase de recherche est du texte comme un autre : collée, dans l'historique, rien d'ouvert.
#[test]
fn without_the_command_key_a_search_phrase_is_pasted_as_text_and_opens_nothing() {
    let settings = AppSettings { web_searches: vec![amazon()], ..command_settings() };
    for heard in ["Nouvelle recherche YouTube chats rigolos", "Nouvelle recherche Amazon stylo bleu"] {
        let r = rig_with(settings.clone(), heard, heard, true);
        r.paster.set_selected(FakeSelected::Text("cri be".into()));
        r.dictate_without_command();
        assert!(r.paster.opened().is_empty(), "{heard}");
        assert_eq!(r.paster.pasted().len(), 1, "{heard} : collée comme du texte");
        assert_eq!(r.history.items().len(), 1);
        assert_eq!(r.paster.selected_reads(), 0);
    }
}

// ---- Extraits vocaux (chantier 6, étape 2) : collage direct, transitoire, sous la touche seulement ----

fn adresse() -> scriibe_core::snippet::Snippet {
    scriibe_core::snippet::Snippet {
        id: "extrait.1".into(),
        name: "Coordonnées SECRET-NOM".into(),
        phrases: vec!["insérer mon adresse SECRET-PHRASE".into()],
        text: "Jean Dupont\n12 rue  des Lilas ,  Paris\nFR76 SECRET-IBAN".into(),
    }
}

fn snippet_settings() -> AppSettings {
    AppSettings { snippets: vec![adresse()], ..command_settings() }
}

/// Un extrait dit sous la touche est collé **tel quel** par `paste_transient` : pas par le collage ordinaire, rien dans l'historique, ni
/// modèle, ni lecture de la sélection ; ni le journal ni la pastille ne contiennent son nom, ses phrases ni son texte.
#[test]
fn under_the_command_key_a_snippet_is_pasted_verbatim_and_leaves_no_trace() {
    let r = rig_with(snippet_settings(), "Insérer mon adresse SECRET-PHRASE.", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("SECRET-456".into()));
    r.dictate_under_key();
    assert_eq!(
        r.paster.pasted_transient(),
        vec![adresse().text],
        "collé tel quel : sauts de ligne, espaces doubles, espace avant la virgule"
    );
    assert!(r.paster.pasted().is_empty(), "jamais par le collage ordinaire (qui est celui d'une dictée)");
    assert!(r.dictations().is_empty(), "un extrait n'entre pas dans l'historique");
    assert!(r.cleanup_requests().is_empty(), "ni modèle ni mise au propre");
    assert_eq!(r.paster.selected_reads(), 0, "un extrait ne lit pas la sélection");
    assert!(r.paster.shortcuts().is_empty() && r.paster.opened().is_empty());
    assert!(r.indicator.states().contains(&IndicatorState::Done), "{:?}", r.indicator.states());
    assert!(!r.controller.is_busy());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: extrait.1 (extrait : 55 signes)"), "{log}");
    let everything = format!("{log}|{:?}|{:?}", r.indicator.states(), r.dictations());
    for forbidden in ["SECRET", "Dupont", "Lilas", "adresse", "Coordonn"] {
        assert!(!everything.contains(forbidden), "{forbidden} : trace dans le journal ou la pastille : {everything}");
    }
}

/// Non-régression : sans la touche de commande, la phrase d'un extrait est du texte comme un autre (collée, dans l'historique), rien de
/// transitoire n'est collé.
#[test]
fn without_the_command_key_a_snippet_phrase_is_pasted_as_text() {
    let heard = "Insérer mon adresse SECRET-PHRASE";
    let r = rig_with(snippet_settings(), heard, heard, true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_without_command();
    assert!(r.paster.pasted_transient().is_empty(), "l'extrait n'est pas collé sans la touche");
    assert_eq!(r.paster.pasted().len(), 1, "la phrase est collée comme du texte");
    assert_eq!(r.history.items().len(), 1);
    assert_eq!(r.paster.selected_reads(), 0);
}

/// Un extrait disparu ou vide (réglage qui aurait échappé à la lecture) : message fixe, rien n'est collé. Collage impossible : le texte
/// reste dans le presse-papiers et la pastille le dit sans le montrer.
#[test]
fn a_snippet_that_cannot_be_pasted_gives_a_fixed_message() {
    let empty = scriibe_core::snippet::Snippet { text: "  \n ".into(), ..adresse() };
    let r = rig_with(AppSettings { snippets: vec![empty], ..command_settings() }, "Insérer mon adresse SECRET-PHRASE", "x", true);
    r.dictate_under_key();
    assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty() && r.dictations().is_empty());
    assert!(r.indicator.states().contains(&message("Extrait impossible")), "{:?}", r.indicator.states());

    let r = rig_with(snippet_settings(), "Insérer mon adresse SECRET-PHRASE", "x", true);
    r.paster.set_outcome(PasteOutcome::CopiedOnly("autorisation manquante".into()));
    r.dictate_under_key();
    assert_eq!(r.paster.pasted_transient().len(), 1);
    assert!(r.dictations().is_empty() && r.paster.pasted().is_empty());
    let states = format!("{:?}", r.indicator.states());
    assert!(states.contains("Extrait copié, à coller avec") && states.contains("autorisation manquante"), "{states}");
    assert!(!states.contains("Dupont") && !states.contains("SECRET"), "{states}");
}

// ---- Applications et nouveau mail (chantier 6, étape 3) : liste autorisée, objet encodé, rien dans l'historique ----

fn navigateur() -> scriibe_core::voice_app::VoiceApp {
    scriibe_core::voice_app::VoiceApp {
        id: "appli.1".into(),
        name: "Navigateur SECRET-NOM".into(),
        app_id: "com.SECRET-ID.App".into(),
        phrases: vec!["ouvre le navigateur SECRET-PHRASE".into()],
        names: Vec::new(),
    }
}

fn app_settings() -> AppSettings {
    AppSettings { voice_apps: vec![navigateur()], ..command_settings() }
}

/// « Nouveau mail » avec un objet dit sous la touche : l'adresse `mailto:?subject=` porte l'objet **encodé** (un `&to=` dit reste du texte,
/// le mot « objet » est ôté) ; rien n'est collé, rien n'entre dans l'historique, le modèle n'est pas appelé, la sélection n'est pas lue, et
/// ni le journal ni la pastille ne contiennent l'objet.
#[test]
fn under_the_command_key_new_mail_opens_the_encoded_subject_and_leaves_no_trace() {
    let r = rig_with(command_settings(), "Nouveau mail objet SECRET-OBJET & to=x.", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("SECRET-456".into()));
    r.dictate_under_key();
    assert_eq!(r.paster.opened(), vec!["mailto:?subject=SECRET-OBJET%20%26%20to%3Dx".to_string()]);
    assert!(r.paster.pasted().is_empty() && r.paster.pasted_transient().is_empty() && r.paster.shortcuts().is_empty());
    assert!(r.dictations().is_empty(), "un nouveau mail n'entre pas dans l'historique");
    assert!(r.cleanup_requests().is_empty(), "le modèle de mise au propre n'est pas appelé");
    assert_eq!(r.paster.selected_reads(), 0, "un nouveau mail ne lit pas la sélection");
    assert!(r.indicator.states().contains(&IndicatorState::Done), "{:?}", r.indicator.states());
    assert!(!r.controller.is_busy());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: mail.nouveau (objet : 19 signes)"), "{log}");
    let everything = format!("{log}|{:?}|{:?}", r.indicator.states(), r.dictations());
    for forbidden in ["SECRET", "OBJET", "to=x"] {
        assert!(!everything.contains(forbidden), "{forbidden} : trace dans le journal ou la pastille : {everything}");
    }

    // Sans objet : un message vierge.
    let r = rig_with(command_settings(), "Nouveau mail", "ne doit pas servir", true);
    r.dictate_under_key();
    assert_eq!(r.paster.opened(), vec!["mailto:".to_string()]);
    assert!(r.dictations().is_empty() && r.paster.pasted().is_empty());

    // La messagerie ne s'ouvre pas : message fixe.
    let r = rig_with(command_settings(), "Nouveau courriel SECRET-OBJET", "ne doit pas servir", true);
    r.paster.set_open_error(Some("ouverture impossible"));
    r.dictate_under_key();
    assert!(r.paster.opened().is_empty());
    assert!(r.indicator.states().contains(&message("Mail non ouvert")), "{:?}", r.indicator.states());
    assert!(!format!("{:?}", r.indicator.states()).contains("SECRET"));
}

/// C11 tâche 2 : une phrase **calculée** (mot d'ouverture × nom à dire) ouvre l'application de la liste, et seulement elle (retrouvée dans
/// l'énumération fraîche) ; une application hors liste ou une application disparue ne s'ouvre pas ; ni le journal ni la pastille ni
/// l'historique ne contiennent le nom, ni les mots d'ouverture dits.
#[test]
fn under_the_command_key_a_computed_app_phrase_opens_only_an_app_of_the_list_and_leaves_no_trace() {
    let word = scriibe_core::voice_app::VoiceApp {
        id: "appli.1".into(),
        name: "Microsoft Word".into(),
        app_id: "com.SECRET-ID.Word".into(),
        phrases: Vec::new(),
        names: vec!["Word SECRET-NOM".into(), "le traitement de texte".into()],
    };
    let settings = AppSettings { voice_apps: vec![word], ..command_settings() };
    for heard in ["Lance Word SECRET-NOM.", "Ouvrez le traitement de texte", "Open Word SECRET-NOM"] {
        let r = rig_with(settings.clone(), heard, "ne doit pas servir", true);
        r.paster.set_installed_apps(&["com.apple.Notes", "com.SECRET-ID.Word"]);
        r.dictate_under_key();
        assert_eq!(r.paster.opened_apps(), vec!["com.SECRET-ID.Word".to_string()], "{heard}");
        assert!(
            r.paster.pasted().is_empty() && r.paster.opened().is_empty() && r.dictations().is_empty() && r.cleanup_requests().is_empty()
        );
        let everything = format!("{}|{:?}|{:?}", r.world.log.lines().join("\n"), r.indicator.states(), r.history.items());
        let lower = everything.to_lowercase();
        assert!(
            !everything.contains("SECRET") && !lower.contains("microsoft") && !lower.contains("traitement") && !lower.contains("lance"),
            "{heard} : trace : {everything}"
        );
    }
    // Hors liste : une application installée mais pas dans la liste ne s'ouvre jamais ; l'application retirée de l'ordinateur non plus.
    let r = rig_with(settings.clone(), "Ouvre Notes", "ne doit pas servir", true);
    r.paster.set_installed_apps(&["com.apple.Notes", "com.SECRET-ID.Word"]);
    r.dictate_under_key();
    assert!(r.paster.opened_apps().is_empty(), "Notes n'est pas dans la liste");
    let r = rig_with(settings, "Ouvre le traitement de texte", "ne doit pas servir", true);
    r.paster.set_installed_apps(&["com.apple.Notes"]);
    r.dictate_under_key();
    assert!(r.paster.opened_apps().is_empty(), "l'application n'est plus installée : rien ne se lance");
}

/// Non-régression : sans la touche de commande, « nouveau mail … » est du texte comme un autre, et rien n'est ouvert.
#[test]
fn without_the_command_key_new_mail_is_pasted_as_text_and_opens_nothing() {
    let heard = "Nouveau mail réunion de lundi";
    let r = rig_with(command_settings(), heard, heard, true);
    r.dictate_without_command();
    assert!(r.paster.opened().is_empty());
    assert_eq!(r.paster.pasted().len(), 1, "la phrase est collée comme du texte");
    assert_eq!(r.history.items().len(), 1);
}

/// Une application de la liste dite sous la touche s'ouvre ; rien n'est collé ni gardé dans l'historique, le modèle n'est pas appelé, et ni
/// le journal ni la pastille ne contiennent son nom, son identifiant système ni ses phrases.
#[test]
fn under_the_command_key_an_app_of_the_list_opens_and_leaves_no_trace() {
    let r = rig_with(app_settings(), "Ouvre le navigateur SECRET-PHRASE.", "ne doit pas servir", true);
    r.paster.set_installed_apps(&["com.apple.Notes", "com.SECRET-ID.App"]);
    r.paster.set_selected(FakeSelected::Text("SECRET-456".into()));
    r.dictate_under_key();
    assert_eq!(r.paster.opened_apps(), vec!["com.SECRET-ID.App".to_string()]);
    assert!(r.paster.pasted().is_empty() && r.paster.pasted_transient().is_empty() && r.paster.opened().is_empty());
    assert!(r.dictations().is_empty(), "une application ouverte à la voix n'entre pas dans l'historique");
    assert!(r.cleanup_requests().is_empty());
    assert_eq!(r.paster.selected_reads(), 0);
    assert!(r.indicator.states().contains(&message("Ouverture de l'application")), "{:?}", r.indicator.states());
    assert!(!r.controller.is_busy());
    let log = r.world.log.lines().join("\n");
    assert!(log.contains("commande: appli.1"), "{log}");
    let everything = format!("{log}|{:?}|{:?}", r.indicator.states(), r.dictations());
    for forbidden in ["SECRET", "Navigateur", "navigateur", "com."] {
        assert!(!everything.contains(forbidden), "{forbidden} : trace dans le journal ou la pastille : {everything}");
    }
}

/// Une application **hors de la liste** installée est refusée, quelle que soit la phrase ou le réglage : un `voiceApps` écrit à la main
/// (identifiant piégé, application désinstallée) n'ouvre rien ; message fixe, et ni l'identifiant ni le nom dans la trace.
#[test]
fn an_app_outside_the_fresh_list_is_refused_with_a_fixed_message() {
    let trapped = scriibe_core::voice_app::VoiceApp { app_id: "-a Calculator".into(), ..navigateur() };
    for (settings, installed) in [
        (app_settings(), vec!["com.apple.Notes"]), // désinstallée depuis le choix
        (app_settings(), vec![]),                  // aucune liste
        (AppSettings { voice_apps: vec![trapped], ..command_settings() }, vec!["com.apple.Notes", "com.SECRET-ID.App"]), // piégée
    ] {
        let r = rig_with(settings, "Ouvre le navigateur SECRET-PHRASE", "x", true);
        r.paster.set_installed_apps(&installed);
        r.dictate_under_key();
        assert!(r.paster.opened_apps().is_empty(), "rien n'est lancé");
        assert!(r.paster.pasted().is_empty() && r.dictations().is_empty() && r.paster.opened().is_empty());
        assert!(r.indicator.states().contains(&message("Application introuvable")), "{:?}", r.indicator.states());
        let log = r.world.log.lines().join("\n");
        let everything = format!("{log}|{:?}", r.indicator.states());
        for forbidden in ["SECRET", "Navigateur", "Calculator"] {
            assert!(!everything.contains(forbidden), "{forbidden} : {everything}");
        }
    }
    // L'application est dans la liste mais le système ne l'ouvre pas : un autre message fixe.
    let r = rig_with(app_settings(), "Ouvre le navigateur SECRET-PHRASE", "x", true);
    r.paster.set_installed_apps(&["com.SECRET-ID.App"]);
    r.paster.set_open_error(Some("ouverture impossible"));
    r.dictate_under_key();
    assert!(r.paster.opened_apps().is_empty());
    assert!(r.indicator.states().contains(&message("Application non ouverte")), "{:?}", r.indicator.states());
}

/// Non-régression : sans la touche de commande, la phrase d'une application est du texte comme un autre, et rien n'est ouvert.
#[test]
fn without_the_command_key_an_app_phrase_is_pasted_as_text_and_opens_nothing() {
    let heard = "Ouvre le navigateur SECRET-PHRASE";
    let r = rig_with(app_settings(), heard, heard, true);
    r.paster.set_installed_apps(&["com.SECRET-ID.App"]);
    r.dictate_without_command();
    assert!(r.paster.opened_apps().is_empty());
    assert_eq!(r.paster.pasted().len(), 1, "la phrase est collée comme du texte");
    assert_eq!(r.history.items().len(), 1);
}

// ---- Reformulation de la sélection (chantier 6, étape 4) : moteur sur cet ordinateur, ou accord lié au moteur ----

fn rewrite_rig(heard: &'static str, answer: &'static str, settings: AppSettings) -> Rig {
    let r = rig_with(settings, heard, answer, true);
    r.paster.set_selected(FakeSelected::Text("SECRET la reunion est annulee".into()));
    r
}

fn rewrite_requests(r: &Rig) -> Vec<scriibe_engines::http::HttpRequest> {
    r.world.requests().into_iter().filter(|q| q.url.contains("/v1/chat/completions")).filter(|q| !q.body.is_empty()).collect()
}

fn nothing_said_or_selected_in(r: &Rig) {
    let traces = format!("{}|{:?}|{:?}", r.world.log.lines().join("\n"), r.indicator.states(), r.dictations());
    assert!(!traces.contains("SECRET") && !traces.contains("amical"), "trace de la sélection ou de la consigne : {traces}");
}

/// Sous la touche, avec une sélection, une consigne libre reformule la sélection avec le moteur de cet ordinateur : la réponse remplace la
/// sélection par un collage transitoire ; rien dans l'historique ; ni le journal ni la pastille ne contiennent la sélection ou la consigne.
#[test]
fn under_the_command_key_an_instruction_rewrites_the_selection_with_an_engine_on_this_computer() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    r.dictate_under_key();
    assert_eq!(r.paster.pasted_transient(), vec!["Coucou ! La réunion est annulée.".to_string()]);
    assert!(r.paster.pasted().is_empty(), "jamais un collage ordinaire");
    assert!(r.dictations().is_empty());
    assert_eq!(r.paster.selected_reads(), 1);
    let requests = rewrite_requests(&r);
    let sent: Vec<&scriibe_engines::http::HttpRequest> =
        requests.iter().filter(|q| String::from_utf8_lossy(&q.body).contains("<consigne>")).collect();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].url.starts_with("http://127.0.0.1:1234/"));
    assert!(!sent[0].follow_redirects);
    assert!(r.indicator.states().contains(&IndicatorState::Done));
    assert!(r.world.log.lines().iter().any(|l| l.contains("commande: reformulation collée")), "{:?}", r.world.log.lines());
    nothing_said_or_selected_in(&r);
    assert!(!r.controller.is_busy());
}

/// Linux ne lit pas la sélection : « Non disponible sous Linux », sans rien lire ni envoyer.
#[test]
fn under_the_command_key_a_rewrite_is_not_available_where_the_selection_cannot_be_read() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou !", command_settings());
    r.paster.set_reads_selection(false);
    r.dictate_under_key();
    assert!(r.indicator.states().contains(&message("Non disponible sous Linux")), "{:?}", r.indicator.states());
    assert_eq!(r.paster.selected_reads(), 0);
    assert!(rewrite_requests(&r).iter().all(|q| !String::from_utf8_lossy(&q.body).contains("<consigne>")));
    assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty());
}

/// Sans sélection, une consigne n'est pas une commande (« Commande inconnue ») ; sélection illisible : « Sélection illisible ». Le modèle
/// n'est jamais appelé.
#[test]
fn under_the_command_key_an_instruction_without_a_readable_selection_sends_nothing() {
    for (selected, expected) in [
        (FakeSelected::NoSelection, "Commande inconnue"),
        (FakeSelected::Text("   ".into()), "Commande inconnue"),
        (FakeSelected::Unreadable(Unreadable::ClipboardNotText), "Sélection illisible"),
    ] {
        let r = rewrite_rig("cherche les fautes", "x", command_settings());
        r.paster.set_selected(selected);
        r.dictate_under_key();
        assert!(r.indicator.states().contains(&message(expected)), "{expected} : {:?}", r.indicator.states());
        assert!(r.cleanup_requests().is_empty());
        assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty());
    }
}

/// Un moteur hors de cet ordinateur sans accord (un LM Studio sur une autre machine de la maison) : rien n'est envoyé, rien n'est remplacé,
/// message fixe qui renvoie au réglage. Avec l'accord lié à ce moteur, la reformulation se fait.
#[test]
fn under_the_command_key_an_engine_elsewhere_needs_its_consent() {
    let remote = AppSettings { lm_studio_url: "http://192.168.1.20:1234".into(), lm_studio_model: "gemma".into(), ..command_settings() };
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", remote.clone());
    r.dictate_under_key();
    assert!(
        r.indicator
            .states()
            .contains(&message("Reformulation impossible : moteur hors de cet ordinateur, sans accord ({carte:commandes-reformulation})")),
        "{:?}",
        r.indicator.states()
    );
    assert!(rewrite_requests(&r).iter().all(|q| !String::from_utf8_lossy(&q.body).contains("SECRET")), "la sélection n'est pas partie");
    assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty() && r.paster.copied().is_empty());
    nothing_said_or_selected_in(&r);
    let mut given = remote;
    given.rewrite_consent = scriibe_core::rewrite::binding(&given);
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", given);
    r.dictate_under_key();
    assert_eq!(r.paster.pasted_transient(), vec!["Coucou ! La réunion est annulée.".to_string()]);
}

/// La personne a changé d'application pendant l'appel au modèle : le texte n'est pas collé dans la nouvelle application, il est seulement
/// copié, avec un message fixe.
#[test]
fn under_the_command_key_a_rewrite_is_only_copied_when_the_foreground_application_changed() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    *r.switch_app_during_model.lock().unwrap() = Some(AppInfo { name: "Messages".into(), id: Some("com.apple.MobileSMS".into()) });
    r.dictate_under_key();
    assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty(), "rien n'est collé dans une autre application");
    // Copié marqué « ne pas garder » (historique Win+V, presse-papiers du cloud, gestionnaires du Mac), jamais par la copie ordinaire.
    assert_eq!(r.paster.copied_transient(), vec!["Coucou ! La réunion est annulée.".to_string()]);
    assert!(r.paster.copied().is_empty());
    let shortcut = if cfg!(target_os = "macos") { "⌘V" } else { "Ctrl+V" };
    assert!(
        r.indicator.states().contains(&message(&format!("Reformulation copiée : l'application a changé, à coller avec {shortcut}"))),
        "{:?}",
        r.indicator.states()
    );
    nothing_said_or_selected_in(&r);
}

/// Réponse écartée, identique, moteur en panne : la sélection reste intacte (rien n'est collé ni copié), message fixe.
#[test]
fn under_the_command_key_a_failed_rewrite_replaces_nothing() {
    for (answer, expected) in [
        ("Voici une version plus amicale : coucou !", "Reformulation impossible : réponse du modèle écartée"),
        ("SECRET la reunion est annulee", "Rien à changer"),
    ] {
        let r = rewrite_rig("Rends ça plus amical", answer, command_settings());
        r.dictate_under_key();
        assert!(r.indicator.states().contains(&message(expected)), "{expected} : {:?}", r.indicator.states());
        assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty() && r.paster.copied().is_empty());
        nothing_said_or_selected_in(&r);
    }
    let r = rewrite_rig("Rends ça plus amical", "Coucou !", command_settings());
    r.cleanup_fails.store(true, Ordering::SeqCst);
    r.dictate_under_key();
    assert!(r.indicator.states().contains(&message("Reformulation impossible — LM Studio : erreur 500")), "{:?}", r.indicator.states());
    assert!(r.paster.pasted_transient().is_empty() && r.paster.copied().is_empty());
    let r = rewrite_rig("Rends ça plus amical", "Coucou !", command_settings());
    r.paster.set_selected(FakeSelected::Text("a".repeat(scriibe_core::rewrite::MAX_SELECTION_CHARS + 1)));
    r.dictate_under_key();
    assert!(r.indicator.states().contains(&message("Sélection trop longue pour la reformulation (3 000 signes au plus)")));
    assert!(r.cleanup_requests().is_empty());
}

// ---- « Reformuler » (C2, tâche 4) : consigne fixe, garde-fou du registre ----

fn rephrase_rig(heard: &'static str, answer: &'static str, selection: &str) -> Rig {
    let r = rig_with(AppSettings { keep_command_text: true, ..command_settings() }, heard, answer, true);
    r.paster.set_selected(FakeSelected::Text(selection.into()));
    r
}

/// « Reformuler » sous la touche : la sélection part avec la consigne fixe du pack (jamais la phrase dite), la réponse qui garde les
/// mêmes personnes remplace la sélection par un collage transitoire ; l'historique a une entrée de commande, sans la sélection ni le texte produit.
#[test]
fn under_the_command_key_rephrase_rewrites_the_selection_with_the_fixed_instruction() {
    let r = rephrase_rig(
        "Reformuler",
        "SECRET : tu sais, je n'ai pas fini le rapport, tu l'auras demain.",
        "SECRET euh tu sais le rapport là je l'ai pas fini tu l'auras demain",
    );
    r.dictate_under_key();
    assert_eq!(r.paster.pasted_transient(), vec!["SECRET : tu sais, je n'ai pas fini le rapport, tu l'auras demain.".to_string()]);
    assert!(r.paster.pasted().is_empty(), "jamais un collage ordinaire");
    let sent: Vec<_> = rewrite_requests(&r).into_iter().filter(|q| String::from_utf8_lossy(&q.body).contains("<consigne>")).collect();
    assert_eq!(sent.len(), 1, "un seul appel, pas de second essai");
    let body = String::from_utf8_lossy(&sent[0].body).to_string();
    assert!(body.contains("<consigne>Reformule simplement"), "la consigne fixe du pack français : {body}");
    assert!(!body.contains("<consigne>Reformuler"), "la phrase dite n'est pas la consigne");
    assert!(r.indicator.states().contains(&IndicatorState::Done));
    // Historique : une entrée « commande » (réussie), sans la sélection ni le texte produit ; aucune dictée.
    assert!(r.dictations().is_empty());
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].command.as_ref().map(|c| (c.id.as_str(), c.ok)), Some(("reformuler.simple", true)));
    let traces = format!("{}|{:?}|{:?}", r.world.log.lines().join("\n"), r.indicator.states(), entries);
    assert!(!traces.contains("SECRET") && !traces.contains("Reformule simplement"), "trace de la sélection ou de la consigne : {traces}");
}

/// Garde-fou du registre (R7, test de la tâche 4) : un « vous » glissé dans une sélection tutoyée, une personne qui disparaît ou qui
/// apparaît → rien n'est remplacé, rien n'est copié, message fixe ; le journal ne nomme que les classes.
#[test]
fn under_the_command_key_rephrase_keeps_the_selection_when_the_register_changes() {
    for (selection, answer, classes) in [
        ("SECRET tu peux m'envoyer le fichier", "SECRET : pouvez-vous m'envoyer le fichier ?", "TU → VOUS"),
        ("SECRET vous trouverez le devis en pièce jointe", "SECRET : tu trouveras le devis en pièce jointe.", "VOUS → TU"),
        ("SECRET je pense que la réunion devrait être déplacée", "SECRET : la réunion devrait être déplacée.", "JE → aucune"),
        ("SECRET la réunion est déplacée au lundi", "SECRET : on déplace la réunion au lundi.", "aucune → ON"),
    ] {
        let r = rephrase_rig("Reformuler", answer, selection);
        r.dictate_under_key();
        let expected = "Reformulation non faite : le tutoiement, le vouvoiement ou la personne changeait";
        assert!(r.indicator.states().contains(&message(expected)), "{selection} : {:?}", r.indicator.states());
        assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty() && r.paster.copied().is_empty());
        assert!(r.paster.copied_transient().is_empty());
        let log = r.world.log.lines().join("\n");
        assert!(log.contains(&format!("reformulation: réponse écartée (registre : {classes})")), "{classes} : {log}");
        assert!(!log.contains("SECRET") && !r.indicator.states().iter().any(|s| format!("{s:?}").contains("SECRET")), "{log}");
        let entries = r.command_entries();
        assert_eq!(entries.iter().map(|e| e.command.as_ref().map(|c| c.ok)).collect::<Vec<_>>(), vec![Some(false)]);
    }
}

/// Sans sélection, « Reformuler » est une commande reconnue qui dit « Aucune sélection » (pas « Commande inconnue ») ; le modèle n'est pas appelé.
#[test]
fn under_the_command_key_rephrase_without_a_selection_sends_nothing() {
    for selected in [FakeSelected::NoSelection, FakeSelected::Text("   ".into())] {
        let r = rephrase_rig("Reformuler", "x", "");
        r.paster.set_selected(selected);
        r.dictate_under_key();
        assert!(r.indicator.states().contains(&message("Aucune sélection")), "{:?}", r.indicator.states());
        assert!(r.cleanup_requests().is_empty());
        assert!(r.paster.pasted_transient().is_empty() && r.paster.pasted().is_empty());
    }
}

/// Le piège du cadrage : « reformule en plus court » (ou tout mot proche) n'est pas la commande ; c'est une consigne libre, envoyée
/// telle quelle, sans « Commande non reconnue ». Même chose pour « raccourcis » (un seul mot, jamais « proche » d'une phrase d'un mot).
#[test]
fn under_the_command_key_a_free_instruction_close_to_rephrase_stays_a_free_instruction() {
    for heard in ["Reformule en plus court", "Raccourcis", "Reformulons", "Reformule ça en plus amical"] {
        let r = rewrite_rig(heard, "Coucou ! La réunion est annulée.", command_settings());
        r.dictate_under_key();
        assert!(!r.indicator.states().contains(&message("Commande non reconnue")), "{heard} : {:?}", r.indicator.states());
        let sent: Vec<_> = rewrite_requests(&r).into_iter().filter(|q| String::from_utf8_lossy(&q.body).contains("<consigne>")).collect();
        assert_eq!(sent.len(), 1, "{heard}");
        assert!(String::from_utf8_lossy(&sent[0].body).contains(&format!("<consigne>{heard}</consigne>")), "{heard}");
        assert!(r.command_entries().is_empty(), "une consigne libre n'écrit rien dans l'historique : {heard}");
    }
}

/// Sans la touche de commande, « Reformuler » est du texte comme un autre : rien n'est lu ni envoyé.
#[test]
fn without_the_command_key_rephrase_is_pasted_as_text() {
    let r = rephrase_rig("Reformuler", "Reformuler", "SECRET texte sélectionné");
    r.dictate_without_command();
    assert_eq!(r.paster.pasted().len(), 1, "la phrase est collée comme du texte");
    assert_eq!(r.paster.selected_reads(), 0);
    assert!(r.paster.pasted_transient().is_empty());
}

/// Relecture de la tâche 10 : la personne a changé d'application **avant** la lecture de la sélection (pendant la transcription). La
/// sélection de l'autre application n'est ni lue ni envoyée : sinon, revenue dans la première, elle y verrait collée la reformulation
/// d'un texte d'ailleurs.
#[test]
fn under_the_command_key_a_rewrite_reads_nothing_when_the_application_changed_before_the_selection_was_read() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    *r.switch_app_during_transcription.lock().unwrap() = Some(AppInfo { name: "Messages".into(), id: Some("com.apple.MobileSMS".into()) });
    r.dictate_under_key();
    assert_eq!(r.paster.selected_reads(), 0, "la sélection de l'autre application n'est pas lue");
    assert!(rewrite_requests(&r).iter().all(|q| !String::from_utf8_lossy(&q.body).contains("<consigne>")), "rien n'est envoyé");
    assert!(r.indicator.states().contains(&message("Reformulation impossible : l'application a changé")), "{:?}", r.indicator.states());
    assert!(r.paster.pasted_transient().is_empty() && r.paster.copied_transient().is_empty() && r.paster.copied().is_empty());
    nothing_said_or_selected_in(&r);
}

/// Application inconnue à l'appui : on ne peut pas vérifier qu'on colle au même endroit, donc rien n'est lu ni envoyé.
#[test]
fn under_the_command_key_a_rewrite_reads_nothing_when_the_application_is_unknown() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    r.apps.set(AppInfo::unknown());
    r.dictate_under_key();
    assert_eq!(r.paster.selected_reads(), 0);
    assert!(rewrite_requests(&r).iter().all(|q| !String::from_utf8_lossy(&q.body).contains("<consigne>")));
    assert!(r.paster.pasted_transient().is_empty() && r.paster.copied_transient().is_empty());
    assert!(r.indicator.states().contains(&message("Reformulation impossible : l'application a changé")), "{:?}", r.indicator.states());
    // L'application devient inconnue pendant l'appel : seulement copié.
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    *r.switch_app_during_model.lock().unwrap() = Some(AppInfo::unknown());
    r.dictate_under_key();
    assert!(r.paster.pasted_transient().is_empty());
    assert_eq!(r.paster.copied_transient().len(), 1);
}

/// Wayland : le système ne sait pas dire l'application au premier plan (`can_tell` faux), « Inconnue » à l'appui comme au collage :
/// la reformulation se fait et remplace la sélection (essai du PC Linux, tâche 5 : sans cela elle ne marchait jamais).
#[test]
fn under_the_command_key_a_rewrite_works_where_the_system_cannot_tell_the_application() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    r.apps.set(AppInfo::unknown());
    r.apps.set_blind();
    r.dictate_under_key();
    assert_eq!(r.paster.pasted_transient(), vec!["Coucou ! La réunion est annulée.".to_string()]);
    assert!(r.paster.copied_transient().is_empty());
    nothing_said_or_selected_in(&r);
}

/// Copie refusée après un changement d'application : message fixe, rien de collé ; collage refusé par l'application (copié seulement) :
/// message fixe avec la raison du système.
#[test]
fn under_the_command_key_a_rewrite_that_cannot_be_copied_or_pasted_says_so_without_the_text() {
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    *r.switch_app_during_model.lock().unwrap() = Some(AppInfo { name: "Messages".into(), id: Some("com.apple.MobileSMS".into()) });
    r.paster.fail_copy();
    r.dictate_under_key();
    assert!(r.indicator.states().contains(&message("Reformulation non collée : l'application a changé")), "{:?}", r.indicator.states());
    assert!(r.paster.pasted_transient().is_empty() && r.paster.copied_transient().is_empty());
    nothing_said_or_selected_in(&r);
    let r = rewrite_rig("Rends ça plus amical", "Coucou ! La réunion est annulée.", command_settings());
    r.paster.set_outcome(PasteOutcome::CopiedOnly("Accessibilité refusée".into()));
    r.dictate_under_key();
    let shortcut = if cfg!(target_os = "macos") { "⌘V" } else { "Ctrl+V" };
    assert!(
        r.indicator.states().contains(&message(&format!("Reformulation copiée, à coller avec {shortcut} — Accessibilité refusée"))),
        "{:?}",
        r.indicator.states()
    );
    nothing_said_or_selected_in(&r);
}

// ---- Chantier 5 : erreurs qui restent affichées et son d'erreur ----

fn failure(kind: FailureKind, text: &str) -> Failure {
    Failure::new(kind, text)
}

fn error_sounds(r: &Rig) -> usize {
    r.sounds.played().iter().filter(|s| s.as_str() == "Erreur").count()
}

/// Relecture C5, lacune : l'échec du micro à l'appui passe par `fail_dictation` (genre Dictation, erreur gardée, pas de son d'erreur) ; un
/// appui répété donne une seconde erreur identique (c'est ce qui exige de garder la mesure de la capsule, I1) ; rien ne démarre.
#[test]
fn a_microphone_that_will_not_open_keeps_a_dictation_failure_without_the_error_sound() {
    let r = rig("x", "x");
    r.recorder.fail_to_start("Aucun micro disponible");
    r.key_down();
    r.key_up();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::Dictation, "Aucun micro disponible")]);
    assert_eq!(error_sounds(&r), 0, "le son d'erreur est celui des commandes");
    assert!(!r.controller.is_recording() && !r.controller.is_busy());
    r.key_down();
    r.key_up();
    assert_eq!(r.indicator.failures().len(), 2, "un appui répété redonne la même erreur");
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
}

/// Relecture C5, lacune : une transcription en échec garde l'erreur (genre Dictation), sans son, sans collage ni historique, et la
/// dictée suivante repart.
#[test]
fn a_transcription_that_fails_keeps_a_dictation_failure_and_pastes_nothing() {
    let r = rig("bonjour", "Bonjour.");
    r.transcription_fails.store(true, Ordering::SeqCst);
    r.dictate();
    let failures = r.indicator.failures();
    assert!(matches!(failures.as_slice(), [f] if f.kind == FailureKind::Dictation && !f.message.is_empty()), "{failures:?}");
    assert_eq!(error_sounds(&r), 0);
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty() && !r.controller.is_busy());
    r.transcription_fails.store(false, Ordering::SeqCst);
    r.dictate();
    assert_eq!(r.paster.pasted().len(), 1, "la dictée suivante réussit");
    assert_eq!(r.indicator.failures().len(), 1);
}

#[test]
fn a_phrase_that_is_no_command_stays_on_screen_as_not_recognised_with_the_error_sound() {
    let r = command_rig("mets ça en rouge et en gras");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::NotRecognised, "Commande non reconnue")]);
    assert_eq!(error_sounds(&r), 1);
    let r = command_rig("un deux trois quatre cinq six sept huit neuf dix onze douze treize quatorze quinze seize dix-sept dix-huit dix-neuf vingt vingt-et-un vingt-deux vingt-trois vingt-quatre vingt-cinq vingt-six");
    r.dictate_under_key();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::NotRecognised, "Commande trop longue")]);
}

#[test]
fn a_command_that_cannot_be_done_stays_on_screen_as_not_done_with_the_error_sound() {
    let r = command_rig("Mets en gras");
    r.dictate_under_key();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::NotDone, "Aucune sélection")]);
    assert_eq!(error_sounds(&r), 1);
    let r = command_rig("Mets en gras");
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::Failed));
    r.dictate_under_key();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::NotDone, "Sélection illisible")]);
    // Le dictionnaire qui refuse : le message du refus reste, pas le message de réussite.
    let r = command_rig("Ajoute au dictionnaire");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    *r.commands.fail_with.lock().unwrap() = Some("Déjà dans le dictionnaire");
    r.dictate_under_key();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::NotDone, "Déjà dans le dictionnaire")]);
}

#[test]
fn a_command_that_succeeds_neither_keeps_the_pill_nor_plays_the_error_sound() {
    let r = command_rig("Mets en gras");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert_eq!(r.paster.shortcuts().len(), 1);
    assert!(r.indicator.failures().is_empty());
    assert_eq!(error_sounds(&r), 0);
    // Un succès du dictionnaire (message d'information) non plus.
    let r = command_rig("Ajoute au dictionnaire");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert!(r.indicator.failures().is_empty() && error_sounds(&r) == 0, "{:?}", r.indicator.states());
}

#[test]
fn without_the_key_an_unreadable_selection_is_a_failure_that_stays_even_though_the_phrase_is_pasted() {
    let r = rig("Ajouter au dictionnaire", "Ajouter au dictionnaire.");
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::ClipboardNotText));
    r.dictate();
    assert_eq!(r.paster.pasted().len(), 1, "la dictée a réussi");
    assert_eq!(
        r.indicator.failures(),
        vec![failure(
            FailureKind::NotDone,
            "Commande non faite : le presse-papiers contient autre chose que du texte — phrase collée comme du texte"
        )]
    );
    assert_eq!(error_sounds(&r), 1);
    // Une dictée ordinaire sans commande ne produit aucune erreur.
    let r = rig("Bonjour tout le monde", "Bonjour tout le monde.");
    r.dictate();
    assert!(r.indicator.failures().is_empty() && error_sounds(&r) == 0);
}

#[test]
fn a_dictation_in_failure_stays_on_screen_without_the_error_sound() {
    let r = rig("x", "x");
    r.recorder.set_recording(2.0, 0.0005);
    r.dictate();
    let failures = r.indicator.failures();
    assert!(
        matches!(failures.as_slice(), [f] if f.kind == FailureKind::Dictation && f.message.starts_with("Aucun son capté — vérifie le micro")),
        "{failures:?}"
    );
    assert_eq!(error_sounds(&r), 0, "le son d'erreur est celui des commandes");
    // Une transcription qui ne rend rien (« Rien entendu ») reste temporaire.
    let r = rig("", "");
    r.dictate();
    assert!(r.indicator.failures().is_empty(), "{:?}", r.indicator.states());
}

#[test]
fn partial_successes_stay_temporary() {
    // Le texte est dans le presse-papiers, à coller à la main : pas une erreur qui reste.
    let r = command_rig("Mets entre parenthèses");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.paster.set_outcome(PasteOutcome::CopiedOnly("autorisation manquante".into()));
    r.dictate_under_key();
    assert!(r.indicator.failures().is_empty(), "{:?}", r.indicator.states());
    assert_eq!(error_sounds(&r), 0);
}

#[test]
fn no_error_sound_when_the_person_has_turned_the_sounds_off() {
    for settings in [
        AppSettings { sound_volume: 0.0, ..command_settings() },
        AppSettings {
            start_sound_name: scriibe_core::settings::NO_SOUND.into(),
            end_sound_name: scriibe_core::settings::NO_SOUND.into(),
            ..command_settings()
        },
    ] {
        let r = rig_with(settings, "mets ça en rouge et en gras", "x", true);
        r.dictate_under_key();
        assert_eq!(r.indicator.failures().len(), 1, "l'erreur reste affichée");
        assert_eq!(error_sounds(&r), 0, "mais sans son : la personne a coupé les sons");
    }
    // Un seul des deux sons coupé : le son d'erreur joue.
    let settings = AppSettings { end_sound_name: scriibe_core::settings::NO_SOUND.into(), ..command_settings() };
    let r = rig_with(settings, "mets ça en rouge et en gras", "x", true);
    r.dictate_under_key();
    assert_eq!(error_sounds(&r), 1);
}

// ---- Chantier 5, tâche 2 : une commande désactivée ----

/// Sans la touche, la phrase d'une commande désactivée est du texte à coller (rien n'est lu ni exécuté) ; les autres commandes marchent.
#[test]
fn a_disabled_command_is_pasted_as_text_without_the_key_and_the_others_still_work() {
    let settings = AppSettings { disabled_commands: vec!["dictionnaire.ajouter".into()], ..command_settings() };
    let r = rig_with(settings.clone(), "Ajoute au dictionnaire", "Ajoute au dictionnaire.", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_without_command();
    assert_eq!(r.paster.pasted().len(), 1, "la phrase est collée comme du texte");
    assert!(r.commands.heard.lock().unwrap().is_empty());
    assert_eq!(r.paster.selected_reads(), 0);
    assert!(r.indicator.failures().is_empty() && error_sounds(&r) == 0);
    // Témoin : une autre commande, non coupée, agit.
    let r = rig_with(settings, "Ajoute au dictionnaire", "x", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert!(r.commands.heard.lock().unwrap().is_empty(), "sous la touche aussi, la commande coupée ne s'exécute pas");
}

/// Sous la touche, la commande désactivée donne l'erreur « Commande désactivée » (qui reste, avec le son), sans rien coller, lire ni garder.
#[test]
fn under_the_key_a_disabled_command_says_so_stays_on_screen_and_does_nothing() {
    let settings = AppSettings { disabled_commands: vec!["format.gras".into()], ..command_settings() };
    let r = rig_with(settings.clone(), "Mets en gras", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert_eq!(r.indicator.failures(), vec![failure(FailureKind::NotRecognised, "Commande désactivée")]);
    assert_eq!(error_sounds(&r), 1);
    assert!(r.paster.pasted().is_empty() && r.paster.shortcuts().is_empty() && r.dictations().is_empty());
    assert!(r.cleanup_requests().is_empty());
    assert_eq!(r.paster.selected_reads(), 0, "la sélection n'est pas lue");
    nothing_said_or_selected_in(&r);
    // Témoin : l'italique, non coupé, s'exécute.
    let r = rig_with(settings, "Mets en italique", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert!(r.indicator.failures().is_empty());
    assert_eq!(r.paster.shortcuts().len(), 1);
}

/// Carnet du 25/11 : l'historique dit quel modèle a servi à la mise au propre, et rien quand le modèle n'a pas été appelé.
#[test]
fn the_history_names_the_model_only_when_it_was_called() {
    let r = rig("bonjour tout le monde on commence", "Hello everyone, let's get started.");
    r.key_down();
    r.shift_down();
    r.key_up();
    let d = &r.history.items()[0];
    assert_eq!(d.timing.as_ref().unwrap().outcome, Cleanup::Translated);
    assert!(d.model.as_deref().is_some_and(|m| !m.is_empty()), "{:?}", d.model);

    let r = rig("bonjour", "Bonjour.");
    r.key_down();
    r.key_up();
    let d = &r.history.items()[0];
    assert_eq!(d.timing.as_ref().unwrap().outcome, Cleanup::Short);
    assert_eq!(d.model, None);
}

// ---- Tâche 12 : corriger aussi le mot dans le texte d'origine ----

fn text_edit() -> Origin {
    Origin { app: "TextEdit".into(), handle: 42, id: Some("com.apple.TextEdit".into()) }
}

/// Un Rig prêt pour `correct_origin` : l'appli d'origine est connue de l'essai, la sélection y est « cri be ».
fn correction_rig() -> Rig {
    let r = rig("bonjour", "Bonjour.");
    r.paster.set_origin(Some(text_edit()));
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r
}

#[test]
fn commands_501_the_command_keeps_the_app_it_read_the_selection_in() {
    let r = rig("Ajoute au Dictionnaire", "ne doit pas servir");
    r.paster.set_origin(Some(text_edit()));
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(*r.commands.origins.lock().unwrap(), vec![Some(text_edit())]);
    // Un système qui ne sait pas dire l'appli (Linux) : la commande marche, sans correction possible.
    let r = rig("Ajoute au Dictionnaire", "ne doit pas servir");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert_eq!(*r.commands.origins.lock().unwrap(), vec![None]);
    assert_eq!(*r.commands.heard.lock().unwrap(), vec!["cri be".to_string()]);
}

/// Cas nominal : retour à l'appli d'origine, même sélection → un seul collage du mot écrit, rien d'autre.
#[test]
fn commands_502_the_written_word_replaces_the_selection_in_the_origin_app() {
    let r = correction_rig();
    let original = SelectedText::new("cri be");
    assert_eq!(r.controller.correct_origin(&text_edit(), &original, "Scriibe"), Ok(()));
    assert_eq!(r.paster.focused(), vec![text_edit()]);
    assert_eq!(r.paster.pasted(), vec![("Scriibe".to_string(), true)], "un seul collage : un seul ⌘Z");
    assert!(r.dictations().is_empty(), "une correction n'entre pas dans l'historique");
    assert!(r.indicator.states().contains(&IndicatorState::Done));
    assert!(r.indicator.failures().is_empty());
    assert!(r.world.log.lines().iter().any(|l| l.contains("correction du texte d'origine: faite (sélection : 6 signes)")));
}

/// Les blancs de bord de la sélection restent dehors (une sélection au double-clic prend souvent l'espace qui suit).
#[test]
fn commands_503_the_blanks_around_the_selection_are_kept() {
    let r = rig("bonjour", "Bonjour.");
    r.paster.set_origin(Some(text_edit()));
    r.paster.set_selected(FakeSelected::Text("cri be ".into()));
    assert_eq!(r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe"), Ok(()));
    assert_eq!(r.paster.pasted(), vec![("Scriibe ".to_string(), true)]);
}

/// La personne a changé la sélection, cliqué ailleurs dans l'appli ou tapé entre-temps : rien n'est collé, la raison est dite.
#[test]
fn commands_504_a_changed_selection_is_never_overwritten() {
    let r = correction_rig();
    r.paster.set_selected(FakeSelected::Text("autre chose".into()));
    let out = r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe");
    assert_eq!(out, Err("la sélection a changé"));
    assert!(r.paster.pasted().is_empty(), "rien n'est collé");
    assert!(r.indicator.states().contains(&message("Texte d'origine non corrigé — la sélection a changé")), "{:?}", r.indicator.states());

    r.paster.set_selected(FakeSelected::NoSelection);
    assert_eq!(r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe"), Err("la sélection n'est plus là"));
    r.paster.set_selected(FakeSelected::Unreadable(Unreadable::Failed));
    assert_eq!(r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe"), Err("sélection illisible"));
    assert!(r.paster.pasted().is_empty());
}

/// L'appli d'origine est fermée, ou refuse le premier plan : la sélection n'est même pas lue.
#[test]
fn commands_505_without_focus_back_nothing_is_read_or_pasted() {
    let r = correction_rig();
    r.paster.set_focus_error(Some("l'application d'origine n'a pas pu revenir au premier plan"));
    let out = r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe");
    assert_eq!(out, Err("retour à l'application d'origine impossible"));
    assert_eq!(r.paster.selected_reads(), 0);
    assert!(r.paster.pasted().is_empty());
}

/// Essai 0.18.0 (Windows) : l'appli d'origine a repris le premier plan puis l'a reperdu avant le collage : rien n'est collé, et la
/// correction n'est pas annoncée « faite ».
#[test]
fn commands_509_origin_lost_before_the_paste_pastes_nothing() {
    let r = correction_rig();
    r.paster.set_origin_lost(true);
    let out = r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe");
    assert_eq!(out, Err("l'application d'origine n'est plus au premier plan"));
    assert!(r.paster.pasted().is_empty(), "rien n'est collé");
    assert!(!r.indicator.states().contains(&IndicatorState::Done), "{:?}", r.indicator.states());
}

/// Pendant une dictée, ou avec un mot vide ou sur plusieurs lignes : refus avant tout changement de fenêtre.
#[test]
fn commands_506_no_correction_during_a_dictation_or_with_nothing_to_write() {
    let r = correction_rig();
    r.key_down();
    assert_eq!(r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe"), Err("une dictée est en cours"));
    r.key_up();
    for bad in ["", "   ", "deux\nlignes"] {
        let r = correction_rig();
        assert_eq!(r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), bad), Err("rien à écrire à la place du mot"));
        assert!(r.paster.focused().is_empty() && r.paster.pasted().is_empty());
    }
}

/// Collage impossible : le mot reste dans le presse-papiers (comme une dictée), la raison est dite.
#[test]
fn commands_507_a_paste_that_fails_is_reported() {
    let r = correction_rig();
    r.paster.set_outcome(PasteOutcome::CopiedOnly("autorisation refusée".into()));
    let out = r.controller.correct_origin(&text_edit(), &SelectedText::new("cri be"), "Scriibe");
    assert_eq!(out, Err("le collage a échoué, le mot corrigé est dans le presse-papiers"));
    assert!(r.world.log.lines().iter().any(|l| l.contains("copiée seulement")));
}

/// Aucune trace : ni la sélection ni le mot écrit dans le journal ou les messages de la pastille (le collage les contient forcément).
#[test]
fn commands_508_the_selection_and_the_written_word_leave_no_trace() {
    let r = rig("bonjour", "Bonjour.");
    r.paster.set_origin(Some(text_edit()));
    r.paster.set_selected(FakeSelected::Text(SECRET.into()));
    let original = SelectedText::new(SECRET);
    assert_eq!(r.controller.correct_origin(&text_edit(), &original, "ÉCRIT-456"), Ok(()));
    r.paster.set_selected(FakeSelected::Text("autre".into()));
    assert!(r.controller.correct_origin(&text_edit(), &original, "ÉCRIT-456").is_err());
    let log = r.world.log.lines().join("\n");
    let shown = format!("{:?}", r.indicator.states());
    for secret in ["SECRET-123", "ÉCRIT-456"] {
        assert!(!log.contains(secret) && !shown.contains(secret), "{secret} dans la trace");
    }
    assert!(r.dictations().is_empty());
}

/// espagnol-023 : en `es`, aucune retouche de typographie après le modèle (pas d'espace insécable avant « ? » ni « h »).
#[test]
fn espagnol_023_no_french_typography_in_spanish() {
    let settings = AppSettings { language: scriibe_core::settings::DictationLanguage::ES, ..local_settings() };
    let r = rig_with(settings, "eh vienes a las diez de la mañana", "¿Vienes a las 10:00 de la mañana?", true);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "¿Vienes a las 10:00 de la mañana? ");
    // Le modèle a reçu la consigne espagnole.
    let sent = r.cleanup_requests();
    assert!(sent[0]["messages"][0]["content"].as_str().unwrap().starts_with("Eres un corrector"));
}

/// espagnol-024 : en `es`, « tiret » n'ouvre pas une liste (les listes dictées sont françaises).
#[test]
fn espagnol_024_french_lists_are_off_in_spanish() {
    let settings = AppSettings { language: scriibe_core::settings::DictationLanguage::ES, ..local_settings() };
    let r = rig_with(settings, "tiret du lait et du pain", "Tiret du lait y del pan.", true);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Tiret du lait y del pan. ");
}

// MARK: Hors ligne strict (chantier menu et hors ligne, tâche 3 ; D4 à D6)

const WHISPER_REPLY: &str = r#"{"text": " bonjour tout le monde on commence"}"#;

fn strict_whisper_openrouter() -> AppSettings {
    AppSettings {
        transcription_engine: TranscriptionEngine::Whisper,
        cleanup_engine: CleanupEngine::OpenRouter,
        strict_offline: true,
        ..local_settings()
    }
}

/// Les adresses demandées qui ne sont pas cet ordinateur.
fn went_online(r: &Rig) -> Vec<String> {
    r.world
        .requests()
        .iter()
        .map(|q| q.url.clone())
        .filter(|u| !(u.starts_with("http://127.0.0.1") || u.starts_with("http://localhost")))
        .collect()
}

#[test]
fn strict_offline_deepgram_dictation_is_refused_at_the_press_and_sends_nothing() {
    let r = rig_with(AppSettings { strict_offline: true, ..local_settings() }, "bonjour tout le monde", "Bonjour tout le monde.", true);
    r.key_down();
    assert!(!r.controller.is_recording(), "le micro ne s'ouvre pas");
    assert!(r.recorder.starts().is_empty());
    assert_eq!(r.indicator.last(), Some(message(scriibe_core::offline::DEEPGRAM)));
    r.key_up();
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    assert!(r.world.requests().is_empty(), "aucune requête : {:?}", r.world.requests());
    assert!(r.world.spawns().is_empty(), "pas de repli silencieux sur Whisper");
}

#[test]
fn strict_offline_deepgram_preload_and_warm_up_send_nothing() {
    let r = rig_with(AppSettings { strict_offline: true, ..local_settings() }, "x", "x", true);
    r.controller.preload();
    r.executor.run_all("");
    assert_eq!(r.transcription_requests(), 0);
    assert!(went_online(&r).is_empty(), "rien ne sort de l'ordinateur : {:?}", went_online(&r));
    assert!(r.world.requests().iter().all(|q| !q.url.contains("deepgram")), "{:?}", r.world.requests());
}

#[test]
fn strict_offline_openrouter_dictation_is_refused_and_nothing_is_pasted() {
    let r = rig_with(strict_whisper_openrouter(), "bonjour tout le monde on commence", "Bonjour tout le monde, on commence.", true);
    r.world.route_fixed("/inference", 200, WHISPER_REPLY);
    r.dictate();
    assert!(r.recorder.starts().is_empty(), "refusée dès l'appui");
    assert_eq!(r.indicator.last(), Some(message(scriibe_core::offline::OPENROUTER)));
    assert!(r.paster.pasted().is_empty(), "pas de texte brut collé faute de mise au propre");
    assert!(r.dictations().is_empty());
    assert!(r.world.requests().is_empty(), "aucune requête : {:?}", r.world.requests());
}

#[test]
fn strict_offline_openrouter_preload_sends_nothing() {
    let r = rig_with(strict_whisper_openrouter(), "x", "x", true);
    r.controller.preload();
    r.executor.run_all("");
    assert!(went_online(&r).is_empty(), "{:?}", went_online(&r));
}

#[test]
fn strict_offline_checked_during_the_take_refuses_the_dictation_at_the_release() {
    // Réglage coché pendant qu'on parle : les réglages sont relus à la fin de la prise, rien ne part et rien n'est collé.
    let settings = AppSettings { strict_offline: false, ..strict_whisper_openrouter() };
    let r = rig_with(settings, "bonjour tout le monde on commence", "Bonjour tout le monde, on commence.", true);
    r.world.route_fixed("/inference", 200, WHISPER_REPLY);
    r.key_down();
    assert!(r.controller.is_recording());
    let before = r.world.requests().len();
    r.config.change(|s| s.strict_offline = true);
    r.key_up();
    assert_eq!(r.indicator.last(), Some(message(scriibe_core::offline::OPENROUTER)));
    assert!(r.paster.pasted().is_empty() && r.dictations().is_empty());
    assert_eq!(r.world.requests().len(), before, "aucune requête après le relâchement");
}

#[test]
fn strict_offline_translation_with_an_online_engine_is_refused_even_in_literal_mode() {
    // Littéral : la mise au propre n'appelle pas le moteur, mais la traduction (Maj) l'appelle : refusée au relâchement.
    let settings = AppSettings { rewrite_mode: scriibe_core::modes::RewriteMode::Literal, ..strict_whisper_openrouter() };
    let r = rig_with(settings, "x", "x", true);
    r.world.route_fixed("/inference", 200, WHISPER_REPLY);
    r.key_down();
    assert!(r.controller.is_recording(), "en Littéral, l'appui n'appelle aucun moteur : il est permis");
    r.shift_down();
    r.key_up();
    assert_eq!(r.indicator.last(), Some(message(scriibe_core::offline::OPENROUTER)));
    assert!(r.paster.pasted().is_empty());
    assert!(went_online(&r).is_empty(), "{:?}", went_online(&r));
}

#[test]
fn strict_offline_with_local_engines_dictates_normally() {
    let settings = AppSettings {
        transcription_engine: TranscriptionEngine::Whisper,
        cleanup_engine: CleanupEngine::LmStudio,
        strict_offline: true,
        ..local_settings()
    };
    let r = rig_with(settings, "x", "Bonjour tout le monde, on commence.", true);
    r.world.route_fixed("/inference", 200, WHISPER_REPLY);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde, on commence. ");
    assert!(went_online(&r).is_empty(), "{:?}", went_online(&r));
}

#[test]
fn strict_offline_with_lm_studio_on_another_computer_is_refused_and_sends_nothing() {
    let settings = AppSettings {
        transcription_engine: TranscriptionEngine::Whisper,
        cleanup_engine: CleanupEngine::LmStudio,
        lm_studio_url: "http://192.168.1.20:1234".into(),
        strict_offline: true,
        ..local_settings()
    };
    let r = rig_with(settings, "x", "x", true);
    r.world.route_fixed("/inference", 200, WHISPER_REPLY);
    r.dictate();
    assert_eq!(r.indicator.last(), Some(message(scriibe_core::offline::LM_STUDIO_ADDRESS)));
    assert!(r.paster.pasted().is_empty());
    assert!(r.world.requests().is_empty(), "{:?}", r.world.requests());
}

#[test]
fn unchecked_strict_offline_leaves_every_engine_as_before() {
    // Option décochée : Deepgram puis LM Studio sur une autre adresse, comme avant.
    let settings = AppSettings { lm_studio_url: "http://192.168.1.20:1234".into(), ..local_settings() };
    assert!(!settings.strict_offline);
    let r = rig_with(settings, "bonjour tout le monde on commence", "Bonjour tout le monde, on commence.", true);
    r.dictate();
    assert_eq!(r.paster.pasted()[0].0, "Bonjour tout le monde, on commence. ");
    assert_eq!(r.transcription_requests(), 1);
}

/// Constat A3 du 14/12/2026 (essai réel du 07/12) : un signe **dicté** (« virgule », « point de suspension ») écrit par les règles
/// est retiré par le modèle de mise au propre, et rien ne le remet (le contrôle mot à mot ne voit que les mots). Voulu : le signe
/// dicté revient après le modèle (tâche 3 du chantier fidélité : `restore_dictated_signs`).
#[test]
fn a3_a_dictated_sign_removed_by_the_model_comes_back() {
    for (heard, model, kept) in [
        ("Bonjour virgule Marc virgule comment vas-tu point d'interrogation", "Bonjour Marc, comment vas-tu ?", "Bonjour, Marc,"),
        ("Et puis point de suspension on verra bien", "Et puis, on verra bien.", "Et puis…"),
    ] {
        let r = rig(heard, model);
        r.dictate();
        let pasted = r.paster.pasted()[0].0.clone();
        assert!(pasted.starts_with(kept), "« {kept} » attendu en tête : {pasted}");
    }
}

/// A3, garde-fou : une virgule posée par Whisper (non dictée) que le modèle retire n'est jamais remise.
#[test]
fn a3_a_comma_written_by_whisper_and_removed_by_the_model_stays_removed() {
    let r = rig("Bonjour, Marc, on commence", "Bonjour Marc, on commence.");
    r.dictate();
    let pasted = r.paster.pasted()[0].0.clone();
    assert!(pasted.starts_with("Bonjour Marc, on commence"), "{pasted}");
}

// ---- Historique des commandes vocales (tâche 4 du chantier C2, décision du 14/12/2026) ----

/// Réglages de commande avec « Garder le texte des commandes vocales » coché.
fn keep_commands() -> AppSettings {
    AppSettings { keep_command_text: true, ..command_settings() }
}

/// Case décochée (par défaut) : l'entrée d'une commande réussie ne garde que l'identifiant ; aucune phrase, même celle d'une recherche.
#[test]
fn voice_commands_4_12_unticked_keeps_no_phrase() {
    let r = command_rig("Mets en gras");
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].raw_text.is_empty() && entries[0].final_text.is_empty(), "{entries:?}");
    // Une commande non reconnue ne laisse rien du tout, ni phrase ni entrée.
    let r = command_rig("SECRET-123 mot de passe");
    r.dictate_under_key();
    assert!(r.history.items().is_empty(), "{:?}", r.history.items());
}

/// Case cochée : une commande refusée ou non reconnue laisse une entrée « échec » avec ce que Whisper a entendu (même format).
#[test]
fn voice_commands_4_13_refused_or_unrecognised_commands_are_recorded_when_ticked() {
    // Phrase proche d'une commande, non reconnue.
    let r = rig_with(keep_commands(), "Mets en grasse", "ne doit pas servir", true);
    r.dictate_under_key();
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1, "{:?}", r.history.items());
    let entry = &entries[0];
    assert_eq!(entry.raw_text, "Mets en grasse");
    assert_eq!(entry.command.as_ref().map(|c| (c.id.as_str(), c.ok)), Some(("non_reconnue", false)));
    assert_eq!((entry.words, entry.duration, entry.corrections), (0, 0.0, 0));
    assert!(r.dictations().is_empty() && r.paster.pasted().is_empty());
    assert!(r.indicator.states().contains(&message("Commande non reconnue")), "{:?}", r.indicator.states());
    // Phrase libre sans sélection : « Commande inconnue ».
    let r = rig_with(keep_commands(), "nouveau mal réunion de lundi", "ne doit pas servir", true);
    r.dictate_under_key();
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1, "{:?}", r.history.items());
    assert_eq!(entries[0].raw_text, "nouveau mal réunion de lundi");
    assert_eq!(entries[0].command.as_ref().map(|c| (c.id.as_str(), c.ok)), Some(("inconnue", false)));
    assert!(r.indicator.states().contains(&message("Commande inconnue")), "{:?}", r.indicator.states());
}

/// Une commande réussie laisse une entrée : la phrase entendue, l'identifiant reconnu, « réussie ». Distincte d'une dictée.
#[test]
fn voice_commands_4_01_a_successful_command_leaves_its_own_history_entry() {
    let r = rig_with(keep_commands(), "Mets en gras", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate_under_key();
    assert!(r.dictations().is_empty(), "ce n'est pas une dictée");
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1, "{:?}", r.history.items());
    let entry = &entries[0];
    assert_eq!(entry.raw_text, "Mets en gras", "la phrase entendue (case « Garder le texte des commandes vocales » cochée)");
    let command = entry.command.as_ref().unwrap();
    assert!(command.ok && command.id.starts_with("format."), "{command:?}");
    assert_eq!((entry.words, entry.duration, entry.corrections), (0, 0.0, 0), "rien qui entre dans les statistiques");
}

/// Sans la touche de commande, la phrase d'une commande reconnue et faite est notée de la même façon.
#[test]
fn voice_commands_4_02_a_command_said_without_the_key_is_recorded_too() {
    let r = rig_with(AppSettings { keep_command_text: true, ..local_settings() }, "Ajoute au Dictionnaire !", "ne doit pas servir", true);
    r.paster.set_selected(FakeSelected::Text("cri be".into()));
    r.dictate();
    assert!(r.dictations().is_empty());
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].command.as_ref().unwrap().id, "dictionnaire.ajouter");
    assert_eq!(entries[0].raw_text, "Ajoute au Dictionnaire !");
}

/// Une commande reconnue qui ne peut pas se faire (ici : pas de sélection) est notée « échec ».
#[test]
fn voice_commands_4_03_a_failed_command_is_recorded_as_failed() {
    let r = command_rig("Mets en gras");
    r.dictate_under_key();
    let entries = r.command_entries();
    assert_eq!(entries.len(), 1, "{:?}", r.history.items());
    assert!(!entries[0].command.as_ref().unwrap().ok);
    assert!(r.indicator.states().contains(&message("Aucune sélection")));
}

/// Jamais le texte sélectionné ni le résultat de la commande dans l'historique, ni dans le journal.
#[test]
fn voice_commands_4_04_the_selection_and_the_result_are_never_stored() {
    for under_key in [true, false] {
        let r = if under_key {
            command_rig("Entre parenthèses")
        } else {
            rig_with(local_settings(), "Entre parenthèses", "ne doit pas servir", true)
        };
        r.paster.set_selected(FakeSelected::Text("SECRET-456".into()));
        if under_key {
            r.dictate_under_key();
        } else {
            r.dictate();
        }
        assert_eq!(r.paster.pasted().len(), 1, "la commande a bien collé le résultat");
        assert_eq!(r.command_entries().len(), 1);
        let stored = format!("{:?}", r.history.items());
        assert!(!stored.contains("SECRET-456") && !stored.contains("(SECRET"), "{stored}");
        assert!(!r.world.log.lines().join("\n").contains("SECRET-456"));
    }
}

/// Une phrase qui n'est pas une commande reste une dictée : aucune entrée de commande.
#[test]
fn voice_commands_4_05_a_plain_dictation_leaves_no_command_entry() {
    let r = rig("bonjour tout le monde", "Bonjour tout le monde.");
    r.dictate();
    assert_eq!(r.dictations().len(), 1);
    assert!(r.command_entries().is_empty());
    assert!(r.dictations()[0].command.is_none());
}

// MARK: Changement de moteur de transcription (C10, tâche 6)

fn whisper_rig(inline: bool) -> Rig {
    let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..local_settings() };
    let r = rig_with(settings, "bonjour tout le monde", "Bonjour tout le monde.", inline);
    r.world.route_fixed("/inference", 200, r#"{"text": " bonjour tout le monde"}"#);
    r
}

/// Une dictée garde le moteur qui l'a transcrite (champ facultatif `transcriber` de l'historique).
#[test]
fn a_dictation_records_the_engine_that_transcribed_it() {
    let r = whisper_rig(true);
    r.dictate();
    assert_eq!(r.history.items()[0].transcriber.as_deref(), Some("whisper"));
}

/// Changer de moteur au repos arrête l'ancien moteur local tout de suite.
#[test]
fn switching_engine_at_rest_stops_the_old_local_engine() {
    let r = whisper_rig(true);
    r.dictate();
    assert_eq!(r.world.live_processes(), 1, "whisper-server reste lancé après la dictée");
    r.config.change(|s| s.transcription_engine = TranscriptionEngine::Deepgram);
    r.controller.release_unused_engines();
    assert_eq!(r.world.live_processes(), 0, "l'ancien moteur local est arrêté");
}

/// Sans changement de moteur, rien n'est arrêté.
#[test]
fn releasing_unused_engines_keeps_the_chosen_one() {
    let r = whisper_rig(true);
    r.dictate();
    r.controller.release_unused_engines();
    assert_eq!(r.world.live_processes(), 1);
}

/// Changer de moteur pendant une dictée : rien n'est arrêté, la dictée finit avec l'ancien moteur, qui s'arrête à la fin.
#[test]
fn switching_engine_during_a_dictation_waits_for_it_to_finish() {
    let r = whisper_rig(false);
    r.dictate();
    r.executor.run_all("");
    assert_eq!(r.world.live_processes(), 1);
    assert_eq!(r.paster.pasted().len(), 1);

    r.dictate();
    assert!(r.controller.is_busy());
    r.config.change(|s| s.transcription_engine = TranscriptionEngine::Deepgram);
    r.controller.release_unused_engines();
    assert_eq!(r.world.live_processes(), 1, "pendant la dictée, l'ancien moteur n'est pas arrêté");

    r.executor.run_all("");
    assert_eq!(r.paster.pasted().len(), 2, "la dictée a fini avec l'ancien moteur");
    let engines: Vec<_> = r.history.items().iter().map(|d| d.transcriber.clone()).collect();
    assert_eq!(engines, vec![Some("whisper".to_string()); 2], "les deux dictées portent l'ancien moteur");
    assert_eq!(r.world.live_processes(), 0, "arrêté à la fin de la dictée");
}
