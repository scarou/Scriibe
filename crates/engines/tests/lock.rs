//! `engines.lock.json` (format 2 : une version par défaut et un catalogue par moteur) : ce que la CI recopie et vérifie, et dont
//! `tools/signer_manifeste.sh` tire le bloc `engines` du manifeste. Le verrou doit être lu sans rien ignorer par le code des moteurs
//! gérés, ses options obligatoires suivre celles du code, et le manifeste qui en sort rester lisible par une 0.26 (sans catalogue).

use scriibe_engines::llama::REQUIRED_OPTIONS;
use scriibe_engines::managed::{self, KNOWN_ENGINES, SYSTEMS, UPSTREAMS};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

fn lock() -> Value {
    serde_json::from_str(include_str!("../../../engines.lock.json")).expect("engines.lock.json illisible")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Les versions d'un moteur du verrou : la version par défaut, puis celles du catalogue.
fn versions(engine: &Value) -> Vec<&Value> {
    std::iter::once(engine).chain(engine["catalogue"].as_array().into_iter().flatten()).collect()
}

/// Les fichiers d'une version, avec leur identité (`moteur système variante`).
fn files<'a>(id: &str, version: &'a Value) -> Vec<(String, &'a Value)> {
    let mut out = Vec::new();
    for (system, variants) in version["files"].as_object().unwrap() {
        for (variant, file) in variants.as_object().unwrap() {
            out.push((format!("{id} {} {system} {variant}", version["version"].as_str().unwrap()), file));
        }
    }
    out
}

/// Les fichiers de un moteur sous forme de manifeste : tailles et sommes recalculées (ici factices pour ceux que compile la CI), champs de
/// la CI (`from`, `asset`, `workflow`, `source`, `commit`) laissés de côté.
fn manifest_files(version: &Value) -> Value {
    let mut out = serde_json::Map::new();
    for (system, variants) in version["files"].as_object().unwrap() {
        let mut by_variant = serde_json::Map::new();
        for (variant, file) in variants.as_object().unwrap() {
            let mut entry = json!({"name": file["name"], "size": file["size"].as_u64().unwrap_or(1), "sha256": file["sha256"].as_str().unwrap_or(&"0".repeat(64))});
            for key in ["root", "requiredOptions"] {
                if !file[key].is_null() {
                    entry[key] = file[key].clone();
                }
            }
            by_variant.insert(variant.clone(), entry);
        }
        out.insert(system.clone(), Value::Object(by_variant));
    }
    Value::Object(out)
}

