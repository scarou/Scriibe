//! Cycle de vie des serveurs de modèle, dans un monde simulé (horloge, réseau et processus faux).

use scriibe_engines::fs::FileSystem;
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::server::EngineServer;
use scriibe_engines::testing::{FakeWorld, Script};
use scriibe_engines::whisper::WhisperLauncher;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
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

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn path_var() -> OsString {
    std::env::join_paths(["/fake/bin"]).unwrap()
}

fn files(extra: &[&str]) -> Arc<FakeFs> {
    let mut list = vec![Path::new("/fake/bin").join(exe("whisper-server")), Path::new("/fake/bin").join(exe("llama-server"))];
    list.extend(extra.iter().map(PathBuf::from));
    Arc::new(FakeFs(list))
}

fn whisper(world: &Arc<FakeWorld>, fs: Arc<FakeFs>) -> EngineServer<WhisperLauncher> {
    EngineServer::new(WhisperLauncher::new(fs, 8178, Some(&path_var())).with_own_models_folder(PathBuf::from("/m")), world.runtime())
}

fn llama_server(world: &Arc<FakeWorld>, fs: Arc<FakeFs>) -> EngineServer<LlamaLauncher> {
    let launcher = LlamaLauncher::new(fs, 8179, Some(PathBuf::from("/fake/data/llama-server.log")), Some(&path_var()))
        .with_own_models_folder(PathBuf::from("/m"));
    llama::new_server(launcher, world.runtime())
}

#[test]
fn a_model_of_the_chosen_folder_only_closes_scriibes_own_server() {
    // Dossier choisi (LM Studio) : un autre programme peut y avoir lancé un serveur avec le même dossier ; seul le port de Scriibe est visé.
    let world = FakeWorld::new();
    let server = whisper(&world, files(&["/m/ggml-base.bin", "/lms/org/whisper/ggml-large-v3-turbo.bin"]));
    server.ensure_running("/lms/org/whisper/ggml-large-v3-turbo.bin").unwrap();
    assert_eq!(world.kill_requests(), vec![vec!["whisper-server".to_string(), "--port 8178 ".to_string()]]);

    let world = FakeWorld::new();
    let server = llama_server(&world, files(&["/lms/org/gemma/gemma-4-E4B-it-Q4_0.gguf", "/m/../lms/x.gguf"]));
    server.ensure_running("/lms/org/gemma/gemma-4-E4B-it-Q4_0.gguf").unwrap();
    server.ensure_running("/m/../lms/x.gguf").unwrap();
    assert!(
        world.kill_requests().iter().flatten().all(|needle| !needle.contains("lms")),
        "aucun balayage du dossier choisi, même par un chemin qui remonte : {:?}",
        world.kill_requests()
    );
}

#[test]
fn without_its_own_folder_a_server_never_sweeps() {
    let world = FakeWorld::new();
    let server = EngineServer::new(WhisperLauncher::new(files(&["/m/ggml-base.bin"]), 8178, Some(&path_var())), world.runtime());
    server.ensure_running("/m/ggml-base.bin").unwrap();
    assert_eq!(world.kill_requests(), vec![vec!["whisper-server".to_string(), "--port 8178 ".to_string()]]);
}

#[test]
fn whisper_starts_once_and_is_reused() {
    let world = FakeWorld::new();
    let server = whisper(&world, files(&["/m/ggml-large-v3-turbo.bin"]));
    server.ensure_running("/m/ggml-large-v3-turbo.bin").unwrap();
    server.ensure_running("/m/ggml-large-v3-turbo.bin").unwrap();
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 1, "le deuxième appel réutilise le serveur");
    assert_eq!(&spawns[0].args[..6], ["-m", "/m/ggml-large-v3-turbo.bin", "--host", "127.0.0.1", "--port", "8178"]);
    assert!(spawns[0].args.contains(&"-l".to_string()) && spawns[0].args.contains(&"auto".to_string()));
    assert!(server.is_ready_for("/m/ggml-large-v3-turbo.bin"));
    // Un serveur d'une session précédente est retiré avant le lancement.
    assert_eq!(
        world.kill_requests(),
        vec![vec!["whisper-server".to_string(), "--port 8178 ".to_string()], vec!["whisper-server".to_string(), "/m/".to_string()],],
        "d'abord le serveur du même port, puis tout serveur lancé avec un modèle du dossier (autre port)"
    );
}

