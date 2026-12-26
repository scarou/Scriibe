//! Moteurs gérés à la mise à jour (lot 3, tâche 15) : essai par cycle de vie, étape avant l'échange, retour automatique ; dans un monde
//! simulé (processus, réseau et horloge faux) et des dossiers temporaires.

use scriibe_engines::engine_update::{self, Io, Prepared};
use scriibe_engines::fs::{FileSystem, CURRENT_ENGINES_FILE};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::managed::{self, Binary, EngineFile, Lifecycle, ManagedEngine, Origin};
use scriibe_engines::rollback::{self, Watch};
use scriibe_engines::runtime::{Log, MemoryLog, RunOutput};
use scriibe_engines::server::{Runtime, StartReport};
use scriibe_engines::testing::{FakeWorld, Script};
use scriibe_engines::trial::{self, Candidate, Step, TrialError, RESERVE_LLAMA_PORT, RESERVE_WHISPER_PORT};
use scriibe_engines::whisper::WhisperLauncher;
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

struct FakeFs(Vec<PathBuf>);

impl FileSystem for FakeFs {
    fn exists(&self, path: &Path) -> bool {
        self.0.iter().any(|f| f == path)
    }
    fn list_dir(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
    fn walk(&self, _: &Path) -> Vec<PathBuf> {
        Vec::new()
    }
}

const MODEL: &str = "/m/modele.gguf";
const WHISPER_MODEL: &str = "/m/ggml-base.bin";

fn help_with(options: &[&str]) -> impl Fn(&Path, &[String], &[u8]) -> (RunOutput, Duration) + Send + 'static {
    let text = options.join("\n");
    move |_, _, _| (RunOutput { code: Some(0), output: text.clone().into_bytes(), timed_out: false }, Duration::from_millis(200))
}

fn binary(path: &str) -> Arc<Binary> {
    Binary::new(Some((PathBuf::from(path), Origin::Managed)))
}

fn whisper_trial_launcher(program: &str) -> WhisperLauncher {
    WhisperLauncher::with_binary(Arc::new(FakeFs(vec![PathBuf::from(WHISPER_MODEL)])), RESERVE_WHISPER_PORT, binary(program))
}

fn llama_launcher(port: u16, program: &str, models: &[&str]) -> LlamaLauncher {
    let fs = Arc::new(FakeFs(models.iter().map(PathBuf::from).collect()));
    LlamaLauncher::with_binary(fs, port, None, binary(program))
}

