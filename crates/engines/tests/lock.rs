//! `engines.lock.json` (lot 3, tâche 17) : ce que la CI recopie et vérifie, et dont `tools/signer_manifeste.sh` tire le bloc `engines` du
//! manifeste. Le verrou doit être lu sans rien ignorer par le code de la tâche 14, et ses options obligatoires suivre celles du code.

use scriibe_engines::llama::REQUIRED_OPTIONS;
use scriibe_engines::managed::{self, KNOWN_ENGINES, SYSTEMS};
use serde_json::{json, Value};

fn lock() -> Value {
    serde_json::from_str(include_str!("../../../engines.lock.json")).expect("engines.lock.json illisible")
}

/// Le bloc `engines` du manifeste, comme le fabrique `tools/engines_manifeste.jq` : tailles et sommes recalculées (ici factices pour les
/// fichiers compilés par la CI), champs de la CI (`from`, `workflow`, `source`, `commit`, `upstream`) laissés de côté.
fn as_manifest(lock: &Value) -> Value {
    let mut engines = serde_json::Map::new();
    for (id, engine) in lock["engines"].as_object().unwrap() {
        let mut files = serde_json::Map::new();
        for (system, variants) in engine["files"].as_object().unwrap() {
            let mut out = serde_json::Map::new();
            for (variant, file) in variants.as_object().unwrap() {
                let mut entry = json!({"name": file["name"], "size": file["size"].as_u64().unwrap_or(1), "sha256": file["sha256"].as_str().unwrap_or(&"0".repeat(64))});
                for key in ["root", "requiredOptions"] {
                    if !file[key].is_null() {
                        entry[key] = file[key].clone();
                    }
                }
                out.insert(variant.clone(), entry);
            }
            files.insert(system.clone(), Value::Object(out));
        }
        engines.insert(id.clone(), json!({"lifecycle": engine["lifecycle"], "version": engine["version"], "files": files}));
    }
    Value::Object(engines)
}

#[test]
fn the_lock_is_read_by_the_manifest_code_without_ignoring_anything() {
    let parsed = managed::parse_engines(&as_manifest(&lock()), KNOWN_ENGINES);
    assert!(parsed.ignored.is_empty(), "{:?}", parsed.ignored);
    for id in ["whisper", "llama"] {
        let engine = parsed.get(id).unwrap_or_else(|| panic!("{id} absent"));
        for system in SYSTEMS {
            assert!(!engine.variants(system).is_empty(), "{id} : aucun fichier pour {system}");
        }
        assert!(managed::folder_name(&engine.version, "cpu").is_some(), "{id} : version {} refusée (pas de tiret)", engine.version);
    }
    assert_eq!(parsed.get("llama").unwrap().variants("windows-x64"), ["cpu", "vulkan"], "Vulkan reste proposé sous Windows");
    assert_eq!(parsed.get("whisper").unwrap().file("windows-x64", "cpu").unwrap().root.as_deref(), Some("Release"));
    // Tâche 5 : whisper.cpp CUDA 12.4 (bêta) à côté du processeur, officiel, épinglé, jamais en tête (la variante par défaut reste `cpu`).
    let whisper = parsed.get("whisper").unwrap();
    assert_eq!(whisper.variants("windows-x64"), ["cpu", "cuda"]);
    let cuda = whisper.file("windows-x64", "cuda").unwrap();
    assert_eq!((cuda.name.as_str(), cuda.root.as_deref()), ("whisper-bin-win-cuda-12.4.0-x64.zip", Some("Release")));
    assert_eq!(managed::folder_name(&whisper.version, "cuda").as_deref(), Some("b5907-cuda"), "dossier séparé de celui de llama.cpp");
}

#[test]
fn every_file_says_where_it_comes_from_and_how_it_is_checked() {
    let lock = lock();
    assert_eq!(lock["format"], 1);
    let mut names = Vec::new();
    for (id, engine) in lock["engines"].as_object().unwrap() {
        assert!(engine["upstream"].as_str().is_some_and(|u| u.starts_with("ggml-org/")), "{id} : dépôt d'origine");
        for (system, variants) in engine["files"].as_object().unwrap() {
            for (variant, file) in variants.as_object().unwrap() {
                let at = format!("{id} {system} {variant}");
                names.push(file["name"].as_str().unwrap().to_string());
                match file["from"].as_str() {
                    Some("ggml-org") => {
                        assert!(file["size"].as_u64().unwrap() > 0, "{at} : taille épinglée");
                        assert!(managed::parse_sha256(file["sha256"].as_str().unwrap()).is_some(), "{at} : SHA-256 épinglé");
                    }
                    Some("ci") => {
                        assert_eq!(
                            file["workflow"], "release-moteurs.yml",
                            "{at} : le workflow des moteurs, jamais celui de l'application"
                        );
                        if id == "whisper" {
                            assert_eq!(
                                engine["commit"].as_str().map(str::len),
                                Some(40),
                                "{at} : whisper-server compilé depuis un commit épinglé"
                            );
                        } else {
                            let source = &file["source"];
                            assert!(source["size"].as_u64().unwrap() > 0, "{at} : archive d'origine épinglée");
                            assert!(managed::parse_sha256(source["sha256"].as_str().unwrap()).is_some(), "{at} : SHA-256 de l'archive");
                        }
                    }
                    other => panic!("{at} : origine « {other:?} » inconnue"),
                }
                assert!(!file["requiredOptions"].as_array().unwrap().is_empty(), "{at} : options obligatoires");
            }
        }
    }
    let count = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), count, "deux fichiers du verrou portent le même nom de zip");
}

#[test]
fn llama_required_options_in_the_lock_are_those_of_the_code() {
    let lock = lock();
    let mut seen = 0;
    for variants in lock["engines"]["llama"]["files"].as_object().unwrap().values() {
        for file in variants.as_object().unwrap().values() {
            let options: Vec<&str> = file["requiredOptions"].as_array().unwrap().iter().map(|o| o.as_str().unwrap()).collect();
            assert_eq!(options, REQUIRED_OPTIONS, "{} : le verrou et llama.rs::REQUIRED_OPTIONS doivent rester identiques", file["name"]);
            seen += 1;
        }
    }
    assert_eq!(seen, 4, "cpu et Vulkan (Windows), processeur (Linux), Metal (Mac)");
}