#[test]
fn a_trial_server_never_sweeps_the_models_folder() {
    let world = FakeWorld::new();
    let launcher = WhisperLauncher::with_binary(
        files(&["/m/ggml-base.bin"]),
        8190,
        scriibe_engines::managed::Binary::new(Some((
            std::path::PathBuf::from("/e/whisper-server"),
            scriibe_engines::managed::Origin::Managed,
        ))),
    );
    EngineServer::new(launcher, world.runtime()).ensure_running("/m/ggml-base.bin").unwrap();
    assert_eq!(world.kill_requests(), vec![vec!["whisper-server".to_string(), "--port 8190 ".to_string()]]);
}

#[test]
fn whisper_restarts_when_the_model_changes() {
    let world = FakeWorld::new();
    let server = whisper(&world, files(&["/m/ggml-a.bin", "/m/ggml-b.bin"]));
    server.ensure_running("/m/ggml-a.bin").unwrap();
    server.ensure_running("/m/ggml-b.bin").unwrap();
    assert_eq!(world.spawns().len(), 2);
    assert_eq!(world.live_processes(), 1, "l'ancien serveur est arrêté");
    assert!(server.is_ready_for("/m/ggml-b.bin") && !server.is_ready_for("/m/ggml-a.bin"));
}

#[test]
fn a_dead_server_is_restarted() {
    let world = FakeWorld::new();
    let server = whisper(&world, files(&["/m/ggml-a.bin"]));
    server.ensure_running("/m/ggml-a.bin").unwrap();
    server.stop();
    assert!(!server.is_running());
    server.ensure_running("/m/ggml-a.bin").unwrap();
    assert_eq!(world.spawns().len(), 2);
}

/// Un disque dont certains fichiers sont restés dans le nuage (iCloud, OneDrive : listés, pas téléchargés).
struct Cloud(Vec<PathBuf>, Vec<PathBuf>);

