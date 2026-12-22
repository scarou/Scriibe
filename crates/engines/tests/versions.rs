//! Installer une version du catalogue à côté de l'actuelle, la vérifier, basculer et revenir (tâche 3 du chantier C3) : jamais de perte
//! de la version en service, quoi qu'il arrive à l'installation (téléchargement interrompu, somme fausse, place insuffisante, essai raté).

use scriibe_engines::engine_update::{self, InstallState, Io};
use scriibe_engines::managed::{self, EngineFile, Engines, ManagedEngine};
use scriibe_engines::rollback;
use scriibe_engines::runtime::MemoryLog;
use scriibe_engines::trial::{Step, TrialError};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const ZIP: &[u8] = b"zip du moteur";
const MB: u64 = 1_048_576;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-versions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sum() -> String {
    Sha256::digest(ZIP).iter().map(|b| format!("{b:02x}")).collect()
}

fn files(name: &str) -> Value {
    json!({"linux-x64": {"cpu": {"name": name, "size": ZIP.len(), "sha256": sum(), "requiredOptions": ["--jinja"]}}})
}

fn item(version: &str) -> Value {
    json!({"version": version, "tag": version, "upstream": "ggml-org/llama.cpp", "label": version, "added": "2026-12-14", "files": files(&format!("llama-{version}.zip"))})
}

/// `b1` par défaut ; `b2`, `b3` au catalogue.
fn catalogue() -> Engines {
    let manifest = json!({"llama": {"lifecycle": "Server", "version": "b1", "tag": "b1", "upstream": "ggml-org/llama.cpp", "label": "b1",
                                    "files": files("llama-b1.zip"), "catalogue": [item("b2"), item("b3")]}});
    managed::parse_engines(&manifest, managed::KNOWN_ENGINES)
}

fn engine(set: &Engines, version: &str) -> ManagedEngine {
    set.version("llama", version).unwrap().clone()
}

#[derive(Default)]
struct Calls {
    fetched: RefCell<u32>,
    extracted: RefCell<u32>,
    stopped: RefCell<u32>,
    tried: RefCell<Vec<PathBuf>>,
}

/// Ce que fait le monde simulé : `fetch` (réponse du téléchargement), `trial` (réponse de l'essai).
struct World {
    fetch: Result<Vec<u8>, String>,
    trial: Result<(), TrialError>,
    free: Option<u64>,
    program: bool,
}

fn world() -> World {
    World { fetch: Ok(ZIP.to_vec()), trial: Ok(()), free: Some(10_000 * MB), program: true }
}