fn options(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_server_engine_passes_its_trial_on_the_reserve_port_and_is_stopped_after() {
    let world = FakeWorld::new();
    world.set_runner(help_with(&["-m", "--port", "-ac"]));
    world.route_fixed("/inference", 200, r#"{"text": ""}"#);
    let result = trial::server_trial(
        &world.runtime(),
        whisper_trial_launcher("/e/whisper/.essai-v2-cpu/whisper-server"),
        WHISPER_MODEL,
        &options(&["-m", "-ac"]),
        trial::whisper_request,
    );
    assert_eq!(result, Ok(()));
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 1);
    assert!(spawns[0].args.windows(2).any(|w| w[0] == "--port" && w[1] == RESERVE_WHISPER_PORT.to_string()), "port de réserve");
    assert!(spawns[0].args.windows(2).any(|w| w[0] == "-m" && w[1] == WHISPER_MODEL), "le modèle configuré");
    assert_eq!(world.live_processes(), 0, "serveur d'essai arrêté");
}

#[test]
fn a_trial_never_runs_a_managed_program_whose_folder_fails_the_mark_not_even_for_help() {
    // Relecture C3 (M1, M2) : le retour (manuel ou automatique) essaie un dossier précédent ; sans marque, ou modifié, `--help` n'est pas lancé.
    let root = std::env::temp_dir().join(format!("scriibe-essai-marque-{}", std::process::id()));
    let folder = root.join("b7-cpu");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("whisper-server"), b"programme").unwrap();
    let world = FakeWorld::new();
    world.set_runner(help_with(&["-m", "-ac"]));
    let program = folder.join("whisper-server");
    let err = trial::server_trial(
        &world.runtime(),
        whisper_trial_launcher(&program.to_string_lossy()),
        WHISPER_MODEL,
        &options(&["-m", "-ac"]),
        trial::whisper_request,
    )
    .unwrap_err();
    assert!(err.reason.contains("modifié depuis son installation"), "{err}");
    assert!(world.spawns().is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn each_failed_step_of_a_server_trial_is_named() {
    // Étape 1 : une option obligatoire manque à --help ; le serveur n'est pas lancé.
    let world = FakeWorld::new();
    world.set_runner(help_with(&["-m"]));
    let err = trial::server_trial(
        &world.runtime(),
        whisper_trial_launcher("/e/w"),
        WHISPER_MODEL,
        &options(&["-m", "-ac"]),
        trial::whisper_request,
    )
    .unwrap_err();
    assert_eq!(err.step, Step::Help);
    assert!(err.reason.contains("-ac"));
    assert!(world.spawns().is_empty());

    // Étape 2 : pas de /health (le serveur s'arrête aussitôt).
    let world = FakeWorld::new();
    world.set_runner(help_with(&["--jinja"]));
    world.set_script(|_| Script { exit_with: Some(1), ..Script::default() });
    let err = trial::server_trial(
        &world.runtime(),
        llama_launcher(RESERVE_LLAMA_PORT, "/e/l", &[MODEL]),
        MODEL,
        &options(&["--jinja"]),
        trial::llama_request,
    )
    .unwrap_err();
    assert_eq!(err.step, Step::Start);

    // Étape 3 : la requête courte répond vide.
    let world = FakeWorld::new();
    world.set_runner(help_with(&["--jinja"]));
    world.route_fixed("/v1/chat/completions", 200, r#"{"choices": [{"message": {"content": "  "}}]}"#);
    let err = trial::server_trial(
        &world.runtime(),
        llama_launcher(RESERVE_LLAMA_PORT, "/e/l", &[MODEL]),
        MODEL,
        &options(&["--jinja"]),
        trial::llama_request,
    )
    .unwrap_err();
    assert_eq!(err.step, Step::Request);
    assert_eq!(world.live_processes(), 0, "serveur d'essai arrêté même après un échec");
}

/// Essai Windows C7 (08/12) : sur une installation neuve, aucun modèle ; l'essai s'arrête aux options au lieu de refuser le moteur
/// (« Modèle de transcription absent »). Une option manquante reste un échec, et le serveur n'est jamais lancé.
#[test]
fn without_any_model_the_trial_stops_at_the_options_and_accepts_the_engine() {
    for model in ["", WHISPER_MODEL] {
        let world = FakeWorld::new();
        world.set_runner(help_with(&["-m", "-ac"]));
        let launcher = WhisperLauncher::with_binary(Arc::new(FakeFs(Vec::new())), RESERVE_WHISPER_PORT, binary("/e/w"));
        let result = trial::server_trial(&world.runtime(), launcher, model, &options(&["-m", "-ac"]), trial::whisper_request);
        assert_eq!(result, Ok(()), "modèle « {model} »");
        assert!(world.spawns().is_empty(), "pas de serveur lancé sans modèle");
        assert!(world.log.lines().join("\n").contains("essai réduit"), "le journal le dit");
    }
    let world = FakeWorld::new();
    world.set_runner(help_with(&["--jinja"]));
    let err = trial::server_trial(
        &world.runtime(),
        llama_launcher(RESERVE_LLAMA_PORT, "/e/l", &[]),
        "",
        &options(&["--jinja", "-fa"]),
        trial::llama_request,
    )
    .unwrap_err();
    assert_eq!(err.step, Step::Help, "une option manquante reste un échec, modèle ou pas");
}

fn run_returns(
    code: Option<i32>,
    output: &str,
    takes: Duration,
) -> impl Fn(&Path, &[String], &[u8]) -> (RunOutput, Duration) + Send + 'static {
    let output = output.to_string();
    move |_, _, input| {
        assert!(input.starts_with(b"RIFF"), "le WAV embarqué arrive sur l'entrée");
        (RunOutput { code, output: output.clone().into_bytes(), timed_out: false }, takes)
    }
}

fn try_fake(world: &Arc<FakeWorld>, lifecycle: Lifecycle) -> Result<(), TrialError> {
    let program = PathBuf::from("/e/factice/v1-cpu/moteur");
    let candidate: Candidate<WhisperLauncher> = match lifecycle {
        Lifecycle::PerCall => Candidate::PerCall { program, args: vec!["-".into()] },
        Lifecycle::Helper => Candidate::Helper { program, args: Vec::new() },
        Lifecycle::Server => unreachable!(),
    };
    assert_eq!(candidate.lifecycle(), lifecycle);
    trial::try_candidate(&world.runtime(), candidate)
}

#[test]
fn a_fake_per_call_engine_is_tried_on_the_embedded_wav() {
    let world = FakeWorld::new();
    world.set_runner(run_returns(Some(0), "bonjour\n", Duration::from_secs(2)));
    assert_eq!(try_fake(&world, Lifecycle::PerCall), Ok(()));
    for (code, text, takes, why) in [
        (Some(1), "bonjour", Duration::from_secs(1), "code de sortie"),
        (Some(0), " \n", Duration::from_secs(1), "texte vide"),
        (Some(0), "bonjour", Duration::from_secs(31), "pas de réponse en 30 s"),
    ] {
        let world = FakeWorld::new();
        world.set_runner(run_returns(code, text, takes));
        let err = try_fake(&world, Lifecycle::PerCall).unwrap_err();
        assert_eq!(err.step, Step::Request);
        assert!(err.reason.contains(why), "{err}");
    }
}

#[test]
fn a_fake_helper_engine_must_answer_valid_json_in_time() {
    let world = FakeWorld::new();
    world.set_runner(run_returns(Some(0), "\n{\"text\": \"bonjour\"}\n", Duration::from_secs(3)));
    assert_eq!(try_fake(&world, Lifecycle::Helper), Ok(()));
    for (text, takes) in [("bonjour", Duration::from_secs(1)), ("{\"text\": \"b\"}", Duration::from_secs(40))] {
        let world = FakeWorld::new();
        world.set_runner(run_returns(Some(0), text, takes));
        assert_eq!(try_fake(&world, Lifecycle::Helper).unwrap_err().step, Step::Request);
    }
}

// --- Étape de la mise à jour : préparer, basculer, annuler ---

const ZIP: &[u8] = b"zip du moteur";

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-t15-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn llama_entry(version: &str) -> ManagedEngine {
    let sha256: [u8; 32] = Sha256::digest(ZIP).into();
    let file = EngineFile { name: "llama.zip".into(), size: ZIP.len() as u64, sha256, root: None, required_options: options(&["--jinja"]) };
    ManagedEngine::new("llama", Lifecycle::Server, version, vec![("linux-x64".into(), "cpu".into(), file)])
}

struct Calls {
    fetched: RefCell<u32>,
    extracted: RefCell<u32>,
    stopped: RefCell<Vec<String>>,
    tried: RefCell<Vec<PathBuf>>,
}

fn calls() -> Calls {
    Calls { fetched: RefCell::new(0), extracted: RefCell::new(0), stopped: RefCell::new(Vec::new()), tried: RefCell::new(Vec::new()) }
}

fn prepare_with(
    engines: &Path,
    entry: &ManagedEngine,
    calls: &Calls,
    fetch: Result<Vec<u8>, String>,
    trial: Result<(), TrialError>,
    log: &MemoryLog,
) -> Result<Option<Prepared>, String> {
    let fetch_fn = |_: &EngineFile| {
        *calls.fetched.borrow_mut() += 1;
        fetch.clone()
    };
    let extract_fn = |_: &[u8], dest: &Path, _: Option<&str>| {
        *calls.extracted.borrow_mut() += 1;
        std::fs::write(dest.join("llama-server"), b"programme").map_err(|e| e.to_string())
    };
    let stop_fn = |id: &str| -> Result<(), String> {
        calls.stopped.borrow_mut().push(id.to_string());
        Ok(())
    };
    let trial_fn = |_: &str, program: &Path, _: &EngineFile| {
        assert_eq!(calls.stopped.borrow().len(), 1, "le moteur en service est arrêté avant l'essai");
        calls.tried.borrow_mut().push(program.to_path_buf());
        trial.clone()
    };
    let io = Io { fetch: &fetch_fn, extract: &extract_fn, stop_running: &stop_fn, trial: &trial_fn, log };
    engine_update::prepare(engines, entry, "linux-x64", "cpu", "llama-server", "0.16.0", &io)
}

fn actuels(engines: &Path) -> Option<String> {
    std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok()
}

#[test]
fn an_engine_that_passes_is_kept_in_its_folder_and_switched_only_by_the_switch() {
    let engines = temp("ok");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let before = actuels(&engines);
    let (c, log) = (calls(), MemoryLog::default());
    let prepared = prepare_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), &log).unwrap().unwrap();
    assert_eq!(prepared, Prepared { id: "llama".into(), folder: "b2-cpu".into(), previous: Some("b1-cpu".into()) });
    assert!(c.tried.borrow()[0].to_string_lossy().contains(".essai-b2-cpu"), "essayé dans le dossier d'essai");
    assert!(engines.join("llama/b2-cpu/llama-server").exists());
    assert!(!engines.join("llama/.essai-b2-cpu").exists());
    assert_eq!(actuels(&engines), before, "rien de basculé avant l'échange");

    let undo = engine_update::switch(&engines, std::slice::from_ref(&prepared)).unwrap();
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"));
    assert_eq!(rollback::read_state(&engines, "llama").previous.as_deref(), Some("b1-cpu"));
    // L'échange de l'application a échoué : la bascule est annulée.
    engine_update::undo(&engines, undo);
    assert_eq!(actuels(&engines), before);
    assert_eq!(rollback::read_state(&engines, "llama").previous, None, "état du retour remis aussi");

    // Déjà en service : rien à faire, rien de téléchargé.
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    let c = calls();
    assert_eq!(prepare_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), &log), Ok(None));
    assert_eq!(*c.fetched.borrow(), 0);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn each_failure_leaves_nothing_switched_and_no_trial_folder() {
    let engines = temp("echecs");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let before = actuels(&engines);
    let log = MemoryLog::default();
    let help = TrialError { step: Step::Help, reason: "options absentes de --help : --jinja".into() };
    type Case = (Result<Vec<u8>, String>, Result<(), TrialError>, &'static str);
    let cases: [Case; 4] = [
        (Err("réseau injoignable".into()), Ok(()), "réseau injoignable"),
        (Ok(b"zip modifie!!".to_vec()), Ok(()), "SHA-256"),
        (Ok(b"court".to_vec()), Ok(()), "taille"),
        (Ok(ZIP.to_vec()), Err(help), "options (--help)"),
    ];
    for (fetch, trial, why) in cases {
        let c = calls();
        let err = prepare_with(&engines, &llama_entry("b2"), &c, fetch, trial, &log).unwrap_err();
        assert!(err.contains(why), "{err}");
        assert_eq!(actuels(&engines), before, "{why} : rien de basculé");
        assert!(!engines.join("llama/b2-cpu").exists() && !engines.join("llama/.essai-b2-cpu").exists(), "{why} : dossier supprimé");
        if why != "options (--help)" {
            assert_eq!(*c.extracted.borrow(), 0, "{why} : rien de décompressé ni d'essayé");
            assert!(c.tried.borrow().is_empty());
        }
    }
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_version_left_by_a_return_is_not_tried_again_under_the_same_scriibe() {
    let engines = temp("refus");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let state = rollback::EngineState { refused: vec![("b2-cpu".into(), "0.16.0".into())], ..Default::default() };
    rollback::write_state(&engines, "llama", &state).unwrap();
    let (c, log) = (calls(), MemoryLog::default());
    assert_eq!(prepare_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), &log), Ok(None));
    assert_eq!(*c.fetched.borrow(), 0);
    let _ = std::fs::remove_dir_all(engines);
}

// --- Retour automatique ---

struct Setup {
    engines: PathBuf,
    world: Arc<FakeWorld>,
    watch: Arc<Watch>,
    server: scriibe_engines::server::EngineServer<LlamaLauncher>,
}