impl FileSystem for Cloud {
    fn exists(&self, path: &Path) -> bool {
        self.0.iter().chain(&self.1).any(|f| f == path)
    }
    fn list_dir(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
    fn walk(&self, root: &Path) -> Vec<PathBuf> {
        self.0.iter().chain(&self.1).filter(|f| f.starts_with(root)).cloned().collect()
    }
    fn is_dataless(&self, path: &Path) -> bool {
        self.1.iter().any(|f| f == path)
    }
}

/// Relecture C5, M2 (cas limite « fichier iCloud ou OneDrive non téléchargé : jamais lancé ») : même choisi à la main, un modèle resté dans
/// le nuage n'est lancé par aucun des deux moteurs (le lancer forcerait un téléchargement de plusieurs Go en pleine dictée).
#[test]
fn a_model_left_in_the_cloud_is_never_launched() {
    let bins = vec![Path::new("/fake/bin").join(exe("whisper-server")), Path::new("/fake/bin").join(exe("llama-server"))];
    let cloud = vec![PathBuf::from("/lms/ggml-large-v3-turbo.bin"), PathBuf::from("/lms/gemma-4-E4B-it-Q4_0.gguf")];
    let fs = Arc::new(Cloud(bins, cloud));

    let world = FakeWorld::new();
    let whisper = EngineServer::new(WhisperLauncher::new(fs.clone(), 8178, Some(&path_var())), world.runtime());
    assert!(whisper.ensure_running("/lms/ggml-large-v3-turbo.bin").is_err());
    let launcher = LlamaLauncher::new(fs.clone(), 8179, None, Some(&path_var()));
    let llama = llama::new_server(launcher, world.runtime());
    assert!(llama.ensure_running("/lms/gemma-4-E4B-it-Q4_0.gguf").is_err());
    assert!(world.spawns().is_empty(), "aucun processus lancé");

    // Réglages ne l'annoncent pas comme lancé : ils disent qu'un autre sert à sa place.
    let status = llama::status(fs.as_ref(), Some("llama-server"), &["/m/autre.gguf".to_string()], "/lms/gemma-4-E4B-it-Q4_0.gguf", "brew");
    assert!(status.starts_with("Fichier introuvable : gemma-4-E4B-it-Q4_0.gguf — autre.gguf est utilisé à la place"), "{status}");
}

#[test]
fn missing_binary_and_model_are_reported() {
    let world = FakeWorld::new();
    let no_binary =
        EngineServer::new(WhisperLauncher::new(Arc::new(FakeFs(vec![PathBuf::from("/m/ggml-a.bin")])), 8178, None), world.runtime());
    let error = no_binary.ensure_running("/m/ggml-a.bin").unwrap_err();
    assert_eq!(error.message, "Moteur de transcription non installé → {page:engines}");
    assert!(world.spawns().is_empty());

    let server = whisper(&world, files(&[]));
    assert_eq!(server.ensure_running("/m/absent.bin").unwrap_err().message, "Modèle de transcription absent → {page:engines}");
    assert_eq!(server.ensure_running("").unwrap_err().message, "Modèle de transcription absent → {page:engines}");
}

#[test]
fn missing_binary_and_model_together_give_one_message_and_no_path_or_winget_advice() {
    let world = FakeWorld::new();
    let neither = EngineServer::new(WhisperLauncher::new(Arc::new(FakeFs(vec![])), 8178, None), world.runtime());
    let both = neither.ensure_running("/m/absent.bin").unwrap_err().message;
    assert_eq!(both, "Moteur et modèle de transcription non installés → {page:engines}");
    assert!(world.spawns().is_empty());
    let llama = EngineServer::new(LlamaLauncher::new(Arc::new(FakeFs(vec![])), 8179, None, None), world.runtime());
    let message = llama.ensure_running("/m/absent.gguf").unwrap_err().message;
    assert_eq!(message, "Moteur et modèle de mise au propre non installés → {page:engines}");
    for text in [both, message, scriibe_engines::whisper::install_hint().into(), llama::install_hint().into()] {
        assert!(!text.contains("PATH") && !text.contains("winget") && !text.contains("à côté de l'appli"), "{text}");
    }
}

#[test]
fn a_server_that_never_gets_ready_is_given_up_on_and_stopped() {
    let world = FakeWorld::new();
    world.set_script(|_| Script { ready_after: Duration::from_secs(3600), exit_with: None });
    let server = whisper(&world, files(&["/m/ggml-a.bin"]));
    let error = server.ensure_running("/m/ggml-a.bin").unwrap_err();
    // Le modèle se lit : ce n'est pas lui qu'on met en cause, c'est le moteur qui ne démarre pas.
    assert_eq!(error.message, "Whisper s'est arrêté au démarrage alors que le modèle est lisible : c'est le moteur qui ne démarre pas");
    assert_eq!(world.live_processes(), 0, "le serveur qui ne répond pas est arrêté");
    assert!(!server.is_running());
}

/// Phrase d'erreur d'un démarrage raté (tâche 2) : un modèle présent mais qu'on ne peut pas lire garde « modèle illisible ? » ; un modèle
/// qui se lit met le moteur en cause ; le fichier où la sortie du serveur est gardée est nommé s'il y en a un.
#[test]
fn a_failed_start_blames_the_model_only_when_it_cannot_be_read() {
    struct Unreadable(FakeFs);
    impl FileSystem for Unreadable {
        fn exists(&self, path: &Path) -> bool {
            self.0.exists(path)
        }
        fn list_dir(&self, dir: &Path) -> Vec<String> {
            self.0.list_dir(dir)
        }
        fn walk(&self, root: &Path) -> Vec<PathBuf> {
            self.0.walk(root)
        }
        fn readable(&self, _: &Path) -> bool {
            false
        }
    }
    let world = FakeWorld::new();
    world.set_script(|_| Script { exit_with: Some(1), ..Script::default() });
    let unreadable = Arc::new(Unreadable(FakeFs(vec![
        Path::new("/fake/bin").join(exe("whisper-server")),
        Path::new("/fake/bin").join(exe("llama-server")),
        PathBuf::from("/m/ggml-a.bin"),
    ])));
    let server = EngineServer::new(WhisperLauncher::new(unreadable.clone(), 8178, Some(&path_var())), world.runtime());
    assert_eq!(server.ensure_running("/m/ggml-a.bin").unwrap_err().message, "Whisper n'a pas pu démarrer (modèle illisible ?)");
    let server = llama::new_server(
        LlamaLauncher::new(unreadable, 8179, Some(PathBuf::from("/fake/data/llama-server.log")), Some(&path_var())),
        world.runtime(),
    );
    assert_eq!(
        server.ensure_running("/m/ggml-a.bin").unwrap_err().message,
        "llama.cpp n'a pas pu démarrer (modèle illisible ? voir llama-server.log)"
    );
    // Modèle lisible : le moteur s'arrête, et le message nomme le bon fichier (celui de ce lanceur, pas un nom figé).
    let readable = files(&["/m/ggml-a.bin"]);
    let launcher = LlamaLauncher::new(readable, 8179, Some(PathBuf::from("/fake/data/essai-llama.log")), Some(&path_var()));
    let message = llama::new_server(launcher, world.runtime()).ensure_running("/m/ggml-a.bin").unwrap_err().message;
    assert!(message.contains("modèle est lisible") && message.contains("c'est le moteur"), "{message}");
    assert!(message.contains("essai-llama.log") && !message.contains("llama-server.log"), "{message}");
}

#[test]
fn concurrent_calls_share_one_start() {
    let world = FakeWorld::new();
    let server = Arc::new(whisper(&world, files(&["/m/ggml-a.bin"])));
    let threads: Vec<_> = (0..6)
        .map(|_| {
            let s = server.clone();
            std::thread::spawn(move || s.ensure_running("/m/ggml-a.bin"))
        })
        .collect();
    for t in threads {
        t.join().unwrap().unwrap();
    }
    assert_eq!(world.spawns().len(), 1);
}

#[test]
fn llama_uses_the_assistant_then_remembers_it_was_refused() {
    let world = FakeWorld::new();
    // Le serveur « installé » refuse les options de l'assistant : il s'arrête tout de suite.
    world.set_script(|args| {
        if args.iter().any(|a| a == "--spec-type") {
            Script { ready_after: Duration::ZERO, exit_with: Some(1) }
        } else {
            Script::default()
        }
    });
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let server = llama_server(&world, files(&[model, "/m/mtp-gemma-4-E4B-it-Q8_0.gguf"]));
    server.ensure_running(model).unwrap();
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 2, "un essai avec l'assistant, un autre sans");
    assert!(spawns[0].args.contains(&"--spec-type".to_string()));
    assert!(!spawns[1].args.contains(&"--spec-type".to_string()));
    // La sortie d'erreur est écrasée au premier essai, prolongée au second.
    assert_eq!(spawns[0].stderr.as_ref().map(|t| t.append), Some(false));
    assert_eq!(spawns[1].stderr.as_ref().map(|t| t.append), Some(true));
    assert!(world.log.lines().iter().any(|l| l.contains("nouvel essai sans assistant MTP")));

