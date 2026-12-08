//! Le dossier de modèles choisi (LM Studio) n'est jamais modifié : un vrai dossier temporaire, photographié avant et après tout le
//! parcours de Scriibe (liste, choix, lancement, suppression refusée, téléchargement, désinstallation). Les processus sont simulés
//! (`FakeWorld`), qui note chaque arrêt demandé.

use crate::web::hub;
use scriibe_engines::fs::RealFs;
use scriibe_engines::library::{FolderStatus, ModelLibrary, RealDirReader};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::server::EngineServer;
use scriibe_engines::testing::FakeWorld;
use scriibe_engines::whisper::WhisperLauncher;
use scriibe_platform::uninstall::{self, Effects, Env, Os};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// Chaque entrée sous `root`, sans suivre les liens : type, taille, date de modification.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, (bool, bool, u64, Option<SystemTime>)> {
    fn visit(dir: &Path, out: &mut BTreeMap<PathBuf, (bool, bool, u64, Option<SystemTime>)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path).unwrap();
            out.insert(path.clone(), (meta.is_dir(), meta.file_type().is_symlink(), meta.len(), meta.modified().ok()));
            if meta.is_dir() {
                visit(&path, out);
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, &mut out);
    out
}

/// La désinstallation sans rien toucher : chaque effet demandé est noté.
#[derive(Default)]
struct Recorder(Vec<PathBuf>);

