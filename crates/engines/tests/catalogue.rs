//! Le catalogue du manifeste (versions des moteurs, tâche 2 du chantier C3) : lecture, règles d'installation et somme vérifiée.
//! Les cas du verrou lui-même (format 2, scripts) sont dans `lock.rs`.

use scriibe_engines::engine_update::{self, Io};
use scriibe_engines::managed::{self, EngineFile, ManagedEngine};
use scriibe_engines::runtime::MemoryLog;
use scriibe_engines::trial::TrialError;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

const ZIP: &[u8] = b"zip du moteur";

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-catalogue-{name}-{}", std::process::id()));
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

fn item(version: &str, label: &str) -> Value {
    json!({"version": version, "tag": version, "upstream": "ggml-org/llama.cpp", "label": label, "added": "2026-12-14", "files": files(&format!("llama-{version}.zip"))})
}

/// Un manifeste dont `llama` a une version par défaut (`b1`) et une version au catalogue (`b2`), toutes deux décrites par `ZIP`.
fn manifest() -> Value {
    json!({"llama": {"lifecycle": "Server", "version": "b1", "tag": "b1", "upstream": "ggml-org/llama.cpp", "label": "b1",
                     "files": files("llama-b1.zip"), "catalogue": [item("b2", "b2 (v9)")]}})
}

#[test]
fn the_default_version_stays_on_top_and_the_catalogue_comes_after() {
    let parsed = managed::parse_engines(&manifest(), managed::KNOWN_ENGINES);
    assert!(parsed.ignored.is_empty(), "{:?}", parsed.ignored);
    assert_eq!(parsed.list.len(), 1, "l'étape de mise à jour ne parcourt que la version par défaut");
    assert_eq!(parsed.get("llama").unwrap().version, "b1");
    assert_eq!(parsed.versions("llama").iter().map(|v| v.version.as_str()).collect::<Vec<_>>(), ["b1", "b2"]);
    let chosen = parsed.version("llama", "b2").unwrap();
    assert_eq!((chosen.label.as_str(), chosen.tag.as_str(), chosen.added.as_deref()), ("b2 (v9)", "b2", Some("2026-12-14")));
    assert_eq!(chosen.upstream.as_deref(), Some("ggml-org/llama.cpp"));
    assert!(parsed.version("llama", "b3").is_none(), "R1 : une version absente du manifeste n'est pas installable");
    // Un manifeste d'avant le catalogue (sans tag, label ni catalogue) se lit comme avant : étiquette et libellé = version.
    let old = json!({"llama": {"lifecycle": "Server", "version": "b1", "files": files("llama-b1.zip")}});
    let parsed = managed::parse_engines(&old, managed::KNOWN_ENGINES);
    let only = parsed.get("llama").unwrap();
    assert!(parsed.ignored.is_empty() && parsed.catalogue.is_empty());
    assert_eq!((only.tag.as_str(), only.label.as_str(), only.upstream.as_deref(), only.recommended), ("b1", "b1", None, false));
}

#[test]
fn an_unreadable_duplicate_or_misplaced_catalogue_entry_is_ignored_with_its_reason_and_the_default_stays() {
    let mut m = manifest();
    let catalogue = m["llama"]["catalogue"].as_array_mut().unwrap();
    catalogue.push(item("b1", "doublon de la version par défaut"));
    catalogue.push(item("b2", "doublon dans le catalogue"));
    let mut other = item("b3", "autre dépôt");
    other["upstream"] = json!("evil/llama.cpp");
    catalogue.push(other);
    let mut recommended = item("b4", "recommandée au mauvais endroit");
    recommended["recommended"] = json!({"date": "2026-12-14", "by": "benchmark-ia-locale", "note": "x"});
    catalogue.push(recommended);
    catalogue.push(json!({"version": "b5-bad", "files": files("llama-b5.zip")}));
    catalogue.push(json!("pas un objet"));
    let parsed = managed::parse_engines(&m, managed::KNOWN_ENGINES);
    assert_eq!(parsed.versions("llama").iter().map(|v| v.version.as_str()).collect::<Vec<_>>(), ["b1", "b2"]);
    assert_eq!(parsed.ignored.len(), 6, "{:?}", parsed.ignored);
    assert!(parsed.ignored.iter().any(|r| r.contains("« b3 »") && r.contains("liste acceptée")), "{:?}", parsed.ignored);
    assert!(parsed.ignored.iter().any(|r| r.contains("« b4 »") && r.contains("recommandée")), "{:?}", parsed.ignored);
    // Un catalogue qui n'est pas une liste est ignoré en bloc ; la version par défaut reste.
    m["llama"]["catalogue"] = json!({"b2": {}});
    let parsed = managed::parse_engines(&m, managed::KNOWN_ENGINES);
    assert_eq!((parsed.catalogue.len(), parsed.list.len(), parsed.ignored.len()), (0, 1, 1));
}

#[test]
fn only_the_default_version_can_carry_the_recommended_mark() {
    let mut m = manifest();
    m["llama"]["recommended"] = json!({"date": "2026-12-14", "by": "benchmark-ia-locale", "note": "banc du 14/12"});
    let parsed = managed::parse_engines(&m, managed::KNOWN_ENGINES);
    assert_eq!(
        parsed.versions("llama").iter().map(|v| (v.version.as_str(), v.recommended)).collect::<Vec<_>>(),
        [("b1", true), ("b2", false)]
    );
    m["llama"]["recommended"] = Value::Null;
    let parsed = managed::parse_engines(&m, managed::KNOWN_ENGINES);
    assert!(parsed.versions("llama").iter().all(|v| !v.recommended), "absente tant que le banc n'a pas parlé");
}