    // Après un rechargement, l'assistant n'est plus essayé pour ce modèle.
    server.stop();
    server.ensure_running(model).unwrap();
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 3);
    assert!(!spawns[2].args.contains(&"--spec-type".to_string()));
}

#[test]
fn llama_falls_back_to_the_processor_when_the_automatic_device_cannot_load_the_model() {
    let world = FakeWorld::new();
    // La carte graphique n'a pas assez de mémoire : le serveur s'arrête, sauf sur le processeur seul.
    world.set_script(|args| {
        if args.windows(2).any(|w| w[0] == "--device" && w[1] == "none") {
            Script::default()
        } else {
            Script { ready_after: Duration::ZERO, exit_with: Some(1) }
        }
    });
    let model = "/m/chocolatine-3b-instruct-q4_k_m.gguf";
    let server = llama_server(&world, files(&[model]));
    server.ensure_running(model).unwrap();
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 2, "un essai automatique, un autre sur le processeur");
    assert!(!spawns[0].args.contains(&"--device".to_string()));
    assert!(spawns[1].args.windows(2).any(|w| w[0] == "--device" && w[1] == "none"));
    assert!(world.log.lines().iter().any(|l| l.contains("nouvel essai sur le processeur seul")));

    // Après un rechargement, le premier essai se fait directement sur le processeur.
    server.stop();
    server.ensure_running(model).unwrap();
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 3);
    assert!(spawns[2].args.windows(2).any(|w| w[0] == "--device" && w[1] == "none"));

    // Une carte choisie à la main redonne la main à l'appareil automatique.
    server.launcher().set_device("");
    server.stop();
    server.ensure_running(model).unwrap();
    let spawns = world.spawns();
    assert_eq!(spawns.len(), 5, "automatique (échec), puis processeur");
    assert!(!spawns[3].args.contains(&"--device".to_string()));
}