/// b2 en service (tout démarrage sur le port normal échoue), b1 gardé comme précédent ; `previous_passes` : b1 passe l'essai.
fn setup(name: &str, previous_passes: bool, models: &[&str]) -> Setup {
    let engines = temp(name);
    for folder in ["b1-cpu", "b2-cpu"] {
        std::fs::create_dir_all(engines.join("llama").join(folder)).unwrap();
        std::fs::write(engines.join("llama").join(folder).join("llama-server"), b"programme").unwrap();
        // Un dossier versionné sans marque est refusé (relecture C3) : on pose celle qu'écrit l'installation.
        let zip = managed::EngineFile { name: "x.zip".into(), size: 1, sha256: [0; 32], root: None, required_options: vec![] };
        scriibe_engines::engine_update::mark_verified(&engines.join("llama").join(folder), "llama-server", &zip).unwrap();
    }
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    rollback::record_switch(&engines, "llama", Some("b1-cpu")).unwrap();
    let world = FakeWorld::new();
    world.set_script(|args| {
        let normal = args.windows(2).any(|w| w[0] == "--port" && w[1] == llama::PORT.to_string());
        Script { exit_with: normal.then_some(1), ..Script::default() }
    });
    world.set_runner(help_with(&["--jinja"]));
    world.route_fixed("/v1/chat/completions", 200, r#"{"choices": [{"message": {"content": "oui"}}]}"#);
    let current = engines.join("llama/b2-cpu/llama-server");
    let shared = Binary::new(Some((current, Origin::Managed)));
    let fs = Arc::new(FakeFs(models.iter().map(PathBuf::from).collect()));
    let rt: Runtime = world.runtime();
    let trial_rt = rt.clone();
    let trial_fs = fs.clone();
    let trial: rollback::TrialFn = Box::new(move |program: &Path| {
        if !previous_passes {
            return Err(TrialError { step: Step::Start, reason: "ne démarre pas".into() });
        }
        let launcher = LlamaLauncher::with_binary(trial_fs.clone(), RESERVE_LLAMA_PORT, None, binary(&program.to_string_lossy()));
        trial::server_trial(&trial_rt, launcher, MODEL, &options(&["--jinja"]), trial::llama_request)
    });
    let watch = Watch::new(
        engines.clone(),
        "llama",
        "llama.cpp",
        "llama-server",
        "0.16.0",
        shared.clone(),
        trial,
        world.log.clone() as Arc<dyn Log>,
    );
    let server = llama::new_server(LlamaLauncher::with_binary(fs, llama::PORT, None, shared), rt);
    let hook_watch = watch.clone();
    server.set_start_hook(Arc::new(move |report| hook_watch.report(report)));
    Setup { engines, world, watch, server }
}

fn current(s: &Setup) -> Option<String> {
    managed::current_folder(actuels(&s.engines).as_deref(), "llama")
}

fn returns(s: &Setup) -> usize {
    s.world.log.lines().iter().filter(|l| l.contains("n'a pas démarré, retour à")).count()
}

#[test]
fn two_engine_failures_return_once_to_the_previous_version() {
    let s = setup("retour", true, &[MODEL]);
    assert!(s.server.ensure_running(MODEL).is_err());
    assert_eq!(current(&s).as_deref(), Some("b2-cpu"), "un échec : pas encore de retour");
    assert!(s.server.ensure_running(MODEL).is_err());
    assert_eq!(current(&s).as_deref(), Some("b1-cpu"), "deuxième échec propre : retour");
    assert_eq!(s.server.launcher().shared_binary().path(), Some(s.engines.join("llama/b1-cpu/llama-server")));
    assert_eq!(s.watch.notice.lock().unwrap().as_deref(), Some("llama.cpp b2 n'a pas démarré, retour à b1"));
    assert!(rollback::read_state(&s.engines, "llama").is_refused("b2-cpu", "0.16.0"));
    // Le rétabli échoue à son tour (même script) : pas de second retour.
    for _ in 0..3 {
        assert!(s.server.ensure_running(MODEL).is_err());
    }
    assert_eq!(returns(&s), 1, "un seul retour");
    assert_eq!(current(&s).as_deref(), Some("b1-cpu"));
    let _ = std::fs::remove_dir_all(&s.engines);
}

#[test]
fn no_return_when_the_model_is_missing_the_port_is_taken_or_the_previous_version_fails() {
    // Modèle absent : la vraie cause, aucun compte.
    let s = setup("modele", true, &[]);
    for _ in 0..3 {
        assert!(s.server.ensure_running(MODEL).is_err());
    }
    assert_eq!((current(&s).as_deref(), returns(&s)), (Some("b2-cpu"), 0));
    assert!(s.world.log.lines().iter().any(|l| l.contains("démarrage raté (modèle absent)")));
    let _ = std::fs::remove_dir_all(&s.engines);

    // Port tenu par un autre programme (jamais libéré).
    let s = setup("port", true, &[MODEL]);
    s.world.occupy_port(llama::PORT);
    for _ in 0..3 {
        assert!(s.server.ensure_running(MODEL).is_err());
    }
    assert_eq!((current(&s).as_deref(), returns(&s)), (Some("b2-cpu"), 0));
    assert!(s.world.log.lines().iter().any(|l| l.contains("port occupé au moment du démarrage")));
    let _ = std::fs::remove_dir_all(&s.engines);

    // La version précédente ne passe pas l'essai.
    let s = setup("precedente", false, &[MODEL]);
    assert!(s.server.ensure_running(MODEL).is_err());
    assert!(s.server.ensure_running(MODEL).is_err());
    assert_eq!((current(&s).as_deref(), returns(&s)), (Some("b2-cpu"), 0));
    assert!(s.world.log.lines().iter().any(|l| l.contains("ne passe pas l'essai")));
    let _ = std::fs::remove_dir_all(&s.engines);
}

#[test]
fn a_successful_start_reports_started() {
    let world = FakeWorld::new();
    let server = llama::new_server(llama_launcher(llama::PORT, "/e/l", &[MODEL]), world.runtime());
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = seen.clone();
    server.set_start_hook(Arc::new(move |r| sink.lock().unwrap().push(r)));
    server.ensure_running(MODEL).unwrap();
    assert_eq!(*seen.lock().unwrap(), [StartReport::Started]);
}

/// Un démarrage raté est classé d'après le port, jamais d'après un coupable supposé : écouté par un autre programme, libre, ou en cours
/// de libération (serveur précédent pas encore tout à fait arrêté), le contrôle ne distingue pas les deux premiers cas d'occupation.
/// Seul un port libre met l'échec sur le compte du moteur ; un port occupé, même un instant, ne le compte jamais.
#[test]
fn a_failed_start_is_classified_by_the_port_and_a_busy_port_is_never_the_engines_fault() {
    let started = |world: &Arc<FakeWorld>| {
        let server = llama::new_server(llama_launcher(llama::PORT, "/e/l", &[MODEL]), world.runtime());
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = seen.clone();
        server.set_start_hook(Arc::new(move |r| sink.lock().unwrap().push(r)));
        (server, seen)
    };
    let mut state = rollback::EngineState { previous: Some("b1-cpu".into()), ..Default::default() };

    // Port écouté par un autre programme : le serveur s'arrête aussitôt, port occupé, pas la faute du moteur.
    let world = FakeWorld::new();
    world.occupy_port(llama::PORT);
    let (server, seen) = started(&world);
    assert!(server.ensure_running(MODEL).is_err());
    assert_eq!(*seen.lock().unwrap(), [StartReport::PortTaken]);

    // Port libre, serveur qui s'arrête quand même : l'échec est celui du moteur.
    let world = FakeWorld::new();
    world.set_script(|_| Script { exit_with: Some(1), ..Script::default() });
    let (server, seen) = started(&world);
    assert!(server.ensure_running(MODEL).is_err());
    assert_eq!(*seen.lock().unwrap(), [StartReport::EngineFailed]);

    // Port en cours de libération : le premier essai tombe pendant l'arrêt du précédent (occupé, rien n'est compté), le suivant,
    // une fois le port libre, démarre.
    let world = FakeWorld::new();
    world.occupy_port_for(llama::PORT, Duration::from_secs(5));
    let (server, seen) = started(&world);
    assert!(server.ensure_running(MODEL).is_err());
    assert_eq!(*seen.lock().unwrap(), [StartReport::PortTaken]);
    let decision = rollback::decide(&mut state, StartReport::PortTaken);
    assert_eq!(decision, rollback::Decision::RealCause("port occupé au moment du démarrage"));
    assert_eq!(state.failures, 0, "un port occupé ne compte pas");
    assert!(!format!("{decision:?}").contains("autre programme"), "aucun coupable nommé");
    world.runtime().clock.sleep(Duration::from_secs(10));
    server.ensure_running(MODEL).unwrap();
    assert_eq!(*seen.lock().unwrap(), [StartReport::PortTaken, StartReport::Started]);
}

/// Retour de Scriibe à une version plus ancienne (« revenir à », lot 2) : l'étape des moteurs reprend son dossier gardé sans le
/// retélécharger (tâche 16) ; supprimé entre-temps, il est retéléchargé et vérifié.
#[test]
fn going_back_reuses_the_kept_engine_folder_or_downloads_it_again() {
    let engines = std::env::temp_dir().join(format!("scriibe-t16-revenir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&engines);
    std::fs::create_dir_all(engines.join("llama/b1-cpu")).unwrap();
    std::fs::write(engines.join("llama/b1-cpu/llama-server"), b"ancien").unwrap();
    // Un dossier gardé n'est repris que s'il a été vérifié à son installation (marque + programme inchangé).
    let verified = llama_entry("b1").file("linux-x64", "cpu").unwrap().clone();
    engine_update::mark_verified(&engines.join("llama/b1-cpu"), "llama-server", &verified).unwrap();
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    let (c, log) = (calls(), MemoryLog::default());
    let ready = prepare_with(&engines, &llama_entry("b1"), &c, Ok(ZIP.to_vec()), Ok(()), &log).unwrap().unwrap();
    assert_eq!((ready.folder.as_str(), ready.previous.as_deref()), ("b1-cpu", Some("b2-cpu")));
    assert_eq!(*c.fetched.borrow(), 0, "dossier gardé : pas de téléchargement");
    assert!(c.tried.borrow()[0].ends_with("llama/b1-cpu/llama-server"), "mais essayé quand même");
    std::fs::remove_dir_all(engines.join("llama/b1-cpu")).unwrap();
    let c = calls();
    assert!(prepare_with(&engines, &llama_entry("b1"), &c, Ok(ZIP.to_vec()), Ok(()), &log).unwrap().is_some());
    assert_eq!(*c.fetched.borrow(), 1, "plus là : retéléchargé et vérifié");
    // Somme fausse : refusé avant décompression.
    std::fs::remove_dir_all(engines.join("llama/b1-cpu")).unwrap();
    let c = calls();
    assert!(prepare_with(&engines, &llama_entry("b1"), &c, Ok(b"autre zip".to_vec()), Ok(()), &log).is_err());
    assert_eq!(*c.extracted.borrow(), 0);
    let _ = std::fs::remove_dir_all(engines);
}

/// D5 : après une bascule réussie, deux versions par moteur (en service et précédente), plus celle de la version de Scriibe mise de côté
/// si elle diffère ; les autres et les dossiers d'essai restés partent ; fichiers, dossiers d'un autre nom et moteur sans dossier en service
/// restent.
#[test]
fn versions_beyond_two_are_cleaned_after_a_successful_switch() {
    let engines = std::env::temp_dir().join(format!("scriibe-t16-nettoyage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&engines);
    for folder in
        ["llama/b1-cpu", "llama/b2-cpu", "llama/b3-vulkan", "llama/b3-cpu", "llama/.essai-b4-cpu", "llama/modeles", "whisper/v1-cpu"]
    {
        std::fs::create_dir_all(engines.join(folder)).unwrap();
    }
    std::fs::write(engines.join("llama/llama-server"), b"ancien rangement").unwrap();
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    // Bascule b2 → b3-vulkan (prépare l'état « précédent » et note les moteurs de la version qui s'en va).
    let before = engine_update::Undo::capture(&engines);
    let ready = Prepared { id: "llama".into(), folder: "b3-vulkan".into(), previous: Some("b2-cpu".into()) };
    engine_update::switch(&engines, &[ready]).unwrap();
    engine_update::remember(&engines, "0.16.0", &before).unwrap();
    let log = MemoryLog::default();
    let removed = engine_update::clean(&engines, &log);
    let names: Vec<String> = removed.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    for gone in ["b1-cpu", "b3-cpu", ".essai-b4-cpu"] {
        assert!(names.contains(&gone.to_string()) && !engines.join("llama").join(gone).exists(), "{gone}");
    }
    for kept in ["llama/b2-cpu", "llama/b3-vulkan", "llama/modeles", "llama/llama-server", "whisper/v1-cpu"] {
        assert!(engines.join(kept).exists(), "{kept} gardé");
    }
    assert!(log.lines().iter().any(|l| l.contains("nettoyage")));
    // whisper n'a pas de dossier en service : rien n'est sûr, son dossier reste (vérifié plus haut).
    let _ = std::fs::remove_dir_all(engines);
}

/// Relecture du lot 3, I1 : une dictée commencée pendant le téléchargement empêche d'arrêter le moteur en service : rien n'est essayé ni
/// basculé, le dossier d'essai est supprimé et l'erreur dit de réessayer.
#[test]
fn a_dictation_started_during_the_download_refuses_the_update_before_the_running_engine_is_stopped() {
    let engines = temp("busy");
    let entry = llama_entry("b2");
    let log = MemoryLog::default();
    let (tried, stopped) = (RefCell::new(0), RefCell::new(0));
    let fetch_fn = |_: &EngineFile| Ok(ZIP.to_vec());
    let extract_fn =
        |_: &[u8], dest: &Path, _: Option<&str>| std::fs::write(dest.join("llama-server"), b"programme").map_err(|e| e.to_string());
    let stop_fn = |_: &str| -> Result<(), String> {
        *stopped.borrow_mut() += 1;
        Err("dictée en cours : réessaie quand elle est finie".to_string())
    };
    let trial_fn = |_: &str, _: &Path, _: &EngineFile| {
        *tried.borrow_mut() += 1;
        Ok(())
    };
    let io = Io { fetch: &fetch_fn, extract: &extract_fn, stop_running: &stop_fn, trial: &trial_fn, log: &log };
    let err = engine_update::prepare(&engines, &entry, "linux-x64", "cpu", "llama-server", "0.16.0", &io).unwrap_err();
    assert!(err.contains("dictée en cours"), "{err}");
    assert_eq!((*stopped.borrow(), *tried.borrow()), (1, 0), "refusé avant tout essai");
    assert!(!engines.join("llama").join(".essai-b2-cpu").exists(), "dossier d'essai supprimé");
    assert!(!engines.join("llama").join("b2-cpu").exists(), "rien de rangé");
    assert_eq!(actuels(&engines), None, "rien de basculé");
    let _ = std::fs::remove_dir_all(&engines);
}

// --- Boutons d'installation (lot 4, tâche 1 ; relecture du lot 3, M2) ---

fn install_with(
    engines: &Path,
    entry: &ManagedEngine,
    calls: &Calls,
    trial: Result<(), TrialError>,
    log: &MemoryLog,
) -> Result<Option<Prepared>, String> {
    let fetch_fn = |_: &EngineFile| {
        *calls.fetched.borrow_mut() += 1;
        Ok(ZIP.to_vec())
    };
    let extract_fn = |_: &[u8], dest: &Path, _: Option<&str>| {
        *calls.extracted.borrow_mut() += 1;
        std::fs::write(dest.join("llama-server"), b"programme").map_err(|e| e.to_string())
    };
    let stop_fn = |id: &str| -> Result<(), String> {
        calls.stopped.borrow_mut().push(id.to_string());
        Ok(())
    };
    let trial_fn = |_: &str, program: &Path, _: &EngineFile| {
        calls.tried.borrow_mut().push(program.to_path_buf());
        trial.clone()
    };
    let io = Io { fetch: &fetch_fn, extract: &extract_fn, stop_running: &stop_fn, trial: &trial_fn, log };
    engine_update::install_chosen(engines, entry, "linux-x64", "cpu", "llama-server", "0.16.0", &io)
}

#[test]
fn a_button_that_passes_its_trial_switches_records_the_previous_and_cleans_old_folders() {
    let engines = temp("bouton-ok");
    for old in ["llama/b0-cpu", "llama/b1-cpu"] {
        std::fs::create_dir_all(engines.join(old)).unwrap();
    }
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let (c, log) = (calls(), MemoryLog::default());
    let ready = install_with(&engines, &llama_entry("b2"), &c, Ok(()), &log).unwrap().unwrap();
    assert_eq!((ready.folder.as_str(), ready.previous.as_deref()), ("b2-cpu", Some("b1-cpu")));
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"), "mis en service");
    assert_eq!(rollback::read_state(&engines, "llama").previous.as_deref(), Some("b1-cpu"), "record_switch : previous à jour");
    assert_eq!(c.stopped.borrow().as_slice(), ["llama"], "le moteur en service est arrêté pour l'essai");
    assert!(c.tried.borrow()[0].to_string_lossy().contains(".essai-b2-cpu"), "essayé dans le dossier d'essai, avant le rangement");
    assert!(engines.join("llama/b2-cpu/llama-server").exists() && !engines.join("llama/.essai-b2-cpu").exists());
    assert!(engines.join("llama/b1-cpu").exists(), "le précédent est gardé (retour)");
    assert!(!engines.join("llama/b0-cpu").exists(), "les dossiers plus vieux ne s'accumulent pas");
    // Même version redemandée : déjà en service, rien de téléchargé ni de changé.
    let again = calls();
    assert_eq!(install_with(&engines, &llama_entry("b2"), &again, Ok(()), &log), Ok(None));
    assert_eq!(*again.fetched.borrow(), 0);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_button_whose_trial_fails_switches_nothing_and_removes_the_trial_folder() {
    let engines = temp("bouton-essai-rate");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let state = rollback::EngineState { previous: Some("b0-cpu".into()), ..Default::default() };
    rollback::write_state(&engines, "llama", &state).unwrap();
    let (before, state_before) = (actuels(&engines), std::fs::read_to_string(engines.join(rollback::STATE_FILE)).ok());
    let (c, log) = (calls(), MemoryLog::default());
    let refused = TrialError { step: Step::Start, reason: "le modèle ne se charge pas".into() };
    let err = install_with(&engines, &llama_entry("b2"), &c, Err(refused), &log).unwrap_err();
    assert!(err.contains("b2") && err.contains("le modèle ne se charge pas"), "la page dit pourquoi : {err}");
    assert_eq!(*c.fetched.borrow(), 1);
    assert_eq!(actuels(&engines), before, "actuels.json intact");
    assert_eq!(std::fs::read_to_string(engines.join(rollback::STATE_FILE)).ok(), state_before, "previous intact (pas de record_switch)");
    assert!(!engines.join("llama/.essai-b2-cpu").exists(), "dossier d'essai supprimé");
    assert!(!engines.join("llama/b2-cpu").exists(), "rien de rangé");
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_folder_is_trusted_by_its_verified_content_not_by_its_name() {
    let engines = temp("bouton-contenu");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let entry = llama_entry("b2");
    let file = entry.file("linux-x64", "cpu").unwrap().clone();
    let folder = engines.join("llama/b2-cpu");
    let log = MemoryLog::default();
    // Un dossier du bon nom, programme présent, mais jamais vérifié (reste d'un essai, ancienne installation, dossier posé à la main) :
    // il n'est pas repris, le zip est retéléchargé et vérifié, le dossier remplacé.
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("llama-server"), b"programme inconnu").unwrap();
    let c = calls();
    install_with(&engines, &entry, &c, Ok(()), &log).unwrap().unwrap();
    assert_eq!(*c.fetched.borrow(), 1, "dossier sans marque : retéléchargé");
    assert_eq!(std::fs::read(folder.join("llama-server")).unwrap(), b"programme");
    assert!(engine_update::is_verified(&folder, "llama-server", &file), "marqué à l'installation");
    // Le programme d'un dossier marqué a été modifié : il n'est plus jugé bon.
    std::fs::write(folder.join("llama-server"), b"programme modifie").unwrap();
    assert!(!engine_update::is_verified(&folder, "llama-server", &file));
    // La marque d'un autre zip (autre SHA-256 dans le manifeste) ne vaut rien non plus.
    std::fs::write(folder.join("llama-server"), b"programme").unwrap();
    assert!(engine_update::is_verified(&folder, "llama-server", &file));
    let mut other = file.clone();
    other.sha256[0] ^= 1;
    assert!(!engine_update::is_verified(&folder, "llama-server", &other));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_chosen_engine_is_tried_even_if_a_return_left_it_but_a_plain_update_still_skips_it() {
    let engines = temp("bouton-refus");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let state = rollback::EngineState { refused: vec![("b2-cpu".into(), "0.16.0".into())], ..Default::default() };
    rollback::write_state(&engines, "llama", &state).unwrap();
    let (c, log) = (calls(), MemoryLog::default());
    assert_eq!(prepare_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), &log), Ok(None), "la mise à jour l'écarte");
    let c = calls();
    assert!(install_with(&engines, &llama_entry("b2"), &c, Ok(()), &log).unwrap().is_some(), "le bouton est un choix : l'essai décide");
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(engines);
}

// --- Mineurs de la relecture du lot 3 (lot 4, tâche 2) ---

/// M3 : un port de réserve pris par un autre programme n'est pas utilisé.
#[test]
fn a_reserve_port_taken_by_another_program_is_replaced_by_a_free_one() {
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let busy = taken.local_addr().unwrap().port();
    let chosen = trial::free_port(busy);
    assert_ne!(chosen, busy, "le port occupé n'est pas rendu");
    assert!(std::net::TcpListener::bind(("127.0.0.1", chosen)).is_ok(), "le port rendu est libre");
    drop(taken);
    // Libre : c'est lui qu'on garde.
    let free = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
    assert_eq!(trial::free_port(free), free);
    // Le choix (sans réseau) : libre → préféré ; pris → un autre ; aucun autre → le préféré (l'essai dira le vrai échec).
    assert_eq!(trial::pick_port(8278, &|_| true, &|| Some(5)), 8278);
    assert_eq!(trial::pick_port(8278, &|_| false, &|| Some(5)), 5);
    assert_eq!(trial::pick_port(8278, &|_| false, &|| None), 8278);
}

/// M4 : un essai raté garde au journal ce que le moteur a dit ; le message du démarrage raté nomme le fichier de l'essai.
#[test]
fn a_failed_trial_keeps_what_the_engine_said_in_the_journal() {
    let dir = temp("sortie-essai");
    let output = dir.join("essai-llama.log");
    std::fs::write(&output, "llama_model_load: error loading model architecture: unknown model architecture: 'gemma9'\n").unwrap();
    let world = FakeWorld::new();
    world.set_runner(help_with(&["--jinja"]));
    world.set_script(|_| Script { exit_with: Some(1), ..Script::default() });
    let fs = Arc::new(FakeFs(vec![PathBuf::from(MODEL)]));
    let launcher = LlamaLauncher::with_binary(fs, RESERVE_LLAMA_PORT, Some(output.clone()), binary("/e/l"));
    let rt = world.runtime();
    let err = trial::server_trial(&rt, launcher, MODEL, &options(&["--jinja"]), trial::llama_request).unwrap_err();
    assert_eq!(err.step, Step::Start);
    assert!(err.reason.contains("essai-llama.log") && !err.reason.contains("llama-server.log"), "le bon fichier : {}", err.reason);
    let journal = world.log.lines().join("\n");
    assert!(journal.contains("unknown model architecture") && journal.contains("démarrage"), "sortie du moteur au journal : {journal}");
    // Un essai qui réussit n'écrit rien de plus.
    let ok = FakeWorld::new();
    ok.set_runner(help_with(&["--jinja"]));
    ok.route_fixed("/v1/chat/completions", 200, r#"{"choices": [{"message": {"content": "oui"}}]}"#);
    let launcher =
        LlamaLauncher::with_binary(Arc::new(FakeFs(vec![PathBuf::from(MODEL)])), RESERVE_LLAMA_PORT, Some(output), binary("/e/l"));
    assert_eq!(trial::server_trial(&ok.runtime(), launcher, MODEL, &options(&["--jinja"]), trial::llama_request), Ok(()));
    assert!(!ok.log.lines().join("\n").contains("sortie du moteur"));
    let _ = std::fs::remove_dir_all(dir);
}

/// M5 : le nettoyage ne supprime que les dossiers que Scriibe a rangés (version et variante connues) et ses dossiers d'essai.
#[test]
fn the_cleaning_removes_only_folders_scriibe_made() {
    let engines = temp("nettoyage-limite");
    for folder in [
        "llama/b1-cpu",
        "llama/b2-cpu",
        "llama/v1.2.3-vulkan",
        "llama/.essai-b4-cpu",
        // Tâche 6 : une build d'Unsloth (identifiant « bNNNN.unsloth.<7 hex> ») est rangée par Scriibe, son essai aussi.
        "llama/b13171.unsloth.fb9792b-metal",
        "llama/.essai-b13171.unsloth.fb9792b-metal",
        // À l'utilisateur ou à un autre outil : jamais touchés.
        "llama/modeles-fr",
        "llama/mes-modeles",
        "llama/b9-autre",
        "llama/v1-gpu",
        "llama/.essai-perso",
        "llama/.essai-b4",
        "llama/b7",
        "llama/b13171.unsloth.FB9792B-cpu",
        "llama/b13171.unsloth.fb9792-cpu",
        "llama/b13171.unsloth.-cpu",
        "llama/b.unsloth.fb9792b-cpu",
        "llama/b13171.autre.fb9792b-cpu",
    ] {
        std::fs::create_dir_all(engines.join(folder)).unwrap();
    }
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    let removed = engine_update::clean(&engines, &MemoryLog::default());
    let mut names: Vec<String> = removed.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, [".essai-b13171.unsloth.fb9792b-metal", ".essai-b4-cpu", "b1-cpu", "b13171.unsloth.fb9792b-metal", "v1.2.3-vulkan"]);
    for kept in [
        "b2-cpu",
        "modeles-fr",
        "mes-modeles",
        "b9-autre",
        "v1-gpu",
        ".essai-perso",
        ".essai-b4",
        "b7",
        "b13171.unsloth.FB9792B-cpu",
        "b13171.unsloth.fb9792-cpu",
        "b13171.unsloth.-cpu",
        "b.unsloth.fb9792b-cpu",
        "b13171.autre.fb9792b-cpu",
    ] {
        assert!(engines.join("llama").join(kept).exists(), "{kept} intact");
    }
    let _ = std::fs::remove_dir_all(engines);
}

/// M6 : les écritures d'`actuels.json` et d'`etat.json` se font sous un verrou ; deux fils qui écrivent en même temps ne perdent rien.
#[test]
fn concurrent_writes_of_the_state_files_lose_nothing() {
    let engines = temp("verrou");
    let workers: Vec<_> = ["whisper", "llama"]
        .into_iter()
        .map(|id| {
            let engines = engines.clone();
            std::thread::spawn(move || {
                for n in 0..60 {
                    managed::write_current(&engines, id, &format!("b{n}-cpu")).unwrap();
                    rollback::record_switch(&engines, id, Some(&format!("b{}-cpu", n.max(1) - 1))).unwrap();
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    let text = actuels(&engines);
    for id in ["whisper", "llama"] {
        assert_eq!(managed::current_folder(text.as_deref(), id).as_deref(), Some("b59-cpu"), "{id} : dernière écriture gardée");
        assert_eq!(rollback::read_state(&engines, id).previous.as_deref(), Some("b58-cpu"), "{id} : état gardé");
    }
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_write_waits_while_the_state_files_lock_is_held() {
    let engines = temp("verrou-tenu");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let guard = managed::files_lock();
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let writer = {
        let (engines, done) = (engines.clone(), done.clone());
        std::thread::spawn(move || {
            managed::write_current(&engines, "llama", "b2-cpu").unwrap();
            done.store(true, std::sync::atomic::Ordering::SeqCst);
        })
    };
    std::thread::sleep(Duration::from_millis(300));
    assert!(!done.load(std::sync::atomic::Ordering::SeqCst), "l'écriture attend le verrou");
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b1-cpu"));
    drop(guard);
    writer.join().unwrap();
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(engines);
}

/// M7 : le renommage du dossier d'essai est réessayé (sous Windows, un antivirus peut le tenir ouvert) ; l'attente double, 4 s au plus.
#[test]
fn a_rename_held_by_an_antivirus_is_retried_with_growing_pauses() {
    let slept = std::cell::RefCell::new(Vec::new());
    let tries = std::cell::Cell::new(0);
    let result = managed::retry(8, Duration::from_millis(250), &|d| slept.borrow_mut().push(d), || {
        tries.set(tries.get() + 1);
        if tries.get() < 4 {
            Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "tenu ouvert"))
        } else {
            Ok(())
        }
    });
    assert!(result.is_ok());
    assert_eq!(tries.get(), 4);
    assert_eq!(*slept.borrow(), [Duration::from_millis(250), Duration::from_millis(500), Duration::from_secs(1)]);
    // Jamais libéré : abandon après le nombre d'essais, avec l'erreur du dernier ; le délai plafonne à 4 s.
    let slept = std::cell::RefCell::new(Vec::new());
    let err = managed::retry::<()>(8, Duration::from_millis(250), &|d| slept.borrow_mut().push(d), || {
        Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "toujours tenu"))
    })
    .unwrap_err();
    assert_eq!(err.to_string(), "toujours tenu");
    assert_eq!(slept.borrow().len(), 7);
    assert_eq!(slept.borrow().iter().max(), Some(&Duration::from_secs(4)));
    // Un seul essai (hors Windows) : pas d'attente.
    let slept = std::cell::RefCell::new(Vec::new());
    assert!(managed::retry::<()>(1, Duration::from_secs(1), &|d| slept.borrow_mut().push(d), || Err(std::io::Error::other("x"))).is_err());
    assert!(slept.borrow().is_empty());
    // Le vrai renommage d'un dossier passe.
    let dir = temp("renommage");
    std::fs::create_dir_all(dir.join("a")).unwrap();
    managed::rename_dir_retried(&dir.join("a"), &dir.join("b")).unwrap();
    assert!(dir.join("b").exists() && !dir.join("a").exists());
    let _ = std::fs::remove_dir_all(dir);
}

/// M10 : le message d'un retour automatique est un modèle avec valeurs, traduit par la page (`langues/en/interface.json`, même texte).
#[test]
fn the_return_notice_is_a_template_the_page_can_translate() {
    assert_eq!(rollback::return_notice("llama.cpp", "b2", "b1"), "llama.cpp b2 n'a pas démarré, retour à b1");
    let table = include_str!("../../../langues/en/interface.json");
    assert!(in_pack(table, rollback::RETURN_NOTICE), "modèle absent de langues/en/interface.json");
}

// --- Mise en service des moteurs au premier démarrage (lot 4, tâche 3) ---

fn first_start_with(
    engines: &Path,
    entry: &ManagedEngine,
    calls: &Calls,
    fetch: Result<Vec<u8>, String>,
    stop: Result<(), String>,
    trial: Result<(), TrialError>,
    log: &MemoryLog,
) -> engine_update::FirstStart {
    let fetch_fn = |_: &EngineFile| {
        *calls.fetched.borrow_mut() += 1;
        fetch.clone()
    };
    let extract_fn =
        |_: &[u8], dest: &Path, _: Option<&str>| std::fs::write(dest.join("llama-server"), b"programme").map_err(|e| e.to_string());
    let stop_fn = |id: &str| -> Result<(), String> {
        calls.stopped.borrow_mut().push(id.to_string());
        stop.clone()
    };
    let trial_fn = |_: &str, program: &Path, _: &EngineFile| {
        calls.tried.borrow_mut().push(program.to_path_buf());
        trial.clone()
    };
    let io = Io { fetch: &fetch_fn, extract: &extract_fn, stop_running: &stop_fn, trial: &trial_fn, log };
    let wanted = [engine_update::Wanted { engine: entry, variant: "cpu".into(), program: "llama-server".into() }];
    engine_update::first_start(engines, "0.16.1", "linux-x64", &wanted, &io)
}

fn waiting(name: &str) -> PathBuf {
    let engines = temp(name);
    assert!(engine_update::expect_first_start(&engines, "0.16.1", "0.15.0").unwrap(), "venue d'une 0.15 : attendue");
    engines
}

fn marker(engines: &Path) -> String {
    std::fs::read_to_string(engines.join(engine_update::FIRST_START_FILE)).unwrap_or_default()
}

#[test]
fn only_an_update_from_before_the_engine_step_expects_the_first_start_setup() {
    let engines = temp("premier-attendu");
    for from in ["0.15.0", "0.14.1", "0.9.9", "illisible"] {
        assert!(engine_update::lacked_engine_step(from), "{from}");
    }
    for from in ["0.16.0", "0.16.3", "1.0.0"] {
        assert!(!engine_update::lacked_engine_step(from), "{from}");
    }
    assert!(!engine_update::expect_first_start(&engines, "0.16.1", "0.16.0").unwrap(), "venue d'une 0.16 : rien de noté");
    assert_eq!(marker(&engines), "");
    assert!(!engine_update::first_start_due(&engines, "0.16.1"));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn first_start_downloads_tries_and_switches_the_engines_in_service() {
    let engines = waiting("premier-reussi");
    std::fs::create_dir_all(engines.join("llama/b1-cpu")).unwrap();
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let (c, log) = (calls(), MemoryLog::default());
    let result = first_start_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), Ok(()), &log);
    let engine_update::FirstStart::Done(done) = result else { panic!("{result:?}") };
    assert_eq!((done[0].folder.as_str(), done[0].previous.as_deref()), ("b2-cpu", Some("b1-cpu")));
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"), "mis en service");
    assert_eq!(rollback::read_state(&engines, "llama").previous.as_deref(), Some("b1-cpu"), "le précédent est gardé (retour automatique)");
    assert_eq!(c.stopped.borrow().as_slice(), ["llama"]);
    assert!(c.tried.borrow()[0].to_string_lossy().contains(".essai-b2-cpu"), "essayé avant d'être rangé");
    assert!(marker(&engines).contains("\"fait\""));
    assert!(!engine_update::first_start_due(&engines, "0.16.1"), "plus attendue");
    assert_eq!(engine_update::first_start_notice(&engines, "0.16.1"), None, "rien à dire à la page");
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_failed_trial_keeps_the_current_engines_says_so_and_is_not_tried_again() {
    let engines = waiting("premier-rate");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let before = actuels(&engines);
    let (c, log) = (calls(), MemoryLog::default());
    let refused = TrialError { step: Step::Start, reason: "le modèle ne se charge pas".into() };
    let result = first_start_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), Err(refused), &log);
    let engine_update::FirstStart::Failed(why) = result else { panic!("{result:?}") };
    assert!(why.contains("b2") && why.contains("le modèle ne se charge pas"), "{why}");
    assert_eq!(actuels(&engines), before, "moteurs actuels gardés");
    assert!(!engines.join("llama/.essai-b2-cpu").exists() && !engines.join("llama/b2-cpu").exists(), "rien de rangé");
    let notice = engine_update::first_start_notice(&engines, "0.16.1").expect("la page le dit");
    assert!(notice.contains("moteurs actuels sont gardés") && notice.contains("le modèle ne se charge pas"), "{notice}");
    assert_eq!(engine_update::first_start_notice(&engines, "0.17.0"), None, "pas pour une autre version");
    // Une seule fois par version : au démarrage suivant, rien n'est retéléchargé ni réessayé.
    let again = calls();
    let second = first_start_with(&engines, &llama_entry("b2"), &again, Ok(ZIP.to_vec()), Ok(()), Ok(()), &log);
    assert_eq!(second, engine_update::FirstStart::NotDue);
    assert_eq!((*again.fetched.borrow(), again.tried.borrow().len()), (0, 0));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn offline_changes_nothing_and_the_next_start_tries_again() {
    let engines = waiting("premier-hors-ligne");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let before = actuels(&engines);
    let (c, log) = (calls(), MemoryLog::default());
    let result = first_start_with(&engines, &llama_entry("b2"), &c, Err("réseau injoignable".into()), Ok(()), Ok(()), &log);
    assert_eq!(result, engine_update::FirstStart::Offline("réseau injoignable".into()));
    assert_eq!(actuels(&engines), before);
    assert_eq!(c.stopped.borrow().len(), 0, "aucun moteur arrêté");
    assert!(engine_update::first_start_due(&engines, "0.16.1"), "toujours attendue");
    assert_eq!(engine_update::first_start_notice(&engines, "0.16.1"), None, "pas d'échec à annoncer");
    // Réseau revenu au démarrage suivant : la mise en service se fait.
    let c2 = calls();
    let result = first_start_with(&engines, &llama_entry("b2"), &c2, Ok(ZIP.to_vec()), Ok(()), Ok(()), &log);
    assert!(matches!(result, engine_update::FirstStart::Done(_)), "{result:?}");
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_dictation_in_progress_postpones_it_without_noting_anything() {
    let engines = waiting("premier-dictee");
    let (c, log) = (calls(), MemoryLog::default());
    let busy = Err("dictée en cours : réessaie quand elle est finie".to_string());
    let result = first_start_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), busy, Ok(()), &log);
    assert_eq!(result, engine_update::FirstStart::Busy);
    assert_eq!(c.tried.borrow().len(), 0, "aucun essai");
    assert_eq!(actuels(&engines), None);
    assert!(engine_update::first_start_due(&engines, "0.16.1"), "toujours attendue");
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn an_engine_already_in_service_is_not_downloaded_and_the_setup_is_done_once() {
    let engines = waiting("premier-deja");
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    let (c, log) = (calls(), MemoryLog::default());
    let result = first_start_with(&engines, &llama_entry("b2"), &c, Ok(ZIP.to_vec()), Ok(()), Ok(()), &log);
    assert_eq!(result, engine_update::FirstStart::Done(Vec::new()), "rien à changer");
    assert_eq!((*c.fetched.borrow(), c.tried.borrow().len()), (0, 0));
    // Déjà fait pour cette version : un deuxième démarrage (même venu d'une 0.15) n'y revient pas.
    assert!(!engine_update::expect_first_start(&engines, "0.16.1", "0.15.0").unwrap());
    assert_eq!(
        first_start_with(&engines, &llama_entry("b3"), &calls(), Ok(ZIP.to_vec()), Ok(()), Ok(()), &log),
        engine_update::FirstStart::NotDue
    );
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(engines);
}

/// Le message d'une mise en service ratée est un modèle avec valeur, traduit par la page (`langues/en/interface.json`, même texte).
#[test]
fn the_first_start_notice_is_a_template_the_page_can_translate() {
    let table = include_str!("../../../langues/en/interface.json");
    assert!(in_pack(table, engine_update::FIRST_START_NOTICE), "modèle absent de langues/en/interface.json");
}

// --- Retour manuel d'un moteur (lot 4, tâche 4) ---

struct Back {
    engines: PathBuf,
}

/// Un moteur en service `b2-cpu` avec une version précédente `b1-cpu` gardée (dossier et programme présents).
fn back_setup(name: &str) -> Back {
    let engines = temp(name);
    for folder in ["b1-cpu", "b2-cpu"] {
        std::fs::create_dir_all(engines.join("llama").join(folder)).unwrap();
        std::fs::write(engines.join("llama").join(folder).join("llama-server"), folder).unwrap();
    }
    managed::write_current(&engines, "llama", "b2-cpu").unwrap();
    rollback::record_switch(&engines, "llama", Some("b1-cpu")).unwrap();
    Back { engines }
}

fn go_back_with(
    engines: &Path,
    stop: Result<(), String>,
    trial: Result<(), TrialError>,
    seen: &RefCell<Vec<String>>,
    log: &MemoryLog,
) -> Result<engine_update::GoneBack, String> {
    let stop_fn = |id: &str| {
        seen.borrow_mut().push(format!("arrêt {id}"));
        stop.clone()
    };
    let trial_fn = |program: &Path| {
        seen.borrow_mut().push(format!("essai {}", program.display()));
        trial.clone()
    };
    let io = engine_update::BackIo { stop_running: &stop_fn, trial: &trial_fn, log };
    engine_update::go_back(engines, "llama", "llama.cpp", "llama-server", &io)
}

#[test]
fn a_manual_return_tries_the_previous_version_then_switches_and_swaps_the_two() {
    let b = back_setup("retour-reussi");
    let (seen, log) = (RefCell::new(Vec::new()), MemoryLog::default());
    assert_eq!(engine_update::previous_folder(&b.engines, "llama", "llama-server").as_deref(), Some("b1-cpu"), "le bouton est offert");
    let gone = go_back_with(&b.engines, Ok(()), Ok(()), &seen, &log).unwrap();
    assert_eq!((gone.from.as_str(), gone.to.as_str()), ("b2-cpu", "b1-cpu"));
    let seen = seen.borrow();
    assert!(seen[0].starts_with("arrêt llama") && seen[1].contains("b1-cpu"), "moteur arrêté, puis essai du précédent : {seen:?}");
    assert_eq!(managed::current_folder(actuels(&b.engines).as_deref(), "llama").as_deref(), Some("b1-cpu"), "actuels.json réécrit");
    let state = rollback::read_state(&b.engines, "llama");
    assert_eq!(
        (state.previous.as_deref(), state.failures, state.rolled_back),
        (Some("b2-cpu"), 0, None),
        "record_switch : on peut y retourner"
    );
    assert!(b.engines.join("llama/b2-cpu/llama-server").exists(), "rien de supprimé");
    assert_eq!(engine_update::previous_folder(&b.engines, "llama", "llama-server").as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(b.engines);
}

#[test]
fn a_manual_return_is_refused_when_the_previous_version_fails_the_trial_and_nothing_changes() {
    let b = back_setup("retour-refuse");
    let (before, state_before) = (actuels(&b.engines), std::fs::read_to_string(b.engines.join(rollback::STATE_FILE)).ok());
    let (seen, log) = (RefCell::new(Vec::new()), MemoryLog::default());
    let unreadable = TrialError { step: Step::Start, reason: "le modèle gemma ne se charge pas".into() };
    let err = go_back_with(&b.engines, Ok(()), Err(unreadable), &seen, &log).unwrap_err();
    assert!(
        err.contains("b1") && err.contains("gemma") && err.contains("b2") && err.contains("pas de retour"),
        "la page dit pourquoi : {err}"
    );
    assert_eq!(actuels(&b.engines), before, "actuels.json intact");
    assert_eq!(std::fs::read_to_string(b.engines.join(rollback::STATE_FILE)).ok(), state_before, "état intact");
    assert!(b.engines.join("llama/b1-cpu/llama-server").exists(), "dossiers gardés");
    // Une dictée en cours : rien n'est arrêté ni essayé.
    let seen = RefCell::new(Vec::new());
    let busy = go_back_with(&b.engines, Err("dictée en cours : réessaie quand elle est finie".into()), Ok(()), &seen, &log).unwrap_err();
    assert!(busy.contains("dictée en cours"), "{busy}");
    assert_eq!(seen.borrow().len(), 1, "arrêt refusé, aucun essai");
    assert_eq!(actuels(&b.engines), before);
    let _ = std::fs::remove_dir_all(b.engines);
}

#[test]
fn without_a_kept_previous_version_there_is_no_button_and_no_return() {
    let b = back_setup("retour-sans-precedent");
    let (seen, log) = (RefCell::new(Vec::new()), MemoryLog::default());
    type Break = Box<dyn Fn(&Path)>;
    let cases: [(&str, Break); 4] = [
        ("aucun précédent noté", Box::new(|e| rollback::record_switch(e, "llama", None).unwrap())),
        ("dossier précédent supprimé", Box::new(|e| std::fs::remove_dir_all(e.join("llama/b1-cpu")).unwrap())),
        ("précédent = en service", Box::new(|e| rollback::record_switch(e, "llama", Some("b2-cpu")).unwrap())),
        ("nom de dossier qui n'est pas de Scriibe", Box::new(|e| rollback::record_switch(e, "llama", Some("../x")).unwrap())),
    ];
    for (what, break_it) in cases {
        let b = back_setup("retour-sans-precedent-cas");
        break_it(&b.engines);
        assert_eq!(engine_update::previous_folder(&b.engines, "llama", "llama-server"), None, "{what} : pas de bouton");
        let err = go_back_with(&b.engines, Ok(()), Ok(()), &seen, &log).unwrap_err();
        assert!(err.contains("aucune version précédente"), "{what} : {err}");
        assert!(seen.borrow().is_empty(), "{what} : rien arrêté ni essayé");
        let _ = std::fs::remove_dir_all(b.engines);
    }
    assert_eq!(engine_update::previous_folder(&b.engines, "whisper", "whisper-server"), None, "moteur sans dossier en service");
    let _ = std::fs::remove_dir_all(b.engines);
}

#[test]
fn a_manual_return_does_not_write_over_an_engine_changed_during_the_trial() {
    let b = back_setup("retour-change");
    let log = MemoryLog::default();
    let engines = b.engines.clone();
    let stop_fn = |_: &str| Ok(());
    let trial_fn = |_: &Path| {
        managed::write_current(&engines, "llama", "b3-cpu").unwrap();
        Ok(())
    };
    let io = engine_update::BackIo { stop_running: &stop_fn, trial: &trial_fn, log: &log };
    let err = engine_update::go_back(&b.engines, "llama", "llama.cpp", "llama-server", &io).unwrap_err();
    assert!(err.contains("a changé pendant l'essai"), "{err}");
    assert_eq!(managed::current_folder(actuels(&b.engines).as_deref(), "llama").as_deref(), Some("b3-cpu"), "le changement est gardé");
    assert_eq!(rollback::read_state(&b.engines, "llama").previous.as_deref(), Some("b1-cpu"), "état intact");
    let _ = std::fs::remove_dir_all(b.engines);
}

/// Les messages du retour manuel sont des modèles avec valeurs, traduits par la page (`langues/en/interface.json`, même texte).
#[test]
fn the_manual_return_messages_are_templates_the_page_can_translate() {
    let table = include_str!("../../../langues/en/interface.json");
    for template in [engine_update::NO_PREVIOUS, engine_update::BACK_REFUSED, engine_update::BACK_CHANGED] {
        assert!(in_pack(table, template), "modèle absent de langues/en/interface.json : {template}");
    }
}

#[test]
fn two_engine_operations_never_overlap() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // Relecture du lot 4 (I2) : un bouton, la mise à jour ou le premier démarrage ne nettoient pas le dossier d'essai l'un de l'autre.
    let inside = Arc::new(AtomicUsize::new(0));
    let worst = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let (inside, worst) = (inside.clone(), worst.clone());
            std::thread::spawn(move || {
                for _ in 0..20 {
                    let _guard = engine_update::operation_lock();
                    let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                    worst.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(1));
                    inside.fetch_sub(1, Ordering::SeqCst);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(worst.load(Ordering::SeqCst), 1);
}

/// Tâche 5 (whisper.cpp CUDA, bêta) : la variante s'installe dans son propre dossier `whisper/<version>-cuda`, essayée avant la bascule ;
/// ses `ggml*.dll` (propres à whisper) ne se mélangent ni avec ceux de la version processeur de whisper ni avec ceux de llama.cpp ;
/// le précédent est gardé pour le retour, llama.cpp n'est pas touché.
#[test]
fn whisper_cuda_lives_in_its_own_folder_without_mixing_ggml_dlls_with_llama_or_the_cpu_version() {
    let engines = temp("whisper-cuda");
    for (folder, dll) in [("whisper/b5907-cpu", "ggml whisper cpu"), ("llama/b12864-vulkan", "ggml llama vulkan")] {
        std::fs::create_dir_all(engines.join(folder)).unwrap();
        std::fs::write(engines.join(folder).join("ggml.dll"), dll).unwrap();
    }
    managed::write_current(&engines, "whisper", "b5907-cpu").unwrap();
    managed::write_current(&engines, "llama", "b12864-vulkan").unwrap();
    let sha256: [u8; 32] = Sha256::digest(ZIP).into();
    let file = EngineFile {
        name: "whisper-bin-win-cuda-12.4.0-x64.zip".into(),
        size: ZIP.len() as u64,
        sha256,
        root: Some("Release".into()),
        required_options: options(&["--model"]),
    };
    let entry = ManagedEngine::new("whisper", Lifecycle::Server, "b5907", vec![("windows-x64".into(), "cuda".into(), file)]);
    let tried = RefCell::new(Vec::new());
    let fetch_fn = |_: &EngineFile| Ok(ZIP.to_vec());
    let extract_fn = |_: &[u8], dest: &Path, root: Option<&str>| {
        assert_eq!(root, Some("Release"), "le contenu de `Release` est mis à plat dans le dossier versionné");
        for name in ["whisper-server.exe", "ggml.dll", "ggml-base.dll", "ggml-cuda.dll", "cudart64_12.dll"] {
            std::fs::write(dest.join(name), format!("cuda {name}")).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let stop_fn = |_: &str| -> Result<(), String> { Ok(()) };
    let trial_fn = |id: &str, program: &Path, _: &EngineFile| {
        tried.borrow_mut().push((id.to_string(), program.to_path_buf()));
        Ok(())
    };
    let log = MemoryLog::default();
    let io = Io { fetch: &fetch_fn, extract: &extract_fn, stop_running: &stop_fn, trial: &trial_fn, log: &log };
    let ready =
        engine_update::install_chosen(&engines, &entry, "windows-x64", "cuda", "whisper-server.exe", "0.17.0", &io).unwrap().unwrap();
    assert_eq!((ready.folder.as_str(), ready.previous.as_deref()), ("b5907-cuda", Some("b5907-cpu")));
    assert_eq!(tried.borrow()[0].0, "whisper", "essayé avec le cycle de vie de whisper, avant la bascule");
    assert!(tried.borrow()[0].1.to_string_lossy().contains(".essai-b5907-cuda"));
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "whisper").as_deref(), Some("b5907-cuda"));
    assert_eq!(managed::current_folder(actuels(&engines).as_deref(), "llama").as_deref(), Some("b12864-vulkan"), "llama.cpp non touché");
    let read = |p: &str| std::fs::read_to_string(engines.join(p)).unwrap();
    assert_eq!(read("whisper/b5907-cuda/ggml.dll"), "cuda ggml.dll");
    assert_eq!(read("whisper/b5907-cpu/ggml.dll"), "ggml whisper cpu", "la version processeur est gardée telle quelle (retour)");
    assert_eq!(read("llama/b12864-vulkan/ggml.dll"), "ggml llama vulkan", "les ggml de llama ne sont ni remplacés ni mélangés");
    for entry in std::fs::read_dir(engines.join("llama/b12864-vulkan")).unwrap() {
        assert_eq!(entry.unwrap().file_name(), "ggml.dll", "aucun fichier de whisper dans le dossier de llama");
    }
    assert!(!engines.join("llama").join("b5907-cuda").exists() && !engines.join("whisper/.essai-b5907-cuda").exists());
    let _ = std::fs::remove_dir_all(engines);
}

/// Le texte est une clé du pack d'interface anglais (`langues/en/interface.json`, le français est la clé).
fn in_pack(table: &str, text: &str) -> bool {
    table.contains(&format!("{}:", serde_json::to_string(text).unwrap()))
}