#[test]
fn the_engine_card_names_the_version_in_service_and_its_place_in_the_catalogue() {
    // Le catalogue livré (verrou embarqué) : la version par défaut d'abord ; llama.cpp la recommande depuis le banc du moteur.
    let llama = managed::embedded_versions("llama");
    assert!(
        llama.len() >= 2
            && llama[0].is_default
            && llama[1..].iter().all(|v| !v.is_default)
            && llama[0].recommended
            && llama[1..].iter().all(|v| !v.recommended)
    );
    assert_eq!(llama.iter().find(|v| v.version == "b12977").map(|v| v.label.as_str()), Some("b12977 (v1.1.1)"));
    assert!(managed::embedded_versions("inconnu").is_empty());
    let engine = |version: &str| {
        let folder = format!("{version}-metal");
        managed::annotate(managed::describe(Some(&(PathBuf::from("/e/llama-server"), managed::Origin::Managed)), Some(&folder)), "llama")
    };
    let default = &llama[0].version;
    assert_eq!((engine(default)["role"].as_str(), engine(default)["label"].as_str()), (Some("recommended"), Some(llama[0].label.as_str())));
    assert_eq!(engine("b12977")["role"], "catalogue");
    assert_eq!(
        (engine("b1")["role"].clone(), engine("b1")["label"].clone()),
        (Value::Null, Value::Null),
        "version qui n'est plus au catalogue"
    );
    assert_eq!(engine("b12977")["variant"], "metal");
    // Un moteur du système n'a ni libellé ni rôle : l'écran dit « version non vérifiée par Scriibe ».
    let system =
        managed::annotate(managed::describe(Some(&(PathBuf::from("/usr/bin/llama-server"), managed::Origin::System)), None), "llama");
    assert_eq!((system["origin"].as_str(), system["version"].clone(), system.get("role")), (Some("system"), Value::Null, None));
}

type Calls = (RefCell<u32>, RefCell<Vec<PathBuf>>);

fn prepare_with(
    engines: &Path,
    entry: &ManagedEngine,
    calls: &Calls,
    fetch: Vec<u8>,
    log: &MemoryLog,
) -> Result<Option<engine_update::Prepared>, String> {
    let fetch_fn = |_: &EngineFile| Ok(fetch.clone());
    let extract_fn = |_: &[u8], dest: &Path, _: Option<&str>| {
        *calls.0.borrow_mut() += 1;
        std::fs::write(dest.join("llama-server"), b"programme").map_err(|e| e.to_string())
    };
    let stop_fn = |_: &str| -> Result<(), String> { Ok(()) };
    let trial_fn = |_: &str, program: &Path, _: &EngineFile| -> Result<(), TrialError> {
        calls.1.borrow_mut().push(program.to_path_buf());
        Ok(())
    };
    let io = Io { fetch: &fetch_fn, extract: &extract_fn, stop_running: &stop_fn, trial: &trial_fn, log };
    engine_update::prepare(engines, entry, "linux-x64", "cpu", "llama-server", "0.27.0", &io)
}

/// R2 : un binaire dont la somme ne correspond pas n'est jamais exécuté, pour une version du catalogue comme pour la version par défaut.
/// Le zip est refusé **avant toute décompression** : ni dossier versionné ni dossier d'essai, rien n'est essayé (le programme n'est jamais
/// lancé), `actuels.json` ne bouge pas. Un programme modifié après l'installation n'est plus jugé vérifié.
#[test]
fn a_catalogue_version_whose_sum_does_not_match_is_never_extracted_nor_executed() {
    let parsed = managed::parse_engines(&manifest(), managed::KNOWN_ENGINES);
    let chosen = parsed.version("llama", "b2").expect("la version du catalogue est installable").clone();
    let engines = temp("somme");
    managed::write_current(&engines, "llama", "b1-cpu").unwrap();
    let before = std::fs::read_to_string(engines.join(scriibe_engines::fs::CURRENT_ENGINES_FILE)).unwrap();
    let log = MemoryLog::default();
    let reversed: Vec<u8> = ZIP.iter().rev().copied().collect();
    for (fetch, why) in [(b"zip modifie!!".to_vec(), "SHA-256"), (b"court".to_vec(), "taille"), (reversed, "SHA-256")] {
        let calls: Calls = (RefCell::new(0), RefCell::new(Vec::new()));
        let err = prepare_with(&engines, &chosen, &calls, fetch, &log).unwrap_err();
        assert!(err.contains(why), "{err}");
        assert_eq!((*calls.0.borrow(), calls.1.borrow().len()), (0, 0), "{why} : rien de décompressé, rien d'exécuté");
        assert!(!engines.join("llama/b2-cpu").exists() && !engines.join("llama/.essai-b2-cpu").exists(), "{why} : aucun dossier");
        assert_eq!(
            std::fs::read_to_string(engines.join(scriibe_engines::fs::CURRENT_ENGINES_FILE)).unwrap(),
            before,
            "{why} : la version en service ne change pas"
        );
    }
    // Le bon zip passe l'essai ; le programme décompressé n'est cru que tant que sa somme est celle de la marque.
    let calls: Calls = (RefCell::new(0), RefCell::new(Vec::new()));
    prepare_with(&engines, &chosen, &calls, ZIP.to_vec(), &log).unwrap().expect("préparée");
    assert_eq!((*calls.0.borrow(), calls.1.borrow().len()), (1, 1));
    let folder = engines.join("llama/b2-cpu");
    let file = chosen.file("linux-x64", "cpu").unwrap();
    assert!(engine_update::is_verified(&folder, "llama-server", file));
    std::fs::write(folder.join("llama-server"), b"autre programme").unwrap();
    assert!(!engine_update::is_verified(&folder, "llama-server", file), "programme modifié : plus jugé vérifié");
    let _ = std::fs::remove_dir_all(engines);
}