#[test]
fn llama_forgets_the_fallback_when_the_processor_does_not_help_and_never_overrides_a_chosen_device() {
    let world = FakeWorld::new();
    world.set_script(|_| Script { ready_after: Duration::ZERO, exit_with: Some(1) });
    let model = "/m/broken.gguf";
    let server = llama_server(&world, files(&[model]));
    assert!(server.ensure_running(model).is_err());
    assert_eq!(world.spawns().len(), 2, "automatique puis processeur : pas d'autre essai");
    // Le repli n'a pas aidé : l'essai suivant repart de l'appareil automatique.
    assert!(server.ensure_running(model).is_err());
    assert!(!world.spawns()[2].args.contains(&"--device".to_string()));

    let before = world.spawns().len();
    server.launcher().set_device("Vulkan1");
    assert!(server.ensure_running(model).is_err());
    assert_eq!(world.spawns().len(), before + 1, "appareil choisi : jamais de repli");
}

#[test]
fn llama_without_an_assistant_file_starts_plain() {
    let world = FakeWorld::new();
    let model = "/m/Ministral-3-3B-Instruct-2512-Q4_K_M.gguf";
    let server = llama_server(&world, files(&[model]));
    server.ensure_running(model).unwrap();
    assert!(!world.spawns()[0].args.contains(&"--spec-type".to_string()));
    assert!(world.log.lines().iter().any(|l| l.contains("sans assistant MTP")));
}

#[test]
fn llama_needs_a_health_check_to_answer_200() {
    let world = FakeWorld::new();
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let server = llama_server(&world, files(&[model]));
    server.ensure_running(model).unwrap();
    let health: Vec<_> = world.requests().into_iter().filter(|r| r.url.ends_with("/health")).collect();
    assert!(!health.is_empty() && health.iter().all(|r| r.url == "http://127.0.0.1:8179/health"));
}

#[test]
fn idle_server_is_released_but_never_while_busy_or_before_the_limit() {
    let world = FakeWorld::new();
    let model = "/m/ggml-a.bin";
    let server = whisper(&world, files(&[model]));
    server.set_idle_limit(Some(Duration::from_secs(10 * 60)));
    server.ensure_running(model).unwrap();
    world.advance(Duration::from_secs(9 * 60));
    assert!(!server.release_if_idle(), "pas avant la durée choisie");
    world.advance(Duration::from_secs(2 * 60));
    {
        let _busy = server.begin_use();
        assert!(!server.release_if_idle(), "jamais pendant une transcription");
    }
    assert!(!server.release_if_idle(), "le repos se compte à partir de la fin de la transcription");
    world.advance(Duration::from_secs(11 * 60));
    assert!(server.release_if_idle());
    assert!(!server.is_running());
    assert!(world.log.lines().iter().any(|l| l.contains("serveur arrêté après 10 min sans dictée")));
    // Il revient à l'appui suivant.
    server.ensure_running(model).unwrap();
    assert!(server.is_running());
}

#[test]
fn no_idle_limit_means_never() {
    let world = FakeWorld::new();
    let model = "/m/ggml-a.bin";
    let server = whisper(&world, files(&[model]));
    server.set_idle_limit(None);
    server.ensure_running(model).unwrap();
    world.advance(Duration::from_secs(100_000));
    assert!(!server.release_if_idle());
}

#[test]
fn llama_with_never_is_not_released() {
    let world = FakeWorld::new();
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let server = llama_server(&world, files(&[model]));
    server.set_idle_limit(None); // « Jamais » : 0 minute dans les réglages
    server.ensure_running(model).unwrap();
    world.advance(Duration::from_secs(100_000));
    assert!(!server.release_if_idle());
    assert!(server.is_running());
}

