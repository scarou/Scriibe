//! L'assemblage : les moteurs, la plateforme et le chef d'orchestre, branchés ensemble.

use scriibe_core::lang::LinguaGuesser;
use scriibe_core::settings::{is_device_name, AppSettings};
use scriibe_engines::fs::{FileSystem, RealFs};
use scriibe_engines::http::UreqHttp;
use scriibe_engines::library::{ModelLibrary, RealDirReader};
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::runtime::{Clock, Log, RealSpawner, Secrets, SystemClock};
use scriibe_engines::server::{EngineServer, Runtime};
use scriibe_engines::services::{Cleaner, Transcriber};
use scriibe_engines::whisper::{self, Whisper, WhisperLauncher};
use scriibe_pipeline::{Controller, Deps, ThreadExecutor};
use scriibe_platform::indicator::Indicator;
use scriibe_platform::paste::Paster;
use scriibe_platform::storage::{data_folder, ConfigSource, FileConfig, FileHistory, FileLog, HistorySink};
use scriibe_platform::Platform;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub struct App {
    pub controller: Controller,
    pub platform: Platform,
    pub whisper: Arc<Whisper>,
    pub llama: Arc<EngineServer<LlamaLauncher>>,
    pub cleaner: Arc<Cleaner>,
    pub config: Arc<FileConfig>,
    pub log: Arc<FileLog>,
    /// « Ajouter au dictionnaire » par la voix : le texte sélectionné attend ici que la page le prenne.
    pub prefill: Arc<crate::prefill::PrefillSink>,
    /// Les modèles : le dossier de Scriibe et le dossier choisi (lu sur place, jamais écrit).
    pub library: Arc<ModelLibrary>,
}

/// Où l'appli range les modèles (Whisper `ggml-*.bin`, GGUF) : `%APPDATA%\Scriibe\models`.
pub fn models_folder(data: &Path) -> PathBuf {
    scriibe_platform::storage::models_folder(data)
}

/// Les dossiers de Scriibe (données, moteurs) : un dossier de modèles choisi ne peut pas être dedans (tout ce qui y est part à la
/// désinstallation), et son parcours n'y descend jamais.
pub fn scriibe_roots(data: &Path) -> Vec<PathBuf> {
    let mut roots = vec![data.to_path_buf()];
    roots.extend(scriibe_engines::engines_folder().and_then(|e| e.parent().map(Path::to_path_buf)));
    roots
}

/// Les modèles de Scriibe (son dossier) et ceux du dossier choisi (réglage `extraModelsFolder`, relu à chaque demande).
pub fn model_library(config: Arc<FileConfig>, fs: Arc<dyn FileSystem>, clock: Arc<dyn Clock>) -> Arc<ModelLibrary> {
    let data = config.folder().to_path_buf();
    let chosen = Arc::new(move || config.settings().extra_models_folder);
    Arc::new(ModelLibrary::new(fs, Arc::new(RealDirReader), clock, models_folder(&data), scriibe_roots(&data), chosen))
}

/// Pour un usage ponctuel (diagnostic, essai d'un moteur) : le dossier choisi tel que réglé à cet instant.
pub fn model_library_once(data: &Path, chosen: &str) -> ModelLibrary {
    let chosen = chosen.to_string();
    ModelLibrary::new(
        Arc::new(RealFs),
        Arc::new(RealDirReader),
        Arc::new(SystemClock::default()),
        models_folder(data),
        scriibe_roots(data),
        Arc::new(move || chosen.clone()),
    )
}

pub fn open_config() -> Arc<FileConfig> {
    Arc::new(FileConfig::new(data_folder()))
}

pub struct Choices {
    pub paster: Option<Arc<dyn Paster>>,
    pub history: Option<Arc<dyn HistorySink>>,
    pub indicator: Arc<dyn Indicator>,
}

