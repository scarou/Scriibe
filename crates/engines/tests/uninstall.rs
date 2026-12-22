//! Désinstaller une version de moteur (tâche 8 du chantier C10) : chaque refus, la précédente supprimée puis une panne du moteur en service,
//! « Revenir » qui disparaît. Dossiers temporaires seulement, jamais le dossier réel des moteurs.

use scriibe_engines::engine_update::{self, BackIo, UninstallIo};
use scriibe_engines::managed::{self, Binary, Origin};
use scriibe_engines::rollback::{self, EngineState, Watch};
use scriibe_engines::runtime::{Log, MemoryLog};
use scriibe_engines::server::StartReport;
use scriibe_engines::trial::{Step, TrialError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// Un seul test à la fois : `uninstall_version` prend le verrou global des opérations sur les moteurs, que l'un des tests tient exprès.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|p| p.into_inner())
}

/// `b3` en service, `b2` précédente, `b4` installée à côté, `b1` d'une ancienne installation (ni gardée ni protégée).
fn setup(name: &str) -> PathBuf {
    let engines = std::env::temp_dir().join(format!("scriibe-desinstaller-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&engines);
    for v in ["b1", "b2", "b3", "b4"] {
        let dir = engines.join("llama").join(format!("{v}-cpu"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("llama-server"), vec![1u8; 1000]).unwrap();
        std::fs::write(dir.join("libggml.so"), vec![2u8; 500]).unwrap();
    }
    managed::write_current(&engines, "llama", "b3-cpu").unwrap();
    let state = EngineState { previous: Some("b2-cpu".into()), installed: Some("b4-cpu".into()), ..Default::default() };
    rollback::write_state(&engines, "llama", &state).unwrap();
    engines
}

fn folder(engines: &Path, v: &str) -> PathBuf {
    engines.join("llama").join(format!("{v}-cpu"))
}

fn idle() -> Result<(), String> {
    Ok(())
}

fn uninstall(engines: &Path, v: &str) -> Result<engine_update::Uninstalled, String> {
    let log = MemoryLog::default();
    let io = UninstallIo { idle: &idle, log: &log };
    engine_update::uninstall_version(engines, "llama", "llama.cpp", &format!("{v}-cpu"), &io)
}

#[test]
fn an_installed_version_is_deleted_for_good_and_the_state_follows() {
    let _s = serial();
    let engines = setup("installee");
    let done = uninstall(&engines, "b4").unwrap();
    assert_eq!((done.plan.version.as_str(), done.plan.size, done.plan.is_previous, done.leftover), ("b4", 1500, false, false));
    assert!(!folder(&engines, "b4").exists());
    assert!(!engines.join("llama/.supprime-b4-cpu").exists(), "aucun dossier intermédiaire ne reste");
    let state = rollback::read_state(&engines, "llama");
    assert_eq!((state.installed, state.previous.as_deref()), (None, Some("b2-cpu")));
    assert!(folder(&engines, "b3").exists() && folder(&engines, "b2").exists(), "les autres versions sont intactes");
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn an_old_unkept_version_can_be_deleted() {
    let _s = serial();
    let engines = setup("ancienne");
    assert!(uninstall(&engines, "b1").is_ok());
    assert!(!folder(&engines, "b1").exists());
    assert_eq!(rollback::read_state(&engines, "llama").previous.as_deref(), Some("b2-cpu"), "l'état n'est pas touché");
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn the_version_in_service_is_refused() {
    let _s = serial();
    let engines = setup("service");
    let e = uninstall(&engines, "b3").unwrap_err();
    assert_eq!(e, "llama.cpp b3 est en service : elle ne peut pas être désinstallée");
    assert!(folder(&engines, "b3").join("llama-server").exists());
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn the_version_set_aside_by_a_scriibe_update_is_refused_even_when_it_is_the_previous_one() {
    let _s = serial();
    let engines = setup("misedecote");
    let before = serde_json::json!({"version": "0.26.0", "actuels": "{\"llama\": \"b2-cpu\"}", "etat": null});
    std::fs::write(engines.join(engine_update::BEFORE_FILE), before.to_string()).unwrap();
    assert_eq!(engine_update::set_aside_folder(&engines, "llama").as_deref(), Some("b2-cpu"));
    let e = uninstall(&engines, "b2").unwrap_err();
    assert_eq!(e, "llama.cpp b2 est celle que la mise à jour de Scriibe a mise de côté : elle ne peut pas être désinstallée");
    assert!(folder(&engines, "b2").exists());
    assert_eq!(rollback::read_state(&engines, "llama").previous.as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn a_folder_scriibe_does_not_recognise_is_refused() {
    let _s = serial();
    let engines = setup("inconnu");
    for name in ["modeles-fr", "b9-quantique", "../b1-cpu", "b1-cpu/..", ".essai-b1-cpu", "b8"] {
        let log = MemoryLog::default();
        let io = UninstallIo { idle: &idle, log: &log };
        let e = engine_update::uninstall_version(&engines, "llama", "llama.cpp", name, &io).unwrap_err();
        assert_eq!(e, "llama.cpp : ce n'est pas une version installée par Scriibe : rien n'est supprimé", "{name}");
    }
    // Un dossier de nom correct mais absent, et un moteur inconnu.
    assert!(uninstall(&engines, "b7").is_err());
    let log = MemoryLog::default();
    let io = UninstallIo { idle: &idle, log: &log };
    assert!(engine_update::uninstall_version(&engines, "autre", "autre", "b1-cpu", &io).is_err());
    assert!(folder(&engines, "b1").exists());
    let _ = std::fs::remove_dir_all(&engines);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_is_refused_and_its_target_kept() {
    let _s = serial();
    let engines = setup("lien");
    let outside = engines.join("ailleurs");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("precieux"), b"x").unwrap();
    std::os::unix::fs::symlink(&outside, engines.join("llama/b5-cpu")).unwrap();
    let e = uninstall(&engines, "b5").unwrap_err();
    assert_eq!(e, "llama.cpp b5 : c'est un lien symbolique, pas un dossier de Scriibe : rien n'est supprimé");
    assert!(outside.join("precieux").exists());
    assert!(std::fs::symlink_metadata(engines.join("llama/b5-cpu")).is_ok(), "le lien lui-même n'est pas touché");
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn a_dictation_or_a_test_in_progress_refuses() {
    let _s = serial();
    let engines = setup("dictee");
    let log = MemoryLog::default();
    let busy = || -> Result<(), String> { Err("dictée en cours : réessaie quand elle est finie".into()) };
    let io = UninstallIo { idle: &busy, log: &log };
    let e = engine_update::uninstall_version(&engines, "llama", "llama.cpp", "b4-cpu", &io).unwrap_err();
    assert_eq!(e, "dictée en cours : réessaie quand elle est finie");
    assert!(folder(&engines, "b4").exists());
    assert_eq!(rollback::read_state(&engines, "llama").installed.as_deref(), Some("b4-cpu"));
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn an_install_or_a_trial_in_progress_refuses_without_waiting() {
    let _s = serial();
    let engines = setup("operation");
    let held = engine_update::operation_lock();
    let e = uninstall(&engines, "b4").unwrap_err();
    drop(held);
    assert_eq!(e, engine_update::UNINSTALL_BUSY);
    assert!(folder(&engines, "b4").exists());
    assert!(uninstall(&engines, "b4").is_ok(), "le verrou rendu, la désinstallation passe");
    let _ = std::fs::remove_dir_all(&engines);
}

/// Un dossier qui ne peut pas être renommé (sous Windows : un fichier tenu ouvert ; ici : le dossier du moteur n'est pas modifiable) : la
/// version reste installée, entière, et l'état n'a pas bougé.
#[cfg(unix)]
#[test]
fn a_failure_on_the_way_leaves_the_version_installed_and_whole() {
    use std::os::unix::fs::PermissionsExt;
    let _s = serial();
    let engines = setup("echec");
    let parent = engines.join("llama");
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();
    let result = uninstall(&engines, "b2");
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    let e = result.unwrap_err();
    assert!(e.starts_with("llama.cpp b2 n'a pas pu être supprimée (") && e.ends_with(") : elle reste installée"), "{e}");
    assert!(folder(&engines, "b2").join("llama-server").exists() && folder(&engines, "b2").join("libggml.so").exists());
    assert_eq!(rollback::read_state(&engines, "llama").previous.as_deref(), Some("b2-cpu"), "toujours la précédente");
    assert_eq!(engine_update::previous_folder(&engines, "llama", "llama-server").as_deref(), Some("b2-cpu"));
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn leftovers_of_an_interrupted_deletion_are_cleaned_up_never_shown_as_installed() {
    let _s = serial();
    let engines = setup("restes");
    let leftover = engines.join("llama/.supprime-b9-cpu");
    std::fs::create_dir_all(&leftover).unwrap();
    std::fs::write(leftover.join("llama-server"), b"x").unwrap();
    let log = MemoryLog::default();
    engine_update::clean(&engines, &log);
    assert!(!leftover.exists());
    assert!(folder(&engines, "b3").exists() && folder(&engines, "b2").exists() && folder(&engines, "b4").exists());
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn the_previous_version_can_be_deleted_and_revenir_disappears() {
    let _s = serial();
    let engines = setup("precedente");
    let plan = engine_update::uninstall_plan(&engines, "llama", "llama.cpp", "b2-cpu").unwrap();
    assert!(plan.is_previous, "la page avertit : « Revenir » et le retour automatique ne seront plus possibles");
    assert_eq!(engine_update::previous_folder(&engines, "llama", "llama-server").as_deref(), Some("b2-cpu"));
    let done = uninstall(&engines, "b2").unwrap();
    assert!(done.plan.is_previous);
    assert!(!folder(&engines, "b2").exists());
    assert_eq!(rollback::read_state(&engines, "llama").previous, None);
    assert_eq!(engine_update::previous_folder(&engines, "llama", "llama-server"), None, "plus de bouton « Revenir »");
    // Le retour manuel répond clairement, sans plantage ni essai.
    let log = MemoryLog::default();
    let stop = |_: &str| -> Result<(), String> { panic!("rien à arrêter : pas de version précédente") };
    let trial = |_: &Path| -> Result<(), TrialError> { panic!("rien à essayer") };
    let io = BackIo { stop_running: &stop, trial: &trial, log: &log };
    let e = engine_update::go_back(&engines, "llama", "llama.cpp", "llama-server", &io).unwrap_err();
    assert_eq!(e, "llama.cpp : aucune version précédente gardée");
    assert_eq!(
        managed::current_folder(std::fs::read_to_string(engines.join("actuels.json")).ok().as_deref(), "llama").as_deref(),
        Some("b3-cpu")
    );
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn after_the_previous_is_deleted_a_failing_engine_in_service_gets_a_clear_message_and_no_return() {
    let _s = serial();
    let engines = setup("panne");
    uninstall(&engines, "b2").unwrap();
    let log = Arc::new(MemoryLog::default());
    let program = engines.join("llama/b3-cpu/llama-server");
    let binary = Binary::new(Some((program.clone(), Origin::Managed)));
    let trial: rollback::TrialFn =
        Box::new(|_: &Path| Err(TrialError { step: Step::Start, reason: "ne devrait pas être appelé".into() }));
    let watch =
        Watch::new(engines.clone(), "llama", "llama.cpp", "llama-server", "0.28.0", binary.clone(), trial, log.clone() as Arc<dyn Log>);
    watch.report(StartReport::EngineFailed);
    watch.report(StartReport::EngineFailed);
    assert!(watch.notice.lock().unwrap().is_none(), "pas de retour annoncé : il n'y a plus de version précédente");
    assert_eq!(binary.path(), Some(program), "le moteur en service reste celui-là");
    assert_eq!(
        managed::current_folder(std::fs::read_to_string(engines.join("actuels.json")).ok().as_deref(), "llama").as_deref(),
        Some("b3-cpu")
    );
    let lines = log.lines();
    assert!(lines.iter().any(|l| l == "llama.cpp: llama.cpp b3 n'a pas démarré (2 fois de suite)"), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("retour à")));
    let _ = std::fs::remove_dir_all(&engines);
}

#[test]
fn an_uninstall_cannot_slip_in_while_the_automatic_return_tries_the_previous_version() {
    // Relecture A2 : le retour automatique essaie la précédente puis écrit `actuels.json` et `etat.json` ; une désinstallation
    // de cette même version entre l'essai et l'écriture laissait le moteur en service sur un dossier supprimé.
    let _s = serial();
    let engines = setup("course-retour");
    let log = Arc::new(MemoryLog::default());
    let binary = Binary::new(Some((engines.join("llama/b3-cpu/llama-server"), Origin::Managed)));
    let refused = Arc::new(Mutex::new(None));
    let seen = refused.clone();
    let folders = engines.clone();
    let trial: rollback::TrialFn = Box::new(move |_: &Path| {
        *seen.lock().unwrap() = Some(uninstall(&folders, "b2").map(|_| ()));
        Ok(())
    });
    let watch = Watch::new(engines.clone(), "llama", "llama.cpp", "llama-server", "0.28.0", binary, trial, log as Arc<dyn Log>);
    watch.report(StartReport::EngineFailed);
    watch.report(StartReport::EngineFailed);
    let outcome = refused.lock().unwrap().take().expect("l'essai a eu lieu");
    assert!(outcome.is_err(), "la désinstallation est refusée pendant le retour automatique");
    assert!(folder(&engines, "b2").exists(), "la version précédente est intacte");
    assert_eq!(
        managed::current_folder(std::fs::read_to_string(engines.join("actuels.json")).ok().as_deref(), "llama").as_deref(),
        Some("b2-cpu"),
        "le retour a bien eu lieu"
    );
    let _ = std::fs::remove_dir_all(&engines);
}