#[test]
fn llama_is_released_after_thirty_minutes() {
    let world = FakeWorld::new();
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let server = llama_server(&world, files(&[model]));
    server.ensure_running(model).unwrap();
    world.advance(Duration::from_secs(29 * 60));
    assert!(!server.release_if_idle());
    world.advance(Duration::from_secs(2 * 60));
    assert!(server.release_if_idle());
}

#[test]
fn ensure_running_within_returns_the_result() {
    let world = FakeWorld::new();
    let model = "/m/gemma-4-E4B-it-Q4_0.gguf";
    let server = Arc::new(llama_server(&world, files(&[model])));
    llama::ensure_running_within(&server, model, Duration::from_secs(5)).unwrap();
    assert!(server.is_ready_for(model));
    let error = llama::ensure_running_within(&server, "/m/absent.gguf", Duration::from_secs(5)).unwrap_err();
    assert_eq!(error.message, "Modèle de mise au propre absent → {page:engines}");
}

/// Le vrai lancement d'un processus : sur tous les systèmes, `cargo` existe puisque les tests tournent avec lui.
#[test]
fn real_spawner_runs_and_reports_a_process() {
    use scriibe_engines::runtime::{RealSpawner, Spawner};
    let program = std::env::var_os("CARGO").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("cargo"));
    let mut child = RealSpawner.spawn(&program, &["--version".to_string()], None).expect("lancer cargo");
    for _ in 0..200 {
        if !child.is_running() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!child.is_running());
    assert_eq!(child.exit_code(), Some(0));
}

/// Rapport du 28/12 (0.33.0, Windows) : `msvcp140.dll` trop ancienne, le serveur s'arrête avec -1073741819 et la page accusait le moteur.
#[test]
fn an_old_visual_cpp_component_is_named_instead_of_the_engine_and_nothing_else_is_tried() {
    use scriibe_engines::cpp_runtime::{CppRuntime, DOWNLOAD_URL};
    use scriibe_engines::server::StartReport;
    let world = FakeWorld::new();
    world.set_script(|_| Script { exit_with: Some(-1_073_741_819), ..Script::default() });
    world.set_cpp_runtime(CppRuntime::Found(14, 28));
    let server = whisper(&world, files(&["/m/ggml-a.bin"]));
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = seen.clone();
    server.set_start_hook(Arc::new(move |r| sink.lock().unwrap().push(r)));
    let message = server.ensure_running("/m/ggml-a.bin").unwrap_err().message;
    assert!(message.contains("Visual C++") && message.contains("(14.28)") && message.contains(DOWNLOAD_URL), "{message}");
    assert_eq!(*seen.lock().unwrap(), [StartReport::CppRuntime], "pas une faute du moteur : aucun retour à une autre version");
    assert_eq!(world.spawns().len(), 1);
    // La mise au propre, avec la carte graphique automatique : pas de second essai sur le processeur.
    let launcher = LlamaLauncher::new(files(&["/m/ggml-a.bin"]), 8179, None, Some(&path_var()));
    let message = llama::new_server(launcher, world.runtime()).ensure_running("/m/ggml-a.bin").unwrap_err().message;
    assert!(message.contains("Visual C++"), "{message}");
    assert_eq!(world.spawns().len(), 2);
    // Composant à jour : le même arrêt garde le message d'avant.
    world.set_cpp_runtime(CppRuntime::Found(14, 51));
    assert!(server.ensure_running("/m/ggml-a.bin").unwrap_err().message.contains("c'est le moteur qui ne démarre pas"));
}

#[test]
fn a_trial_names_the_missing_visual_cpp_component_instead_of_missing_options() {
    use scriibe_engines::cpp_runtime::CppRuntime;
    use scriibe_engines::runtime::RunOutput;
    let world = FakeWorld::new();
    world.set_runner(|_, _, _| (RunOutput { code: Some(0xC000_0135_u32 as i32), ..RunOutput::default() }, Duration::from_millis(10)));
    world.set_cpp_runtime(CppRuntime::Missing);
    let error = scriibe_engines::trial::check_help(&world.runtime(), Path::new("/e/whisper-server"), &["--port".to_string()]).unwrap_err();
    assert!(error.reason.contains("Visual C++"), "{}", error.reason);
}