pub fn build(config: Arc<FileConfig>, log: Arc<FileLog>, platform: Platform, choices: Choices) -> App {
    let folder = config.folder().to_path_buf();
    let models = models_folder(&folder);
    let fs: Arc<dyn FileSystem> = Arc::new(RealFs);
    let clock: Arc<SystemClock> = Arc::new(SystemClock::default());
    let log_dyn: Arc<dyn Log> = log.clone();
    // Hors ligne strict : toute requête du moteur passe par la garde, qui refuse ce qui sort de l'ordinateur (réglage relu à chaque requête).
    let strict_config = config.clone();
    let http: Arc<dyn scriibe_engines::http::Http> = Arc::new(scriibe_engines::http::OfflineGuard::new(
        Arc::new(scriibe_engines::http::LoggedHttp::new(Arc::new(UreqHttp::default()), log_dyn.clone())),
        Arc::new(move || strict_config.settings().strict_offline),
    ));
    let runtime = Runtime { http, spawner: Arc::new(RealSpawner), clock: clock.clone(), log: log_dyn.clone() };
    let path_var = std::env::var_os("PATH");
    let startup = config.settings();
    // Réglage avancé « moteurs du système » : lu au lancement seulement (un moteur ne change jamais au milieu d'une session).
    let system_first = startup.use_system_engines;

    let library = model_library(config.clone(), fs.clone(), clock.clone());
    // Seul un modèle du dossier de Scriibe ferme les serveurs restés lancés avec un modèle du même dossier ; jamais un dossier choisi.
    let whisper_launcher =
        WhisperLauncher::searched(fs.clone(), whisper::PORT, path_var.as_deref(), system_first).with_own_models_folder(models.clone());
    let whisper = Arc::new(Whisper::new(whisper_launcher, runtime.clone()));
    // Le journal du moteur s'allonge à chaque requête : on le repart de zéro au lancement s'il est devenu gros.
    let llama_log = folder.join("llama-server.log");
    if std::fs::metadata(&llama_log).is_ok_and(|m| m.len() > 2_000_000) {
        let _ = std::fs::remove_file(&llama_log);
    }
    let llama_launcher = LlamaLauncher::searched(fs.clone(), llama::PORT, Some(llama_log), path_var.as_deref(), system_first)
        .with_own_models_folder(models.clone());
    llama_launcher.set_device(&startup.llama_device);
    let llama = Arc::new(llama::new_server(llama_launcher, runtime.clone()));
    llama.set_idle_limit(idle_limit(startup.llama_idle_minutes));

    platform.media.set_log(log_dyn.clone());
    let secrets: Arc<dyn Secrets> = platform.secrets.clone();
    // Sous Linux, le trousseau du bureau se lit une première fois ici, hors du chemin d'une dictée : un trousseau fermé y montre sa demande de
    // déverrouillage au lancement, pas pendant une prise de parole (relecture du chantier 6).
    #[cfg(target_os = "linux")]
    {
        let warm = secrets.clone();
        std::thread::spawn(move || {
            for kind in [
                scriibe_engines::runtime::KeyKind::Deepgram,
                scriibe_engines::runtime::KeyKind::OpenRouter,
                scriibe_engines::runtime::KeyKind::Unsloth,
            ] {
                let _ = warm.get(kind);
            }
        });
    }
    let whisper_models = {
        let library = library.clone();
        Arc::new(move || library.whisper_models())
    };
    let transcriber = Arc::new(Transcriber {
        http: runtime.http.clone(),
        secrets: secrets.clone(),
        whisper: whisper.clone(),
        detected_whisper_models: whisper_models,
    });
    let llama_models = {
        let library = library.clone();
        Arc::new(move || library.llama_models())
    };
    let cleaner = Arc::new(Cleaner {
        http: runtime.http.clone(),
        secrets,
        log: log_dyn.clone(),
        guesser: Arc::new(LinguaGuesser::default()),
        llama: Some(llama.clone()),
        llama_models,
        fs,
        warm_ups: Default::default(),
        unsloth: Default::default(),
    });

    let settings_source = config.clone();
    let history: Arc<dyn HistorySink> = choices.history.unwrap_or_else(|| {
        let trusted = config.clone();
        let history = FileHistory::open(config.profile_folder().unwrap_or(folder), move || settings_source.settings())
            .erase_only_if(move || trusted.problems().is_empty());
        history.purge_commands();
        Arc::new(history)
    });
    let config_dyn: Arc<dyn ConfigSource> = config.clone();
    let prefill = Arc::new(crate::prefill::PrefillSink::default());
    let controller = Controller::new(Deps {
        recorder: platform.recorder.clone(),
        paster: choices.paster.unwrap_or_else(|| platform.paster.clone()),
        media: platform.media.clone(),
        apps: platform.apps.clone(),
        sounds: platform.sounds.clone(),
        indicator: choices.indicator,
        config: config_dyn,
        history,
        transcriber: transcriber.clone(),
        cleaner: cleaner.clone(),
        clock: clock as Arc<dyn Clock>,
        wall_clock: Arc::new(chrono::Utc::now),
        log: log_dyn,
        executor: Arc::new(ThreadExecutor),
        commands: prefill.clone(),
    });
    App { controller, platform, whisper, llama, cleaner, config, log, prefill, library }
}