fn run<T>(w: &World, calls: &Calls, log: &MemoryLog, f: impl FnOnce(&Io, &dyn Fn(&Path) -> Option<u64>) -> T) -> T {
    let fetch = |_: &EngineFile| {
        *calls.fetched.borrow_mut() += 1;
        w.fetch.clone()
    };
    let extract = |_: &[u8], dest: &Path, _: Option<&str>| {
        *calls.extracted.borrow_mut() += 1;
        if w.program {
            std::fs::write(dest.join("llama-server"), b"programme").map_err(|e| e.to_string())?;
            std::fs::write(dest.join("libggml.so"), b"bibliotheque").map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let stop = |_: &str| -> Result<(), String> {
        *calls.stopped.borrow_mut() += 1;
        Ok(())
    };
    let trial = |_: &str, program: &Path, _: &EngineFile| {
        calls.tried.borrow_mut().push(program.to_path_buf());
        w.trial.clone()
    };
    let io = Io { fetch: &fetch, extract: &extract, stop_running: &stop, trial: &trial, log };
    let free = |_: &Path| w.free;
    f(&io, &free)
}

fn install(engines: &Path, set: &Engines, version: &str, w: &World, calls: &Calls) -> Result<InstallState, String> {
    let log = MemoryLog::default();
    run(w, calls, &log, |io, free| {
        engine_update::install_beside(engines, &engine(set, version), "linux-x64", "cpu", "llama-server", free, io)
    })
}

fn put(
    engines: &Path,
    set: &Engines,
    version: &str,
    default: bool,
    w: &World,
    calls: &Calls,
) -> Result<Option<engine_update::Prepared>, String> {
    let log = MemoryLog::default();
    run(w, calls, &log, |io, _| {
        engine_update::put_in_service(engines, &engine(set, version), default, "linux-x64", "cpu", "llama-server", "0.27.0", io)
    })
}

fn current(engines: &Path) -> Option<String> {
    let text = std::fs::read_to_string(engines.join("actuels.json")).ok();
    managed::current_folder(text.as_deref(), "llama")
}

fn tree(engines: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(engines.join("llama"))
        .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    names
}

/// La version par défaut `b1` en service, installée comme le fait la mise à jour (marque de tous les fichiers).
fn with_b1_in_service(name: &str) -> (PathBuf, Engines) {
    let engines = temp(name);
    let set = catalogue();
    let (w, calls) = (world(), Calls::default());
    install(&engines, &set, "b1", &w, &calls).unwrap();
    put(&engines, &set, "b1", true, &w, &calls).unwrap().unwrap();
    assert_eq!(current(&engines).as_deref(), Some("b1-cpu"));
    (engines, set)
}

fn b1_is_intact(engines: &Path) {
    assert_eq!(current(engines).as_deref(), Some("b1-cpu"), "la version en service n'a pas changé");
    let file = catalogue().get("llama").unwrap().file("linux-x64", "cpu").unwrap().clone();
    assert!(engine_update::is_verified(&engines.join("llama/b1-cpu"), "llama-server", &file), "et elle est toujours vérifiée");
    assert_eq!(std::fs::read(engines.join("llama/b1-cpu/llama-server")).unwrap(), b"programme");
}

#[test]
fn installing_beside_keeps_the_version_in_service_and_only_notes_the_new_one_as_installed() {
    let (engines, set) = with_b1_in_service("cote-a-cote");
    let before = std::fs::read_to_string(engines.join("actuels.json")).unwrap();
    let calls = Calls::default();
    assert_eq!(install(&engines, &set, "b2", &world(), &calls), Ok(InstallState::Installed));
    assert_eq!(std::fs::read_to_string(engines.join("actuels.json")).unwrap(), before, "aucune bascule");
    assert_eq!((*calls.stopped.borrow(), calls.tried.borrow().len()), (0, 0), "le moteur en service n'est ni arrêté ni essayé");
    assert_eq!(tree(&engines), ["b1-cpu", "b2-cpu"], "côte à côte, sans dossier d'essai");
    assert_eq!(rollback::read_state(&engines, "llama").installed.as_deref(), Some("b2-cpu"));
    b1_is_intact(&engines);
    // Redemandée : déjà installée, rien de téléchargé. La version en service : rien non plus.
    let again = Calls::default();
    assert_eq!(install(&engines, &set, "b2", &world(), &again), Ok(InstallState::AlreadyInstalled));
    assert_eq!(install(&engines, &set, "b1", &world(), &again), Ok(InstallState::InService));
    assert_eq!(*again.fetched.borrow(), 0);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn switching_tries_the_installed_version_first_and_going_back_restores_the_previous_one() {
    let (engines, set) = with_b1_in_service("bascule-retour");
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    let calls = Calls::default();
    let ready = put(&engines, &set, "b2", false, &world(), &calls).unwrap().unwrap();
    assert_eq!((ready.folder.as_str(), ready.previous.as_deref()), ("b2-cpu", Some("b1-cpu")));
    assert_eq!((*calls.stopped.borrow(), *calls.fetched.borrow()), (1, 0), "moteur arrêté pour l'essai, rien de téléchargé");
    assert_eq!(current(&engines).as_deref(), Some("b2-cpu"));
    assert_eq!(engine_update::read_choice(&engines, "llama").as_deref(), Some("b2"), "choix noté (pas la version par défaut)");
    let state = rollback::read_state(&engines, "llama");
    assert_eq!((state.previous.as_deref(), state.installed), (Some("b1-cpu"), None));
    assert_eq!(tree(&engines), ["b1-cpu", "b2-cpu"], "les deux sont gardées");

    // Retour manuel (version précédente) : le choix suit la version en service.
    let log = MemoryLog::default();
    let stop = |_: &str| -> Result<(), String> { Ok(()) };
    let trial = |_: &Path| -> Result<(), TrialError> { Ok(()) };
    let io = engine_update::BackIo { stop_running: &stop, trial: &trial, log: &log };
    let gone = engine_update::go_back(&engines, "llama", "llama.cpp", "llama-server", &io).unwrap();
    assert_eq!((gone.from.as_str(), gone.to.as_str()), ("b2-cpu", "b1-cpu"));
    let listed = |version: &str, is_default: bool| managed::ListedVersion {
        version: version.into(),
        label: version.into(),
        is_default,
        recommended: false,
        unverified: false,
    };
    engine_update::sync_choice(&engines, "llama", &[listed("b1", true), listed("b2", false)]);
    assert_eq!(engine_update::read_choice(&engines, "llama"), None, "b1 est la version par défaut : plus de choix");
    b1_is_intact(&engines);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn going_back_to_the_default_version_clears_the_choice_and_reinstalls_it_when_it_is_gone() {
    let (engines, set) = with_b1_in_service("defaut");
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    put(&engines, &set, "b2", false, &world(), &Calls::default()).unwrap().unwrap();
    install(&engines, &set, "b3", &world(), &Calls::default()).unwrap();
    put(&engines, &set, "b3", false, &world(), &Calls::default()).unwrap().unwrap();
    assert_eq!(engine_update::read_choice(&engines, "llama").as_deref(), Some("b3"));
    assert!(!tree(&engines).contains(&"b1-cpu".to_string()), "b1 n'est plus ni en service ni précédente : nettoyée");

    let (calls, log) = (Calls::default(), MemoryLog::default());
    let back = run(&world(), &calls, &log, |io, free| {
        engine_update::install_and_put_in_service(
            &engines,
            &engine(&set, "b1"),
            true,
            "linux-x64",
            "cpu",
            "llama-server",
            "0.27.0",
            free,
            io,
        )
    });
    assert_eq!(back.unwrap().unwrap().folder, "b1-cpu");
    assert_eq!(*calls.fetched.borrow(), 1, "la version par défaut est retéléchargée");
    assert_eq!(current(&engines).as_deref(), Some("b1-cpu"));
    assert_eq!(engine_update::read_choice(&engines, "llama"), None, "le choix est effacé");
    assert!(!engines.join("choix.json").exists());
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_failed_trial_changes_nothing_and_leaves_the_version_installed() {
    let (engines, set) = with_b1_in_service("essai-rate");
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    let refused = World { trial: Err(TrialError { step: Step::Help, reason: "options absentes".into() }), ..world() };
    let err = put(&engines, &set, "b2", false, &refused, &Calls::default()).unwrap_err();
    assert!(err.contains("b2"), "{err}");
    b1_is_intact(&engines);
    assert_eq!(engine_update::read_choice(&engines, "llama"), None, "pas de choix noté");
    assert_eq!(rollback::read_state(&engines, "llama").installed.as_deref(), Some("b2-cpu"), "b2 reste installée, on peut réessayer");
    assert_eq!(tree(&engines), ["b1-cpu", "b2-cpu"]);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn an_interrupted_download_leaves_no_trace_and_the_version_in_service_untouched() {
    let (engines, set) = with_b1_in_service("coupure");
    let cut = World { fetch: Err("connexion interrompue".into()), ..world() };
    let err = install(&engines, &set, "b2", &cut, &Calls::default()).unwrap_err();
    assert!(err.contains("connexion interrompue"), "{err}");
    // Zip tronqué (téléchargement coupé sans erreur) : taille différente du manifeste.
    let truncated = World { fetch: Ok(ZIP[..4].to_vec()), ..world() };
    let calls = Calls::default();
    let err = install(&engines, &set, "b2", &truncated, &calls).unwrap_err();
    assert!(err.contains("taille"), "{err}");
    assert_eq!(*calls.extracted.borrow(), 0, "rien n'est décompressé");
    assert_eq!(tree(&engines), ["b1-cpu"], "ni dossier versionné ni dossier d'essai");
    assert_eq!(rollback::read_state(&engines, "llama").installed, None);
    b1_is_intact(&engines);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_wrong_sum_is_refused_before_anything_is_extracted_or_run() {
    let (engines, set) = with_b1_in_service("somme");
    let mut other = ZIP.to_vec();
    other[0] ^= 1;
    let calls = Calls::default();
    let err = install(&engines, &set, "b2", &World { fetch: Ok(other), ..world() }, &calls).unwrap_err();
    assert!(err.contains("SHA-256"), "{err}");
    assert_eq!((*calls.extracted.borrow(), calls.tried.borrow().len(), *calls.stopped.borrow()), (0, 0, 0));
    assert_eq!(tree(&engines), ["b1-cpu"]);
    b1_is_intact(&engines);
    // Un zip sans programme : refusé aussi, dossier d'essai supprimé.
    let err = install(&engines, &set, "b2", &World { program: false, ..world() }, &Calls::default()).unwrap_err();
    assert!(err.contains("absent du zip"), "{err}");
    assert_eq!(tree(&engines), ["b1-cpu"]);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn too_little_free_space_refuses_before_downloading_anything() {
    let (engines, set) = with_b1_in_service("place");
    let need = engine_update::needed_space(ZIP.len() as u64);
    assert_eq!(need, ZIP.len() as u64 * 3 + 200 * MB, "zip × 3 + 200 Mo");
    let calls = Calls::default();
    let err = install(&engines, &set, "b2", &World { free: Some(80 * MB), ..world() }, &calls).unwrap_err();
    assert_eq!(err, "Place insuffisante : 201 Mo nécessaires, 80 Mo libres");
    assert_eq!(*calls.fetched.borrow(), 0, "rien n'est téléchargé");
    assert_eq!(tree(&engines), ["b1-cpu"]);
    b1_is_intact(&engines);
    // Exactement la place exigée : accepté. Place inconnue : on essaie (le téléchargement échouerait de lui-même).
    assert_eq!(install(&engines, &set, "b2", &World { free: Some(need), ..world() }, &Calls::default()), Ok(InstallState::Installed));
    assert_eq!(install(&engines, &set, "b3", &World { free: None, ..world() }, &Calls::default()), Ok(InstallState::Installed));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn only_one_installed_version_is_kept_beside_the_ones_in_service_and_previous() {
    let (engines, set) = with_b1_in_service("une-seule");
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    install(&engines, &set, "b3", &world(), &Calls::default()).unwrap();
    assert_eq!(tree(&engines), ["b1-cpu", "b3-cpu"], "b3 remplace b2 comme version installée ; b1 en service est intacte");
    assert_eq!(rollback::read_state(&engines, "llama").installed.as_deref(), Some("b3-cpu"));
    b1_is_intact(&engines);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_version_that_is_not_installed_or_was_modified_is_not_put_in_service() {
    let (engines, set) = with_b1_in_service("non-installee");
    let calls = Calls::default();
    let err = put(&engines, &set, "b2", false, &world(), &calls).unwrap_err();
    assert!(err.contains("installe-la d'abord"), "{err}");
    assert_eq!((*calls.stopped.borrow(), calls.tried.borrow().len()), (0, 0));
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    std::fs::write(engines.join("llama/b2-cpu/libggml.so"), b"remplacee").unwrap();
    let err = put(&engines, &set, "b2", false, &world(), &calls).unwrap_err();
    assert!(err.contains("installe-la d'abord"), "{err}");
    assert_eq!(calls.tried.borrow().len(), 0, "une bibliothèque modifiée n'est jamais essayée");
    b1_is_intact(&engines);
    // Réinstaller remplace la version modifiée (elle n'est ni en service ni précédente).
    assert_eq!(install(&engines, &set, "b2", &world(), &Calls::default()), Ok(InstallState::Installed));
    assert_eq!(std::fs::read(engines.join("llama/b2-cpu/libggml.so")).unwrap(), b"bibliotheque");
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_kept_folder_that_is_intact_is_not_refused_when_the_zip_sum_of_the_manifest_changed() {
    // D5 (essai du 15/12) : la CI reconstruit les zips à chaque Release ; une version gardée intacte, installée par une Release
    // précédente (somme du zip de la marque différente de celle du manifeste), n'est ni refusée ni retéléchargée.
    let (engines, set) = with_b1_in_service("gardee-intacte");
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    put(&engines, &set, "b2", false, &world(), &Calls::default()).unwrap().unwrap();
    let mark_path = engines.join("llama/b1-cpu/.scriibe-verifie.json");
    let mut mark: serde_json::Value = serde_json::from_slice(&std::fs::read(&mark_path).unwrap()).unwrap();
    mark["zip"] = serde_json::json!("0".repeat(64));
    std::fs::write(&mark_path, serde_json::to_vec(&mark).unwrap()).unwrap();
    let calls = Calls::default();
    assert_eq!(install(&engines, &set, "b1", &world(), &calls), Ok(InstallState::AlreadyInstalled));
    assert_eq!(*calls.fetched.borrow(), 0);
    // Et la mise en service de cette version intacte réussit aussi, sans rien télécharger (essai du 15/12, 0.26.99).
    put(&engines, &set, "b1", false, &world(), &calls).unwrap().unwrap();
    assert_eq!(*calls.fetched.borrow(), 0);
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn a_kept_folder_that_no_longer_passes_is_never_replaced_silently() {
    let (engines, set) = with_b1_in_service("gardee");
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    put(&engines, &set, "b2", false, &world(), &Calls::default()).unwrap().unwrap();
    std::fs::write(engines.join("llama/b1-cpu/llama-server"), b"modifie").unwrap();
    let calls = Calls::default();
    let err = install(&engines, &set, "b1", &world(), &calls).unwrap_err();
    assert!(err.contains("pas remplacé"), "{err}");
    assert_eq!(*calls.fetched.borrow(), 0);
    assert_eq!(std::fs::read(engines.join("llama/b1-cpu/llama-server")).unwrap(), b"modifie", "gardé tel quel pour examen");
    // Installé avant les marques (aucune marque) : rien à examiner, la réinstallation demandée le remplace par le zip vérifié.
    std::fs::remove_file(engines.join("llama/b1-cpu/.scriibe-verifie.json")).unwrap();
    let calls = Calls::default();
    install(&engines, &set, "b1", &world(), &calls).unwrap();
    assert_eq!(*calls.fetched.borrow(), 1);
    assert_eq!(std::fs::read(engines.join("llama/b1-cpu/llama-server")).unwrap(), b"programme");
    assert_eq!(engine_update::verify_folder(&engines.join("llama/b1-cpu"), "llama-server", "llama.cpp"), Ok(()));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn the_choice_follows_an_update_while_the_version_is_in_the_catalogue_and_falls_back_with_a_message_otherwise() {
    let engines = temp("choix");
    let set = catalogue();
    fn pick<'a>(engines: &Path, set: &'a Engines) -> Option<(&'a ManagedEngine, Option<String>)> {
        engine_update::target_for_update(engines, set, "llama", "linux-x64", "cpu", "0.28.0")
    }
    let (target, message) = pick(&engines, &set).unwrap();
    assert_eq!((target.version.as_str(), message), ("b1", None), "pas de choix : la version par défaut");
    engine_update::write_choice(&engines, "llama", Some("b2")).unwrap();
    let (target, message) = pick(&engines, &set).unwrap();
    assert_eq!((target.version.as_str(), message), ("b2", None), "choix gardé");
    // Le nouveau manifeste n'a plus b2, et sa version par défaut est b9.
    let next = managed::parse_engines(
        &json!({"llama": {"lifecycle": "Server", "version": "b9", "tag": "b9", "label": "b9 (v2)", "files": files("llama-b9.zip"),
                          "catalogue": [item("b3")]}}),
        managed::KNOWN_ENGINES,
    );
    let (target, message) = pick(&engines, &next).unwrap();
    assert_eq!(target.version, "b9");
    assert_eq!(message.as_deref(), Some("b2 n'est plus au catalogue de 0.28.0 : retour à la version par défaut b9 (v2)"));
    assert_eq!(engine_update::read_choice(&engines, "llama"), None, "le choix sans objet est effacé");
    // Un moteur absent du manifeste : rien.
    assert!(engine_update::target_for_update(&engines, &Engines::default(), "llama", "linux-x64", "cpu", "0.28.0").is_none());
    // Les autres moteurs gardent leur choix.
    engine_update::write_choice(&engines, "llama", Some("b3")).unwrap();
    engine_update::write_choice(&engines, "whisper", Some("v1.9.5")).unwrap();
    engine_update::write_choice(&engines, "llama", None).unwrap();
    assert_eq!(engine_update::read_choice(&engines, "whisper").as_deref(), Some("v1.9.5"));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn every_file_of_a_managed_folder_is_checked_before_launch_and_an_old_mark_is_upgraded() {
    let (engines, _) = with_b1_in_service("lancement");
    let folder = engines.join("llama/b1-cpu");
    assert_eq!(engine_update::verify_folder(&folder, "llama-server", "llama.cpp"), Ok(()));
    // Bibliothèque modifiée, supprimée, exécutable ajouté : le lancement est refusé, avec le message à traduire.
    let expected = "llama.cpp b1 a été modifié depuis son installation : réinstalle-le ({carte:install-etat-de-linstallation})";
    assert!(expected.contains(engine_update::MODIFIED_MARKER) && engine_update::MODIFIED.contains(engine_update::MODIFIED_MARKER));
    std::fs::write(folder.join("libggml.so"), b"autre").unwrap();
    assert_eq!(engine_update::verify_folder(&folder, "llama-server", "llama.cpp").unwrap_err(), expected);
    std::fs::write(folder.join("libggml.so"), b"bibliotheque").unwrap();
    assert_eq!(engine_update::verify_folder(&folder, "llama-server", "llama.cpp"), Ok(()));
    std::fs::remove_file(folder.join("libggml.so")).unwrap();
    assert_eq!(engine_update::verify_folder(&folder, "llama-server", "llama.cpp").unwrap_err(), expected);
    std::fs::write(folder.join("libggml.so"), b"bibliotheque").unwrap();
    std::fs::write(folder.join("ajoute.dll"), b"x").unwrap();
    assert_eq!(engine_update::verify_folder(&folder, "llama-server", "llama.cpp").unwrap_err(), expected);
    std::fs::remove_file(folder.join("ajoute.dll")).unwrap();
    std::fs::write(folder.join("LISEZMOI.txt"), b"x").unwrap();
    assert_eq!(
        engine_update::verify_folder(&folder, "llama-server", "llama.cpp"),
        Ok(()),
        "un fichier non exécutable ajouté ne bloque pas"
    );
    std::fs::write(folder.join("llama-server"), b"programme modifie").unwrap();
    assert_eq!(engine_update::verify_folder(&folder, "llama-server", "llama.cpp").unwrap_err(), expected);

    // Ancienne marque (programme seulement) : acceptée si le programme est conforme, puis réécrite au nouveau format.
    let old = engines.join("llama/b0-cpu");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("llama-server"), b"vieux").unwrap();
    let program_sum: String = Sha256::digest(b"vieux").iter().map(|b| format!("{b:02x}")).collect();
    let mark = |extra: &str| {
        std::fs::write(old.join(".scriibe-verifie.json"), format!(r#"{{"zip":"{}","programme":"{program_sum}"{extra}}}"#, sum())).unwrap()
    };
    mark("");
    assert_eq!(engine_update::verify_folder(&old, "llama-server", "llama.cpp"), Ok(()));
    let upgraded: Value = serde_json::from_str(&std::fs::read_to_string(old.join(".scriibe-verifie.json")).unwrap()).unwrap();
    assert!(upgraded["fichiers"]["llama-server"]["sha256"].is_string(), "réécrite au nouveau format : {upgraded}");
    std::fs::write(old.join("llama-server"), b"change").unwrap();
    assert!(engine_update::verify_folder(&old, "llama-server", "llama.cpp").is_err());
    // Dossier versionné sans marque (supprimée) ou marque illisible : refus (relecture C3, M2).
    let none = engines.join("llama/b00-cpu");
    std::fs::create_dir_all(&none).unwrap();
    std::fs::write(none.join("llama-server"), b"x").unwrap();
    assert!(engine_update::verify_folder(&none, "llama-server", "llama.cpp").is_err());
    std::fs::write(none.join(".scriibe-verifie.json"), b"{ tronque").unwrap();
    assert!(engine_update::verify_folder(&none, "llama-server", "llama.cpp").is_err());
    // Ancien rangement (dossier au nom non versionné, d'avant les moteurs gérés) : pas jugé, jamais bloqué.
    let legacy = engines.join("llama");
    assert_eq!(engine_update::verify_folder(&legacy, "llama-server", "llama.cpp"), Ok(()));
    let _ = std::fs::remove_dir_all(engines);
}

#[test]
fn each_version_shows_its_state_on_this_computer() {
    let (engines, set) = with_b1_in_service("etats");
    let listed: Vec<managed::ListedVersion> = set
        .versions("llama")
        .iter()
        .enumerate()
        .map(|(i, e)| managed::ListedVersion {
            version: e.version.clone(),
            label: e.label.clone(),
            is_default: i == 0,
            recommended: false,
            unverified: false,
        })
        .collect();
    let states = |engines: &Path| {
        engine_update::version_states(engines, "llama", "cpu", "llama-server", &listed).into_iter().map(|(_, s)| s).collect::<Vec<_>>()
    };
    assert_eq!(states(&engines), ["in-service", "to-download", "to-download"]);
    install(&engines, &set, "b2", &world(), &Calls::default()).unwrap();
    assert_eq!(states(&engines), ["in-service", "installed", "to-download"]);
    put(&engines, &set, "b2", false, &world(), &Calls::default()).unwrap().unwrap();
    assert_eq!(states(&engines), ["previous", "in-service", "to-download"]);
    // Une « précédente » d'avant les marques ne peut pas servir au retour : la carte la dit à télécharger, pas « gardée ».
    let mark = engines.join("llama/b1-cpu/.scriibe-verifie.json");
    let kept = std::fs::read(&mark).unwrap();
    std::fs::remove_file(&mark).unwrap();
    assert_eq!(states(&engines), ["to-download", "in-service", "to-download"]);
    std::fs::write(&mark, kept).unwrap();
    assert_eq!(states(&engines), ["previous", "in-service", "to-download"]);
    let _ = std::fs::remove_dir_all(engines);
}

/// Les messages que Rust produit sont des modèles avec valeurs, traduits par la page (`langues/*/interface.json`, même texte).
#[test]
fn the_new_messages_are_templates_the_page_can_translate() {
    for table in [include_str!("../../../langues/en/interface.json"), include_str!("../../../langues/es/interface.json")] {
        for template in [engine_update::MODIFIED, engine_update::NO_SPACE] {
            assert!(table.contains(&format!("{}:", serde_json::to_string(template).unwrap())), "modèle absent : {template}");
        }
    }
}

/// Essai réel du 15/12 (C3 tâche 8) : un moteur installé avant les marques (whisper b5907 du 30/11) était refusé sans réparation.
/// La page le montre « à réinstaller » ; « Réinstaller » le retélécharge, le marque, et le lance de nouveau.
#[test]
fn an_engine_in_service_that_is_refused_can_be_reinstalled_and_a_healthy_one_is_left_alone() {
    let (engines, set) = with_b1_in_service("reinstaller");
    let listed: Vec<managed::ListedVersion> = set
        .versions("llama")
        .iter()
        .enumerate()
        .map(|(i, e)| managed::ListedVersion {
            version: e.version.clone(),
            label: e.label.clone(),
            is_default: i == 0,
            recommended: false,
            unverified: false,
        })
        .collect();
    let state = |engines: &Path| engine_update::version_states(engines, "llama", "cpu", "llama-server", &listed)[0].1;
    let repair = |w: &World, calls: &Calls| {
        let log = MemoryLog::default();
        run(w, calls, &log, |io, free| {
            engine_update::repair_in_service(&engines, &engine(&set, "b1"), "linux-x64", "cpu", "llama-server", free, io)
        })
    };
    // Sain : rien n'est téléchargé.
    let calls = Calls::default();
    assert_eq!(state(&engines), "in-service");
    assert_eq!(repair(&world(), &calls), Ok(false));
    assert_eq!(*calls.fetched.borrow(), 0);
    // Sans marque (installé avant les marques) : refusé, donc « damaged » ; mauvaise somme : rien ne change.
    let mark = engines.join("llama/b1-cpu/.scriibe-verifie.json");
    std::fs::remove_file(&mark).unwrap();
    assert_eq!(state(&engines), "damaged");
    let bad = World { fetch: Ok(b"pas le zip".to_vec()), ..world() };
    assert!(repair(&bad, &Calls::default()).is_err());
    assert_eq!(state(&engines), "damaged", "somme fausse : le dossier refusé reste tel quel");
    assert!(tree(&engines).iter().all(|n| !n.starts_with(".essai")), "pas de dossier d'essai laissé");
    // Réinstallé : marque posée, le serveur a été arrêté, la version reste en service.
    let calls = Calls::default();
    assert_eq!(repair(&world(), &calls), Ok(true));
    assert_eq!(*calls.stopped.borrow(), 1);
    assert_eq!(state(&engines), "in-service");
    assert_eq!(engine_update::verify_folder(&engines.join("llama/b1-cpu"), "llama-server", "llama.cpp"), Ok(()));
    assert_eq!(current(&engines).as_deref(), Some("b1-cpu"));
    // Une version qui n'est pas en service n'est jamais « réparée ».
    let log = MemoryLog::default();
    let other = run(&world(), &Calls::default(), &log, |io, free| {
        engine_update::repair_in_service(&engines, &engine(&set, "b2"), "linux-x64", "cpu", "llama-server", free, io)
    });
    assert_eq!(other, Ok(false));
    let _ = std::fs::remove_dir_all(engines);
}