/// Le bloc `engines` du manifeste, comme le fabrique `tools/engines_manifeste.jq`.
fn as_manifest(lock: &Value) -> Value {
    let meta = |v: &Value| {
        json!({"tag": if v["tag"].is_null() { &v["version"] } else { &v["tag"] }, "upstream": v["upstream"],
               "label": if v["label"].is_null() { &v["version"] } else { &v["label"] }})
    };
    let mut engines = serde_json::Map::new();
    for (id, engine) in lock["engines"].as_object().unwrap() {
        let mut out = json!({"lifecycle": engine["lifecycle"], "version": engine["version"]});
        out.as_object_mut().unwrap().extend(meta(engine).as_object().unwrap().clone());
        if engine["recommended"].is_object() {
            out["recommended"] = engine["recommended"].clone();
        }
        out["files"] = manifest_files(engine);
        let catalogue: Vec<Value> = engine["catalogue"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| {
                let mut item = json!({"version": v["version"]});
                item.as_object_mut().unwrap().extend(meta(v).as_object().unwrap().clone());
                if !v["added"].is_null() {
                    item["added"] = v["added"].clone();
                }
                item["files"] = manifest_files(v);
                item
            })
            .collect();
        if !catalogue.is_empty() {
            out["catalogue"] = Value::Array(catalogue);
        }
        engines.insert(id.clone(), out);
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
        for version in parsed.versions(id) {
            assert!(managed::folder_name(&version.version, "cpu").is_some(), "{id} : version {} refusée (pas de tiret)", version.version);
            assert!(
                version.upstream.is_some() && version.added.is_some() == !std::ptr::eq(version, engine),
                "{id} {} : renseignements",
                version.version
            );
        }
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
fn the_catalogue_starts_with_one_more_version_per_engine_and_installs_nothing_outside_the_manifest() {
    let parsed = managed::parse_engines(&as_manifest(&lock()), KNOWN_ENGINES);
    let ids = |id: &str| parsed.versions(id).iter().map(|v| (v.version.clone(), v.label.clone())).collect::<Vec<_>>();
    assert_eq!(
        ids("llama"),
        [
            ("b12864".into(), "b12864".into()),
            ("b12977".into(), "b12977 (v1.1.1)".into()),
            ("b13171.unsloth.fb9792b".into(), "b13171 (Unsloth)".into())
        ]
    );
    assert_eq!(ids("whisper"), [("b5907".into(), "b5907 (v1.9.6)".into()), ("b5454".into(), "b5454 (v1.9.5)".into())]);
    // R1 : une version vue ailleurs (la veille, un autre dépôt, le verrou d'une autre version) n'est ni listée ni installable.
    assert!(parsed.version("llama", "b13267").is_none() && parsed.version("llama", "b13171").is_none());
    assert!(parsed.version("llama", "b12977").is_some() && parsed.version("whisper", "b5454").is_some());
    // Tâche 6 : la build Unsloth est installable comme les autres, jamais par défaut ni recommandée, et vient de son dépôt.
    let unsloth = parsed.version("llama", "b13171.unsloth.fb9792b").expect("build Unsloth au catalogue");
    assert_eq!(unsloth.upstream.as_deref(), Some("unslothai/llama.cpp"));
    assert_eq!(unsloth.tag, "b13171-mix-fb9792b");
    assert!(!unsloth.recommended);
    assert_eq!(unsloth.variants("windows-x64"), ["cpu", "vulkan"]);
    assert_eq!(managed::folder_name(&unsloth.version, "metal").as_deref(), Some("b13171.unsloth.fb9792b-metal"));
    // Seule la version par défaut est parcourue par la mise à jour : le catalogue ne s'installe pas tout seul.
    let mut defaults: Vec<&str> = parsed.list.iter().map(|e| e.version.as_str()).collect();
    defaults.sort();
    assert_eq!(defaults, ["b12864", "b5907"]);
    assert!(parsed.get("llama").unwrap().file("windows-x64", "vulkan").is_some());
    // R3 : le banc a parlé pour llama.cpp (la version par défaut), pas pour whisper.cpp.
    let recommended: Vec<String> = parsed
        .versions("llama")
        .iter()
        .chain(parsed.versions("whisper").iter())
        .filter(|v| v.recommended)
        .map(|v| v.version.clone())
        .collect();
    assert_eq!(recommended, ["b12864"]);
}

#[test]
fn every_file_says_where_it_comes_from_and_how_it_is_checked() {
    let lock = lock();
    assert_eq!(lock["format"], 2);
    let mut names = Vec::new();
    for (id, engine) in lock["engines"].as_object().unwrap() {
        let catalogue = engine["catalogue"].as_array().unwrap_or_else(|| panic!("{id} : catalogue (même vide) attendu au format 2"));
        assert!(versions(engine).len() <= 3, "{id} : au plus 3 versions, par défaut comprise");
        let mut seen = Vec::new();
        for version in versions(engine) {
            let tag = version["version"].as_str().unwrap();
            assert!(managed::is_plain_name(tag), "{id} {tag} : identifiant sans tiret");
            assert!(!seen.contains(&tag), "{id} {tag} : version en double");
            seen.push(tag);
            let upstream = version["upstream"].as_str().unwrap_or_else(|| panic!("{id} {tag} : dépôt d'origine"));
            assert!(UPSTREAMS.contains(&upstream), "{id} {tag} : dépôt « {upstream} » hors de la liste fermée");
            assert!(version["label"].as_str().is_some_and(|l| !l.is_empty()), "{id} {tag} : libellé");
            if !std::ptr::eq(version, engine) {
                assert!(version["added"].as_str().is_some_and(|d| d.len() == 10), "{id} {tag} : date d'entrée");
                assert!(version["recommended"].is_null(), "{id} {tag} : la recommandée n'est jamais dans le catalogue (R3)");
                assert!(version["tag"].as_str().is_some_and(managed::is_tag), "{id} {tag} : étiquette amont");
            }
            for (at, file) in files(id, version) {
                names.push(file["name"].as_str().unwrap().to_string());
                match file["from"].as_str() {
                    Some("upstream") => {
                        assert!(file["size"].as_u64().unwrap() > 0, "{at} : taille épinglée");
                        assert!(managed::parse_sha256(file["sha256"].as_str().unwrap()).is_some(), "{at} : SHA-256 épinglé");
                        // Un nom amont différent du nom de la Release de Scriibe se dit (`asset`), jamais par une réécriture silencieuse.
                        assert!(
                            file["asset"].is_null() || file["asset"].as_str().is_some_and(|a| !a.contains(['/', '\\'])),
                            "{at} : asset"
                        );
                    }
                    Some("ci") => {
                        assert_eq!(
                            file["workflow"], "release-moteurs.yml",
                            "{at} : le workflow des moteurs, jamais celui de l'application"
                        );
                        if id == "whisper" {
                            assert_eq!(
                                version["commit"].as_str().map(str::len),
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
                if !std::ptr::eq(version, engine) {
                    assert!(!at.ends_with(" cuda"), "{at} : pas de variante CUDA dans le catalogue (version par défaut seulement)");
                }
            }
        }
        let _ = catalogue;
        // R3 : au plus une recommandée, et c'est la version par défaut (le haut du moteur) ; absente tant que le banc n'a pas parlé.
        assert!(engine["recommended"].is_null() || engine["recommended"]["by"] == "benchmark-ia-locale", "{id} : recommended");
    }
    let count = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), count, "deux fichiers du verrou (catalogue compris) portent le même nom de zip");
}

#[test]
fn llama_required_options_in_the_lock_are_those_of_the_code() {
    let lock = lock();
    let mut seen = 0;
    for version in versions(&lock["engines"]["llama"]) {
        for variants in version["files"].as_object().unwrap().values() {
            for file in variants.as_object().unwrap().values() {
                let options: Vec<&str> = file["requiredOptions"].as_array().unwrap().iter().map(|o| o.as_str().unwrap()).collect();
                assert_eq!(
                    options, REQUIRED_OPTIONS,
                    "{} : le verrou et llama.rs::REQUIRED_OPTIONS doivent rester identiques",
                    file["name"]
                );
                seen += 1;
            }
        }
    }
    assert_eq!(
        seen,
        4 * versions(&lock["engines"]["llama"]).len(),
        "cpu et Vulkan (Windows), processeur (Linux), Metal (Mac), par version"
    );
}

/// Ce qu'une 0.26 (sans catalogue) lit d'un moteur du manifeste : le code de `parse_engine` d'avant le catalogue, recopié tel quel
/// (version, puis par système et variante : name, size, sha256, root, requiredOptions), qui ignore tout autre champ. Le manifeste d'une
/// 0.27 est lu par la 0.26 qui fait la mise à jour (étape R15) : il doit y trouver exactement cela.
type LegacyFile = (String, String, String, u64, [u8; 32]);

fn read_like_0_26(engine: &Value) -> Result<(String, Vec<LegacyFile>), String> {
    let version = engine["version"].as_str().filter(|v| managed::is_plain_name(v)).ok_or("version")?;
    let mut files = Vec::new();
    for &system in SYSTEMS {
        let Some(variants) = engine["files"][system].as_object() else { continue };
        for (variant, file) in variants {
            let name = file["name"].as_str().filter(|n| !n.is_empty() && !n.contains(['/', '\\'])).ok_or("nom")?;
            let size = file["size"].as_u64().filter(|&s| s > 0).ok_or("taille")?;
            let sha = managed::parse_sha256(file["sha256"].as_str().ok_or("somme")?).ok_or("somme illisible")?;
            if !(file["root"].is_null() || file["root"].is_string())
                || !(file["requiredOptions"].is_null() || file["requiredOptions"].is_array())
            {
                return Err("champ".into());
            }
            files.push((system.to_string(), variant.clone(), name.to_string(), size, sha));
        }
    }
    Ok((version.to_string(), files))
}

#[test]
fn a_0_27_manifest_is_still_read_by_the_0_26_code_which_ignores_the_catalogue() {
    let manifest = as_manifest(&lock());
    for (id, engine) in manifest.as_object().unwrap() {
        assert!(engine["catalogue"].is_array(), "{id} : le manifeste de la 0.27 porte le catalogue");
        let (version, files) = read_like_0_26(engine).unwrap_or_else(|e| panic!("{id} : la 0.26 n'y lit plus rien ({e})"));
        // Le haut du moteur est la version par défaut, comme avant : la 0.26 installe celle-là, jamais une du catalogue.
        assert_eq!(version, lock()["engines"][id]["version"].as_str().unwrap());
        assert!(!files.is_empty());
        assert!(files.iter().all(|(_, _, name, _, _)| !name.contains(&engine["catalogue"][0]["version"].as_str().unwrap().to_string())));
    }
}

/// `jq` (celui de la CI) donne le même bloc `engines` que la copie écrite ici : ce test garde `tools/engines_manifeste.jq` et le code
/// d'accord. Sans `jq` sur le poste, le test passe son tour (la CI en a un).
#[test]
fn the_real_jq_filter_gives_the_manifest_the_code_expects() {
    let root = repo_root();
    let lock = lock();
    let mut sums = serde_json::Map::new();
    for engine in lock["engines"].as_object().unwrap().values() {
        for version in versions(engine) {
            for (_, file) in files("", version) {
                sums.insert(
                    file["name"].as_str().unwrap().to_string(),
                    json!({"size": file["size"].as_u64().unwrap_or(1), "sha256": file["sha256"].as_str().unwrap_or(&"0".repeat(64))}),
                );
            }
        }
    }
    let Ok(out) = Command::new("jq")
        .args(["-c", "--argjson", "sums", &Value::Object(sums).to_string(), "-f"])
        .arg(root.join("tools/engines_manifeste.jq"))
        .arg(root.join("engines.lock.json"))
        .output()
    else {
        eprintln!("jq absent : test passé");
        return;
    };
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let got: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(got, as_manifest(&lock), "tools/engines_manifeste.jq et la copie de ce test ont divergé");
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-lock-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Lance `tools/ajouter_version_moteur.sh` sur un verrou copié, avec une release lue dans un fichier (aucun réseau). `None` : bash ou jq
/// manquent.
fn add_version(lock_file: &Path, args: &[&str], release: &str, commit: &str) -> Option<std::process::Output> {
    let mut command = Command::new("bash");
    command
        .arg(repo_root().join("tools/ajouter_version_moteur.sh"))
        .args(args)
        .env("LOCK", lock_file)
        .env("SCRIIBE_RELEASE_JSON", repo_root().join("crates/engines/tests/data").join(release))
        .env("SCRIIBE_COMMIT", commit)
        .env("SCRIIBE_DATE", "2026-12-14");
    if Command::new("jq").arg("--version").output().is_err() {
        eprintln!("jq absent : test passé");
        return None;
    }
    command.output().ok()
}

/// Le verrou du dépôt sans le catalogue : le point de départ de l'ajout d'une version.
fn lock_without_catalogue(dir: &Path) -> PathBuf {
    let mut lock = lock();
    for engine in lock["engines"].as_object_mut().unwrap().values_mut() {
        engine["catalogue"] = json!([]);
    }
    let path = dir.join("engines.lock.json");
    std::fs::write(&path, serde_json::to_string_pretty(&lock).unwrap()).unwrap();
    path
}

const WHISPER_B5454_COMMIT: &str = "d1be6fde11ac6e0407606b4e42fe72d34add8037";

#[test]
#[cfg_attr(windows, ignore = "scripts de maintenance Mac et Linux ; « bash » y désigne celui de WSL")]
fn the_add_script_writes_the_catalogue_entries_of_the_lock_from_the_github_data_alone() {
    let dir = temp_dir("ajout");
    let path = lock_without_catalogue(&dir);
    for (args, release, commit) in [
        (["llama", "ggml-org/llama.cpp", "b12977", "b12977 (v1.1.1)"], "release_llama_b12977.json", ""),
        (["whisper", "ggml-org/whisper.cpp", "b5454", "b5454 (v1.9.5)"], "release_whisper_b5454.json", WHISPER_B5454_COMMIT),
        // Tâche 6 : Unsloth, libellé par défaut « bNNNN (Unsloth) », identifiant sans tiret.
        (["llama", "unslothai/llama.cpp", "b13171-mix-fb9792b", "b13171-mix-fb9792b"], "release_llama_unsloth_b13171.json", ""),
    ] {
        let Some(out) = add_version(&path, &args, release, commit) else { return };
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }
    // Le résultat reste dans le dossier temporaire de cargo (target/tmp) : de quoi relire ce que le script a écrit.
    let _ = std::fs::copy(&path, Path::new(env!("CARGO_TARGET_TMPDIR")).join("engines.lock.genere.json"));
    let made: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    // Ce qu'écrit le script (lu sur GitHub, rien téléchargé) est ce qui est au verrou du dépôt.
    assert_eq!(made, lock(), "engines.lock.json n'est plus ce que produit tools/ajouter_version_moteur.sh");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
#[cfg_attr(windows, ignore = "scripts de maintenance Mac et Linux ; « bash » y désigne celui de WSL")]
fn the_add_script_refuses_what_the_catalogue_rules_forbid() {
    let dir = temp_dir("refus");
    let path = lock_without_catalogue(&dir);
    let run = |args: &[&str], release: &str| add_version(&path, args, release, WHISPER_B5454_COMMIT);
    let Some(out) = run(&["llama", "ggml-org/llama.cpp", "b12977"], "release_llama_b12977.json") else { return };
    assert!(out.status.success());
    let refused = |args: &[&str], release: &str, why: &str| {
        let before = std::fs::read_to_string(&path).unwrap();
        let out = run(args, release).unwrap();
        let said = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(!out.status.success() && said.contains(why), "{args:?} : « {why} » attendu, reçu « {said} »");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "{args:?} : le verrou ne doit pas changer");
    };
    refused(&["llama", "ggml-org/llama.cpp", "b12977"], "release_llama_b12977.json", "déjà au verrou");
    refused(&["llama", "ggml-org/llama.cpp", "b12864"], "release_llama_b12977.json", "déjà au verrou");
    refused(&["llama", "ggml-org/whisper.cpp", "b1"], "release_llama_b12977.json", "couple refusé");
    refused(&["llama", "evil/llama.cpp", "b1"], "release_llama_b12977.json", "couple refusé");
    refused(&["llama", "unslothai/llama.cpp", "b13171"], "release_llama_b12977.json", "bNNNN-mix");
    refused(&["whisper", "unslothai/llama.cpp", "b13171-mix-fb9792b"], "release_llama_unsloth_b13171.json", "couple refusé");
    refused(&["llama", "unslothai/llama.cpp", "b13172-mix-fb9792b"], "release_llama_unsloth_b13171.json", "la release lue n'est pas");
    refused(&["llama", "unslothai/llama.cpp", "b13171-mix-fb9792b"], "release_llama_b12977.json", "la release lue n'est pas");
    refused(&["llama", "ggml-org/llama.cpp", "b13171-mix-fb9792b"], "release_llama_b12977.json", "pas de tiret");
    refused(&["llama", "ggml-org/llama.cpp", "b13000"], "release_llama_b12977.json", "la release lue n'est pas b13000");
    // Une release dont un fichier n'a pas de somme publiée par GitHub : refusée, jamais une somme inventée.
    let no_sum = dir.join("sans-somme.json");
    let mut release: Value =
        serde_json::from_str(&std::fs::read_to_string(repo_root().join("crates/engines/tests/data/release_whisper_b5454.json")).unwrap())
            .unwrap();
    release["assets"][0]["digest"] = Value::Null;
    std::fs::write(&no_sum, release.to_string()).unwrap();
    let before = std::fs::read_to_string(&path).unwrap();
    let out = Command::new("bash")
        .arg(repo_root().join("tools/ajouter_version_moteur.sh"))
        .args(["whisper", "ggml-org/whisper.cpp", "b5454"])
        .env("LOCK", &path)
        .env("SCRIIBE_RELEASE_JSON", &no_sum)
        .env("SCRIIBE_COMMIT", WHISPER_B5454_COMMIT)
        .output()
        .unwrap();
    assert!(
        !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("somme SHA-256"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    let _ = std::fs::remove_dir_all(dir);
}

/// Les scripts qui lisent le verrou sont au moins syntaxiquement corrects (la CI réelle ne tourne qu'à l'essai de la tâche 8) ; `shellcheck`
/// aussi quand le poste l'a.
#[test]
#[cfg_attr(windows, ignore = "scripts de maintenance Mac et Linux ; « bash » y désigne celui de WSL")]
fn the_scripts_that_read_the_lock_have_a_valid_syntax() {
    let tools = repo_root().join("tools");
    for script in ["moteurs_ci.sh", "signer_manifeste.sh", "ajouter_version_moteur.sh"] {
        let Ok(out) = Command::new("bash").arg("-n").arg(tools.join(script)).output() else { return };
        assert!(out.status.success(), "{script} : {}", String::from_utf8_lossy(&out.stderr));
        if let Ok(out) = Command::new("shellcheck").args(["-S", "error"]).arg(tools.join(script)).output() {
            assert!(out.status.success(), "{script} : {}", String::from_utf8_lossy(&out.stdout));
        }
    }
}

/// `tools/engines_lignes.jq` (lu par la CI et par le signataire) donne une ligne par fichier, catalogue compris, avec l'étiquette amont,
/// le dépôt et le commit **de la version elle-même** (jamais ceux d'une autre).
#[test]
fn the_rows_read_by_the_ci_and_the_signer_cover_the_catalogue_with_their_own_tag_and_commit() {
    let root = repo_root();
    let Ok(out) =
        Command::new("jq").args(["-c", "-f"]).arg(root.join("tools/engines_lignes.jq")).arg(root.join("engines.lock.json")).output()
    else {
        eprintln!("jq absent : test passé");
        return;
    };
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let rows: Vec<Value> = String::from_utf8_lossy(&out.stdout).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let lock = lock();
    let expected: usize =
        lock["engines"].as_object().unwrap().iter().map(|(id, e)| versions(e).iter().map(|v| files(id, v).len()).sum::<usize>()).sum();
    assert_eq!(rows.len(), expected, "une ligne par fichier du verrou, catalogue compris");
    let row = |name: &str| rows.iter().find(|r| r["name"] == name).unwrap_or_else(|| panic!("{name} absent des lignes"));
    let whisper_old = row("whisper-server-macos-arm64.zip");
    assert_eq!((whisper_old["tag"].as_str(), whisper_old["default"].as_bool()), (Some("b5907"), Some(true)));
    assert_eq!(whisper_old["commit"], "5eaee0cc9024eb9e9a99469199920c8b7f5cb9ec");
    let whisper_new = row("whisper-server-b5454-macos-arm64.zip");
    assert_eq!((whisper_new["tag"].as_str(), whisper_new["default"].as_bool()), (Some("b5454"), Some(false)));
    assert_eq!(
        whisper_new["commit"], WHISPER_B5454_COMMIT,
        "le commit d'une version du catalogue n'est pas celui de la version par défaut"
    );
    let asset = row("whisper-b5454-bin-x64.zip");
    assert_eq!(asset["asset"], "whisper-bin-x64.zip", "le nom amont diffère du nom dans la Release de Scriibe");
    let llama = row("llama-b12977-bin-win-cpu-x64.zip");
    assert_eq!((llama["tag"].as_str(), llama["upstream"].as_str()), (Some("b12977"), Some("ggml-org/llama.cpp")));
    // Tâche 6 : l'étiquette amont d'Unsloth (avec tirets) et son dépôt, pas ceux de la version par défaut ; le zip Windows garde son nom amont.
    let unsloth = row("llama-b13171.unsloth.fb9792b-bin-win-cpu-x64.zip");
    assert_eq!((unsloth["tag"].as_str(), unsloth["upstream"].as_str()), (Some("b13171-mix-fb9792b"), Some("unslothai/llama.cpp")));
    assert_eq!(unsloth["asset"], "app-b13171-mix-fb9792b-windows-x64-cpu.zip");
    let mac = row("llama-server-b13171.unsloth.fb9792b-macos-arm64.zip");
    assert_eq!(mac["source"]["name"], "llama-b13171-mix-fb9792b-bin-macos-arm64.tar.gz");
}