/// Ce que `verifier` et `lancer` disent des réglages.
pub fn describe_engines(settings: &AppSettings) -> String {
    format!(
        "transcription : {}, mise au propre : {}, touche : {:?}",
        match settings.transcription_engine {
            scriibe_core::settings::TranscriptionEngine::Deepgram => "Deepgram (cloud)",
            scriibe_core::settings::TranscriptionEngine::Whisper => "Whisper (sur cet ordinateur)",
        },
        settings.cleanup_engine.label(),
        settings.hotkey
    )
}

/// Le délai de libération de `llama-server` pour une durée en minutes (0 : jamais).
pub fn idle_limit(minutes: i64) -> Option<Duration> {
    (minutes > 0).then(|| Duration::from_secs(minutes as u64 * 60))
}

fn legacy_options_path(folder: &Path) -> PathBuf {
    folder.join("moteurs.json")
}

/// Reprend dans les réglages ce que S03 gardait à part dans `moteurs.json` (carte graphique, durée de conservation), puis supprime
/// le fichier : les réglages sont désormais au même endroit.
pub fn migrate_engine_options(config: &FileConfig) {
    let path = legacy_options_path(config.folder());
    let Some(json) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else {
        return;
    };
    let mut settings = config.settings();
    apply_legacy_options(&mut settings, &json);
    if config.save_settings(&settings).is_ok() {
        let _ = std::fs::remove_file(path);
    }
}

fn apply_legacy_options(settings: &mut AppSettings, json: &serde_json::Value) {
    if let Some(device) = json["llamaDevice"].as_str().filter(|d| is_device_name(d)) {
        settings.llama_device = device.to_string();
    }
    if let Some(minutes) = json["llamaIdleMinutes"].as_u64() {
        settings.llama_idle_minutes = minutes.min(24 * 60) as i64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_engine_file_moves_into_the_settings_and_goes_away() {
        let dir = std::env::temp_dir().join(format!("scriibe-moteurs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = FileConfig::new(dir.clone());
        config.create_settings_if_missing().unwrap();
        assert_eq!(config.settings().llama_idle_minutes, 30, "valeur de Scribe par défaut");
        assert_eq!(idle_limit(30), Some(Duration::from_secs(30 * 60)));
        assert_eq!(idle_limit(0), None, "0 : jamais libéré");
        for m in [1, 2, 5, 10, 15, 30, 60] {
            assert_eq!(idle_limit(m), Some(Duration::from_secs(m as u64 * 60)), "{m} min");
        }

        migrate_engine_options(&config);
        assert_eq!(config.settings().llama_device, "", "pas de fichier : rien ne change");

        std::fs::write(dir.join("moteurs.json"), r#"{"llamaDevice": "Vulkan1", "llamaIdleMinutes": 0}"#).unwrap();
        migrate_engine_options(&config);
        let settings = config.settings();
        assert_eq!((settings.llama_device.as_str(), settings.llama_idle_minutes), ("Vulkan1", 0));
        assert!(!dir.join("moteurs.json").exists());

        let mut partial = AppSettings::default();
        apply_legacy_options(&mut partial, &serde_json::json!({"llamaDevice": "a b; rm"}));
        assert_eq!(partial.llama_device, "", "un nom d'appareil invalide est refusé");
        assert_eq!(partial.llama_idle_minutes, 30, "champ absent : la valeur par défaut");
        let _ = std::fs::remove_dir_all(dir);
    }
}