impl Effects for Recorder {
    fn remove_startup(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn trash(&mut self, path: &Path) -> Result<(), String> {
        self.0.push(path.to_path_buf());
        Ok(())
    }
    fn remove_file(&mut self, path: &Path) -> Result<(), String> {
        self.0.push(path.to_path_buf());
        Ok(())
    }
    fn delete_keys(&mut self) -> Vec<(String, Result<bool, String>)> {
        Vec::new()
    }
    fn reset_permissions(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn remove_empty_dir(&mut self, path: &Path) -> Result<(), String> {
        self.0.push(path.to_path_buf());
        Ok(())
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

#[test]
fn scriibe_never_writes_moves_deletes_or_kills_anything_for_the_chosen_folder() {
    let base = std::env::temp_dir().join(format!("scriibe-dossier-choisi-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let data = base.join("share").join("scriibe");
    let own = crate::app::models_folder(&data);
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(data.join("settings.json"), "{}").unwrap();
    std::fs::write(own.join("ggml-small.bin"), b"small").unwrap();
    let bin = base.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    for program in ["llama-server", "whisper-server"] {
        std::fs::write(bin.join(exe(program)), b"#!/bin/sh\n").unwrap();
    }

    // Le dossier choisi, rangé comme LM Studio, avec un fichier d'un autre format et un lien en boucle.
    let chosen = base.join("lmstudio").join("models");
    let gemma_dir = chosen.join("ggml-org").join("gemma-4-E4B-it-GGUF");
    std::fs::create_dir_all(&gemma_dir).unwrap();
    let gemma = gemma_dir.join("gemma-4-E4B-it-Q4_0.gguf");
    std::fs::write(&gemma, b"GGUF-faux").unwrap();
    std::fs::write(gemma_dir.join("mtp-gemma-4-E4B-it-Q8_0.gguf"), b"GGUF-mtp").unwrap();
    let turbo = chosen.join("ggerganov").join("ggml-large-v3-turbo-q8_0.bin");
    std::fs::create_dir_all(turbo.parent().unwrap()).unwrap();
    std::fs::write(&turbo, b"lmgg").unwrap();
    std::fs::write(chosen.join("silero_vad.onnx"), b"onnx").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&chosen, chosen.join("ggml-org").join("boucle")).unwrap();
    let before = snapshot(&base.join("lmstudio"));

    // 1. Liste.
    let folder = chosen.to_string_lossy().into_owned();
    let library = ModelLibrary::new(
        Arc::new(RealFs),
        Arc::new(RealDirReader),
        Arc::new(scriibe_engines::runtime::SystemClock::default()),
        own.clone(),
        vec![data.clone()],
        Arc::new(move || folder.clone()),
    );
    assert_eq!(library.extra().status, FolderStatus::Ready);
    assert_eq!(library.extra().ignored, 1);
    let gemma_s = gemma.to_string_lossy().into_owned();
    let turbo_s = turbo.to_string_lossy().into_owned();
    assert!(library.llama_models().contains(&gemma_s));
    assert_eq!(library.whisper_models().first(), Some(&turbo_s));

    // 2. Choix : le chemin du dossier choisi est utilisé tel quel, sans copie.
    assert_eq!(llama::resolved_model(&RealFs, &gemma_s, &library.llama_models()), gemma_s);

    // 3. Lancement : le modèle est passé sur place ; seul le serveur de Scriibe (son port) est fermé, aucun balayage du dossier choisi.
    let world = FakeWorld::new();
    let path_var = std::env::join_paths([&bin]).unwrap();
    let launcher = LlamaLauncher::searched(Arc::new(RealFs), 18_179, None, Some(&path_var), true).with_own_models_folder(own.clone());
    let server = llama::new_server(launcher, world.runtime());
    server.ensure_running(&gemma_s).unwrap();
    let wl = WhisperLauncher::searched(Arc::new(RealFs), 18_178, Some(&path_var), true).with_own_models_folder(own.clone());
    EngineServer::new(wl, world.runtime()).ensure_running(&turbo_s).unwrap();
    let spawns = world.spawns();
    assert!(spawns.iter().any(|s| s.args.contains(&gemma_s)) && spawns.iter().any(|s| s.args.contains(&turbo_s)));
    let lms = base.join("lmstudio").to_string_lossy().into_owned();
    for needles in world.kill_requests() {
        assert!(needles.iter().all(|n| !n.contains(&lms)), "arrêt visant le dossier choisi : {needles:?}");
        assert!(needles.iter().any(|n| n.starts_with("--port ")), "seulement le port de Scriibe : {needles:?}");
    }
    // Un modèle du dossier de Scriibe, lui, balaie son propre dossier (inchangé).
    let small = own.join("ggml-small.bin").to_string_lossy().into_owned();
    let wl = WhisperLauncher::searched(Arc::new(RealFs), 18_177, Some(&path_var), true).with_own_models_folder(own.clone());
    EngineServer::new(wl, world.runtime()).ensure_running(&small).unwrap();
    assert!(world.kill_requests().iter().any(|n| n.iter().any(|x| x.contains(&own.to_string_lossy().into_owned()))));

    // 4. Suppression : refusée pour tout fichier du dossier choisi.
    for path in [&gemma, &turbo] {
        assert!(hub::delete_installed(&own, path).is_err());
    }

    // 5. Téléchargement : toujours dans le dossier de Scriibe.
    assert_eq!(crate::app::models_folder(&data), own);
    assert!(!own.starts_with(&chosen));

    // 6. Désinstallation : le dossier choisi reste en place, cité dans « ce qui reste » ; aucune étape ne le vise.
    let settings = scriibe_core::settings::AppSettings {
        llama_cpp_model: gemma_s.clone(),
        whisper_model_path: turbo_s.clone(),
        extra_models_folder: chosen.to_string_lossy().into_owned(),
        ..Default::default()
    };
    for keep_models in [false, true] {
        let env = Env {
            os: Os::Linux,
            home: Some(base.join("home")),
            appdata: None,
            local_appdata: None,
            xdg_data_home: Some(base.join("share")),
            xdg_cache_home: Some(base.join("cache")),
            tmp: base.join("tmp"),
            exe: base.join("target").join("scriibe"),
            scriibe_data_set: false,
            keep_models,
        };
        let plan = uninstall::build_plan(&env, &uninstall::external_paths(&settings), false);
        assert!(plan.items.iter().any(|i| i.path.starts_with(&data) || i.path == data), "les données de Scriibe partent");
        assert!(plan.items.iter().all(|i| !i.path.starts_with(base.join("lmstudio"))));
        assert!(plan.kept.iter().any(|(_, p, _)| p == &chosen));
        let mut effects = Recorder::default();
        uninstall::execute(&plan, &mut effects, 0, Duration::ZERO);
        assert!(effects.0.iter().all(|p| !p.starts_with(base.join("lmstudio"))), "{:?}", effects.0);
    }

    // Rien n'a bougé dans le dossier choisi : mêmes entrées, mêmes tailles, mêmes dates.
    assert_eq!(snapshot(&base.join("lmstudio")), before);
    let _ = std::fs::remove_dir_all(&base);
}
