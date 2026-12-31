//! Les moteurs gérés vus de l'application (lot 3 des mises à jour) : quels moteurs sont **en service**, quelle
//! variante prendre, l'essai d'un programme avec les modèles réellement configurés, l'étape des moteurs de la mise à jour et la
//! surveillance qui fait le retour automatique.

use crate::app::App;
use crate::web::{downloads, update};
use scriibe_core::settings::{AppSettings, CleanupEngine};
use scriibe_engines::engine_update::{self, Io, Prepared};
use scriibe_engines::fs::{FileSystem, RealFs, CURRENT_ENGINES_FILE};
use scriibe_engines::http::UreqHttp;
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::managed::{self, Binary, ManagedEngine, Origin};
use scriibe_engines::rollback::{self, Watch};
use scriibe_engines::runtime::{Log, RealSpawner, SystemClock};
use scriibe_engines::server::Runtime;
use scriibe_engines::trial::{self, TrialError, RESERVE_LLAMA_PORT, RESERVE_WHISPER_PORT};
use scriibe_engines::upstream;
use scriibe_engines::whisper::{self, WhisperLauncher};
use scriibe_platform::indicator::{Failure, FailureKind, IndicatorState};
use std::path::Path;
use std::sync::Arc;

/// Un programme du système passe-t-il avant le moteur géré ? Réglage avancé « moteurs du système » coché **et** un programme du système
/// trouvé : le moteur géré n'est alors pas celui qui sert, la mise à jour ne le télécharge ni ne l'essaie (un essai raté refuserait toute
/// mise à jour de Scriibe pour un moteur que l'utilisateur n'utilise pas).
fn system_engine_wins(settings: &AppSettings, id: &str) -> bool {
    if !settings.use_system_engines {
        return false;
    }
    let path_var = std::env::var_os("PATH");
    let (name, places) = if id == "whisper" { ("whisper-server", whisper::places()) } else { ("llama-server", llama::places()) };
    matches!(managed::search(&RealFs, name, &places, path_var.as_deref(), true), Some((_, Origin::System)))
}

/// Les moteurs en service (§ 4.3) : le moteur de dictée choisi s'il est local, llama.cpp si la mise au propre locale est choisie, sauf si
/// un programme du système passe avant eux. Seuls ceux-là sont téléchargés et essayés à la mise à jour.
pub fn in_service(settings: &AppSettings) -> Vec<&'static str> {
    in_service_with(settings, &|id| system_engine_wins(settings, id))
}

/// `in_service` avec le test « un programme du système passe avant » donné (essais).
pub fn in_service_with(settings: &AppSettings, system_wins: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    let mut ids = Vec::new();
    let transcription = settings.transcription_engine;
    if transcription.caps().local && !system_wins(transcription.id()) {
        ids.push(transcription.id());
    }
    if settings.cleanup_enabled && settings.cleanup_engine == CleanupEngine::LlamaCpp && !system_wins("llama") {
        ids.push("llama");
    }
    ids
}

/// Une carte graphique dédiée et assez de mémoire vidéo est-elle détectée ? (Même détection que l'assistant, mesurée une seule fois :
/// elle passe par le système, c'est lent.)
pub fn capable_gpu() -> bool {
    static GPU: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GPU.get_or_init(|| scriibe_platform::machine::probe().has_capable_gpu())
}

/// Une carte NVIDIA est-elle détectée ? Seule condition pour **proposer** la variante CUDA (bêta) de whisper.cpp ; elle n'est jamais
/// choisie d'elle-même (`variant_for` ne la prend que si elle est déjà en service).
pub fn nvidia_gpu() -> bool {
    static GPU: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GPU.get_or_init(|| scriibe_platform::machine::probe().has_nvidia_gpu())
}

/// La variante à prendre : celle du moteur géré en service si le manifeste l'a encore (une installation existante n'est **jamais**
/// basculée d'office) ; sinon Vulkan pour llama.cpp si le manifeste l'offre et que le moteur rangé avant les moteurs gérés l'était
/// (`ggml-vulkan.dll`) ou qu'une carte graphique compatible est détectée (`gpu`) ; sinon la première du manifeste pour ce système
/// (processeur). Whisper n'a pas de variante Vulkan : il n'est pas concerné.
pub fn variant_for(engine: &ManagedEngine, system: &str, current: Option<&str>, legacy_vulkan: bool, gpu: bool) -> Option<String> {
    let offered = engine.variants(system);
    if let Some(variant) = current.and_then(|f| managed::describe_folder(f).1).filter(|v| offered.contains(&v.as_str())) {
        return Some(variant);
    }
    if (legacy_vulkan || gpu) && offered.contains(&"vulkan") {
        return Some("vulkan".into());
    }
    if offered.contains(&"cpu") {
        return Some("cpu".into());
    }
    offered.first().map(|v| v.to_string())
}

/// Faut-il **proposer** Vulkan (page Installation) : une carte compatible est détectée, le système a une variante Vulkan et llama.cpp
/// géré tourne sur processeur. Une proposition, pas une bascule : l'utilisateur clique, l'essai par cycle de vie protège le changement.
pub fn vulkan_proposed(system_has_vulkan: bool, current_variant: Option<&str>, gpu: bool) -> bool {
    gpu && system_has_vulkan && current_variant == Some("cpu")
}

pub fn program_name(id: &str) -> &'static str {
    match (id, cfg!(windows)) {
        ("whisper", true) => "whisper-server.exe",
        ("whisper", false) => "whisper-server",
        (_, true) => "llama-server.exe",
        (_, false) => "llama-server",
    }
}

pub(crate) fn runtime(log: Arc<dyn Log>) -> Runtime {
    Runtime {
        http: Arc::new(scriibe_engines::http::LoggedHttp::new(Arc::new(UreqHttp::default()), log.clone())),
        spawner: Arc::new(RealSpawner),
        clock: Arc::new(SystemClock::default()),
        log,
        cpp: Arc::new(scriibe_platform::cpp_runtime::SystemCppRuntime),
    }
}

/// Le modèle configuré pour ce moteur (celui que la dictée chargerait).
pub(crate) fn configured_model(id: &str, settings: &AppSettings, data: &Path) -> String {
    let library = crate::app::model_library_once(data, &settings.extra_models_folder);
    if id == "whisper" {
        whisper::resolved_model(&RealFs, &settings.whisper_model_path, &library.whisper_models())
    } else {
        llama::resolved_model(&RealFs, &settings.llama_cpp_model, &library.llama_models())
    }
}

/// Essai `Server` d'un programme de whisper ou llama, sur le port de réserve, avec le modèle configuré.
/// Combien d'essais de version tournent (« Mettre en service », « Revenir », retour automatique) : la page affiche l'alerte « Ne dicte pas »
/// tant que c'est > 0. Un essai charge le modèle sur le port de réserve ; une dictée en même temps charge un second moteur (R14) et
/// peut le faire échouer (mémoire) ou le ralentir. La dictée n'est pas bloquée.
static TRIALS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct TrialRunning;

impl TrialRunning {
    fn begin() -> Self {
        TRIALS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        TrialRunning
    }
}

impl Drop for TrialRunning {
    fn drop(&mut self) {
        TRIALS.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Ce qui occupe les moteurs et que la dictée ne doit pas gêner, pour l'alerte de la page : `"test"` (comparaison de versions, la dictée
/// l'interrompt), `"trial"` (essai avant une mise en service, la dictée le perturbe), `None`. L'état vient du serveur : la page recharge
/// ou change d'onglet sans le perdre, et il disparaît seul à la fin, à l'arrêt ou à l'échec (le garde se libère partout).
pub fn engine_busy(test_running: bool) -> Option<&'static str> {
    if test_running {
        Some("test")
    } else if TRIALS.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        Some("trial")
    } else {
        None
    }
}

pub fn try_program(
    rt: &Runtime,
    id: &str,
    program: &Path,
    required: &[String],
    settings: &AppSettings,
    data: &Path,
) -> Result<(), TrialError> {
    let _running = TrialRunning::begin();
    let model = configured_model(id, settings, data);
    let fs: Arc<dyn FileSystem> = Arc::new(RealFs);
    let binary = Binary::new(Some((program.to_path_buf(), Origin::Managed)));
    // La sortie du moteur d'essai est gardée dans `essai-<moteur>.log` ; un essai raté en reporte la fin au journal.
    let output = data.join(format!("essai-{id}.log"));
    // Le port de réserve est contrôlé à chaque essai : un autre programme peut l'occuper.
    if id == "whisper" {
        let launcher = WhisperLauncher::with_binary(fs, trial::free_port(RESERVE_WHISPER_PORT), binary).with_log_file(output);
        trial::server_trial(rt, launcher, &model, required, trial::whisper_request)
    } else {
        let launcher = LlamaLauncher::with_binary(fs, trial::free_port(RESERVE_LLAMA_PORT), Some(output), binary);
        launcher.set_device(&settings.llama_device);
        trial::server_trial(rt, launcher, &model, required, trial::llama_request)
    }
}

/// Arrête le serveur de ce moteur (il se relance à la demande) pour l'essai, sauf si une dictée est en cours : l'arrêter la perdrait.
pub(crate) fn stop_if_idle(app: &App, id: &str) -> Result<(), String> {
    if app.controller.is_recording() || app.controller.is_busy() {
        return Err("dictée en cours : réessaie quand elle est finie".into());
    }
    match id {
        "whisper" => app.whisper.stop(),
        _ => app.llama.stop(),
    }
    Ok(())
}

/// Les boutons de la page Installation : le moteur du manifeste est installé **comme à la mise à jour** (`engine_update::install_chosen`) :
/// téléchargement plafonné en https avec reprise du `.part`, taille et SHA-256 du manifeste, essai par cycle de vie avec les modèles
/// configurés, puis seulement bascule (`actuels.json`, `record_switch`). Essai raté : rien n'est basculé, le dossier d'essai disparaît,
/// la page dit à quelle étape. Le serveur en marche n'est pas échangé : le moteur en service change à la prochaine dictée.
pub fn installer(app: Arc<App>) -> downloads::EngineInstaller {
    Arc::new(move |install: &downloads::EngineInstall, progress: &dyn Fn(u64, u64)| {
        let log: Arc<dyn Log> = app.log.clone();
        let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
        // Une opération sur les moteurs à la fois : deux boutons de suite attendent leur tour.
        let _operation = engine_update::operation_lock();
        // À un moment inactif : le téléchargement ne commence pas pendant une dictée.
        if app.controller.is_recording() || app.controller.is_busy() {
            return Err("dictée en cours : réessaie quand elle est finie".into());
        }
        let settings = app.config.settings();
        let rt = runtime(log.clone());
        let data = app.config.folder().to_path_buf();
        let folder = engines.join(&install.id);
        // Hors ligne strict : aucun programme de moteur ne se télécharge, même sur clic (demande de l'auteur, essai réel du 15/12, C3 tâche 8).
        let strict = settings.strict_offline;
        let fetch = |file: &managed::EngineFile| {
            if strict {
                return Err(scriibe_core::offline::ENGINE_DOWNLOAD.to_string());
            }
            downloads::fetch_engine_zip(&install.url, file, &folder, progress)
        };
        let program = program_name(&install.id);
        let extract = |bytes: &[u8], dest: &Path, root: Option<&str>| {
            if install.upstream {
                downloads::unpack_upstream(bytes, dest, &install.url, program)
            } else {
                downloads::unpack_engine(bytes, dest, root)
            }
        };
        let stop_running = |id: &str| stop_if_idle(&app, id);
        let try_it =
            |id: &str, program: &Path, file: &managed::EngineFile| try_program(&rt, id, program, &file.required_options, &settings, &data);
        let io = Io { fetch: &fetch, extract: &extract, stop_running: &stop_running, trial: &try_it, log: log.as_ref() };
        let free = scriibe_platform::disk::free_space;
        let system = update::system_key();
        if !install.switch {
            // « Installer » une version du catalogue : à côté de celle en service, sans bascule (rien n'est arrêté ni essayé).
            let state = engine_update::install_beside(&engines, &install.engine, system, &install.variant, program, &free, &io)?;
            log.write(&format!("moteurs: {} {} : {state:?}", install.id, install.folder));
            return Ok(());
        }
        match engine_update::install_and_put_in_service(
            &engines,
            &install.engine,
            install.default,
            system,
            &install.variant,
            program,
            update::current_version(),
            &free,
            &io,
        )? {
            Some(_) => {
                // Mise en service par le bouton : le programme que le serveur lancera à la prochaine dictée change tout de suite (sans cela
                // il restait l'ancien jusqu'au prochain lancement de Scriibe : essai réel du 15/12, C3 tâche 8).
                if let Some(folder) = managed::folder_name(&install.engine.version, &install.variant) {
                    let program = engines.join(&install.id).join(folder).join(program_name(&install.id));
                    if install.id == "whisper" {
                        app.whisper.shared_binary().set(program, Origin::Managed);
                    } else {
                        app.llama.launcher().shared_binary().set(program, Origin::Managed);
                    }
                }
            }
            None => log.write(&format!("moteurs: {} {} est déjà en service", install.id, install.folder)),
        }
        Ok(())
    })
}

/// L'étape des moteurs de la mise à jour, branchée dans `Updater`.
pub fn step(app: Arc<App>) -> update::EngineStep {
    Arc::new(move |latest: &update::Latest| {
        let log: Arc<dyn Log> = app.log.clone();
        let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
        let _operation = engine_update::operation_lock();
        let settings = app.config.settings();
        let system = update::system_key();
        let current_text = std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok();
        // La version choisie par l'utilisateur est gardée si le nouveau manifeste la garde pour ce système et cette variante (§ 4.2) ; sinon
        // la version par défaut, avec une ligne au journal.
        let mut wanted: Vec<&ManagedEngine> = Vec::new();
        for id in in_service(&settings) {
            let current = managed::current_folder(current_text.as_deref(), id);
            let legacy_vulkan = engines.join(id).join("ggml-vulkan.dll").exists();
            let Some(default) = latest.engines.get(id) else { continue };
            let variant = variant_for(default, system, current.as_deref(), legacy_vulkan, id == "llama" && capable_gpu());
            let target = variant
                .as_deref()
                .and_then(|v| engine_update::target_for_update(&engines, &latest.engines, id, system, v, &latest.version));
            match target {
                Some((engine, message)) => {
                    if let Some(message) = message {
                        log.write(&format!("mise à jour: {id} : {message}"));
                    }
                    wanted.push(engine);
                }
                None => wanted.push(default),
            }
        }
        if wanted.is_empty() {
            return Ok((engines, Vec::new()));
        }
        // À un moment inactif : jamais pendant une dictée (l'essai arrête le moteur en service).
        if app.controller.is_recording() || app.controller.is_busy() {
            return Err("dictée en cours : réessaie quand elle est finie".into());
        }
        let rt = runtime(log.clone());
        let data = app.config.folder().to_path_buf();
        let fetch = |file: &managed::EngineFile| {
            let url = latest.asset_url(&file.name).ok_or_else(|| format!("{} absent de la Release", file.name))?;
            update::download(url, file.size, file.size, &|_, _| {})
        };
        let extract = |bytes: &[u8], dest: &Path, root: Option<&str>| downloads::unpack_engine(bytes, dest, root);
        // Le téléchargement dure des minutes : une dictée a pu commencer depuis le contrôle du début ; arrêter le moteur la perdrait.
        let stop_running = |id: &str| stop_if_idle(&app, id);
        let try_it =
            |id: &str, program: &Path, file: &managed::EngineFile| try_program(&rt, id, program, &file.required_options, &settings, &data);
        let io = Io { fetch: &fetch, extract: &extract, stop_running: &stop_running, trial: &try_it, log: log.as_ref() };
        let mut prepared: Vec<Prepared> = Vec::new();
        // Un moteur à la fois (R14).
        for engine in wanted {
            let current = managed::current_folder(current_text.as_deref(), &engine.id);
            let legacy_vulkan = engines.join(&engine.id).join("ggml-vulkan.dll").exists();
            let variant = variant_for(engine, system, current.as_deref(), legacy_vulkan, engine.id == "llama" && capable_gpu())
                .ok_or_else(|| format!("{} : aucun fichier pour ce système dans le manifeste", engine.id))?;
            if let Some(ready) = engine_update::prepare(&engines, engine, system, &variant, program_name(&engine.id), &latest.version, &io)?
            {
                prepared.push(ready);
            }
        }
        Ok((engines, prepared))
    })
}

/// La mise en service des moteurs au **premier démarrage** d'une version venue d'une mise à jour qui n'avait pas l'étape des moteurs
/// (0.15 ou avant) : mêmes moteurs en service, même téléchargement vérifié (reprise du `.part`), même essai par cycle de vie que la mise à
/// jour, puis bascule. À lancer à un moment inactif (`Busy` : réessayer plus tard). Hors ligne ou manifeste pas encore vérifiable : rien
/// n'est noté, nouvel essai au démarrage suivant.
pub fn first_start(app: &Arc<App>) -> engine_update::FirstStart {
    use engine_update::FirstStart;
    let Some(engines) = scriibe_engines::engines_folder() else { return FirstStart::NotDue };
    let version = update::current_version();
    if !engine_update::first_start_due(&engines, version) {
        return FirstStart::NotDue;
    }
    let _operation = engine_update::operation_lock();
    if app.controller.is_recording() || app.controller.is_busy() {
        return FirstStart::Busy;
    }
    let log: Arc<dyn Log> = app.log.clone();
    let latest = match update::installed_once() {
        Ok(latest) if matches!(latest.verification, update::Verification::Verified { .. }) => latest,
        Ok(_) => return FirstStart::Offline("manifeste de la version installée pas encore vérifiable".into()),
        Err(e) => {
            log.write(&format!("moteurs: mise en service au premier démarrage repoussée ({e})"));
            return FirstStart::Offline(e);
        }
    };
    let settings = app.config.settings();
    let system = update::system_key();
    let current_text = std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok();
    let mut wanted = Vec::new();
    for id in in_service(&settings) {
        let Some(engine) = latest.engines.get(id) else { continue };
        let current = managed::current_folder(current_text.as_deref(), id);
        let legacy_vulkan = engines.join(id).join("ggml-vulkan.dll").exists();
        let Some(variant) = variant_for(engine, system, current.as_deref(), legacy_vulkan, engine.id == "llama" && capable_gpu()) else {
            continue;
        };
        wanted.push(engine_update::Wanted { engine, variant, program: program_name(id).to_string() });
    }
    let rt = runtime(log.clone());
    let data = app.config.folder().to_path_buf();
    let fetch = |file: &managed::EngineFile| {
        let url = latest.asset_url(&file.name).ok_or_else(|| format!("{} absent de la Release", file.name))?;
        let id = wanted.iter().find(|w| w.engine.files.iter().any(|(_, _, f)| f.name == file.name)).map_or("", |w| w.engine.id.as_str());
        downloads::fetch_engine_zip(url, file, &engines.join(id), &|_, _| {})
    };
    let extract = |bytes: &[u8], dest: &Path, root: Option<&str>| downloads::unpack_engine(bytes, dest, root);
    let stop_running = |id: &str| stop_if_idle(app, id);
    let try_it =
        |id: &str, program: &Path, file: &managed::EngineFile| try_program(&rt, id, program, &file.required_options, &settings, &data);
    let io = Io { fetch: &fetch, extract: &extract, stop_running: &stop_running, trial: &try_it, log: log.as_ref() };
    engine_update::first_start(&engines, version, system, &wanted, &io)
}

/// Le nom d'un moteur dans les messages.
fn label_of(id: &str) -> &'static str {
    if id == "whisper" {
        "whisper.cpp"
    } else {
        "llama.cpp"
    }
}

/// La version précédente que le bouton « Revenir à la version précédente » peut rétablir pour ce moteur (nom du dossier versionné) :
/// seulement si le moteur en service est le moteur géré (pas un programme du système) et si le précédent est encore là.
pub fn previous_for_page(id: &str, serving_is_managed: bool) -> Option<String> {
    if !serving_is_managed {
        return None;
    }
    engine_update::previous_folder(&scriibe_engines::engines_folder()?, id, program_name(id))
}

/// Les versions du catalogue livré pour un moteur et leur état sur cet ordinateur, pour la variante en service (`[]` : moteur inconnu ou
/// dossier des moteurs introuvable). Lecture seule, hors ligne.
pub fn versions_view(id: &str) -> serde_json::Value {
    let (Some(engines), true) = (scriibe_engines::engines_folder(), matches!(id, "whisper" | "llama")) else {
        return serde_json::json!([]);
    };
    let variant = variant_in_service(&engines, id);
    let choice = engine_update::read_choice(&engines, id);
    let rows = engine_update::version_states(&engines, id, &variant, program_name(id), &upstream::listed(&engines, id));
    let program = program_item(id, &variant);
    let set_aside = engine_update::set_aside_folder(&engines, id);
    serde_json::Value::Array(
        rows.into_iter()
            .map(|(l, state)| {
                // La version mise de côté par une mise à jour de Scriibe : protégée (« Revenir » de Scriibe en a besoin).
                let kept = set_aside.is_some() && set_aside == managed::folder_name(&l.version, &variant);
                serde_json::json!({"version": l.version, "label": l.label, "default": l.is_default, "recommended": l.recommended,
                                   "state": state, "unverified": l.unverified, "chosen": choice.as_deref() == Some(l.version.as_str()), "program": program,
                                   "variant": variant, "setAside": kept})
            })
            .collect(),
    )
}

/// Le dossier versionné d'une version du catalogue pour la variante en service, et le moteur qui le porte (refus : moteur ou version
/// illisible).
fn folder_of(engines: &Path, id: &str, version: &str) -> Result<String, String> {
    if id != "whisper" && id != "llama" {
        return Err("moteur inconnu".into());
    }
    managed::folder_name(version, &variant_in_service(engines, id)).ok_or_else(|| "version illisible".to_string())
}

/// Ce que « Désinstaller » supprimerait (place libérée, la précédente ou non), avec les mêmes refus que la suppression : la page les montre
/// avant la confirmation. Rien n'est touché.
pub fn uninstall_preview(id: &str, version: &str) -> Result<serde_json::Value, String> {
    let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
    let folder = folder_of(&engines, id, version)?;
    let plan = engine_update::uninstall_plan(&engines, id, label_of(id), &folder)?;
    Ok(serde_json::json!({"ok": true, "version": plan.version, "size": plan.size, "previous": plan.is_previous}))
}

/// « Désinstaller » une version, après la confirmation de la page : suppression définitive (`engine_update::uninstall_version`, qui refuse
/// version en service ou mise de côté, dossier inconnu, lien symbolique, opération en cours). Une dictée ou un test en cours refuse aussi.
pub fn uninstall(app: &Arc<App>, test: &super::engines_test::EngineTest, id: &str, version: &str) -> Result<serde_json::Value, String> {
    let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
    let folder = folder_of(&engines, id, version)?;
    let log: Arc<dyn Log> = app.log.clone();
    let idle = || {
        if app.controller.is_recording() || app.controller.is_busy() {
            Err("dictée en cours : réessaie quand elle est finie".to_string())
        } else if test.is_running() {
            Err("Un test est en cours : réessaie quand il est fini".to_string())
        } else {
            Ok(())
        }
    };
    let io = engine_update::UninstallIo { idle: &idle, log: log.as_ref() };
    let done = engine_update::uninstall_version(&engines, id, label_of(id), &folder, &io)?;
    Ok(serde_json::json!({"ok": true, "version": done.plan.version, "size": done.plan.size, "previous": done.plan.is_previous,
                          "leftover": done.leftover}))
}

/// La variante de la version en service (ou celle du processeur).
pub fn variant_in_service(engines: &Path, id: &str) -> String {
    let current = managed::current_folder(std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok().as_deref(), id);
    current.as_deref().and_then(|f| managed::describe_folder(f).1).unwrap_or_else(default_variant)
}

/// Le bouton du programme de cette variante sur ce système (`llama-server-mac`…) : c'est son identifiant que les actions envoient.
fn program_item(id: &str, variant: &str) -> Option<&'static str> {
    let engine = if id == "whisper" { "whisper" } else { "llama" };
    super::catalog::ITEMS
        .iter()
        .find(|i| i.kind == "program" && i.engine == Some((engine, variant)) && super::downloads::offered(i.id))
        .map(|i| i.id)
}

/// Un moteur géré en service que le lancement refuse (modifié, ou sans marque) : ce que « Réinstaller » remettra.
#[derive(Debug, Clone, PartialEq)]
pub struct Damaged {
    pub id: &'static str,
    pub label: &'static str,
    pub version: String,
    /// L'identifiant du bouton de téléchargement de sa variante ; `None` si ce système ne le propose pas.
    pub program: Option<&'static str>,
}

/// Les moteurs en service refusés au lancement. Lit tous leurs fichiers (sommes) : à la demande, jamais en boucle.
pub fn damaged(engines: &Path) -> Vec<Damaged> {
    let text = std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok();
    [("whisper", "whisper.cpp"), ("llama", "llama.cpp")]
        .into_iter()
        .filter_map(|(id, label)| {
            let folder = managed::current_folder(text.as_deref(), id)?;
            let path = engines.join(id).join(&folder);
            // Un dossier disparu n'est pas « modifié » : le programme est alors « à installer ».
            if !path.is_dir() || engine_update::verify_folder(&path, program_name(id), label).is_ok() {
                return None;
            }
            let (version, variant) = managed::describe_folder(&folder);
            let program = program_item(id, &variant.unwrap_or_else(default_variant));
            Some(Damaged { id, label, version, program })
        })
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct RepairState {
    pub running: bool,
    pub error: Option<String>,
}

static REPAIR: std::sync::Mutex<RepairState> = std::sync::Mutex::new(RepairState { running: false, error: None });

pub fn repair_state() -> RepairState {
    REPAIR.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

fn set_repair(running: bool, error: Option<String>) {
    *REPAIR.lock().unwrap_or_else(|p| p.into_inner()) = RepairState { running, error };
}

/// Ce qui refuse « Réinstaller » avant toute requête : « Hors ligne strict » (aucun programme ne se télécharge, même sur clic) ou une
/// réparation déjà en cours.
pub fn repair_refusal(strict: bool, running: bool) -> Option<&'static str> {
    if strict {
        Some(scriibe_core::offline::ENGINE_DOWNLOAD)
    } else if running {
        Some("déjà en cours")
    } else {
        None
    }
}

/// « Réinstaller » (un clic, pastille ou « État de l'installation ») : chaque moteur refusé est retéléchargé, vérifié contre le manifeste
/// signé et remis en service (`engine_update::repair_in_service`), en arrière-plan. La version en service si le manifeste la garde, sinon
/// celle par défaut. La pastille dit la fin, sauf pendant une dictée.
pub fn repair(
    app: Arc<App>,
    downloads_list: Arc<downloads::Downloads>,
    installer: downloads::EngineInstaller,
    overlay: Arc<crate::overlay::OverlayModel>,
) -> Result<(), &'static str> {
    {
        let mut state = REPAIR.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(refusal) = repair_refusal(app.config.settings().strict_offline, state.running) {
            return Err(refusal);
        }
        *state = RepairState { running: true, error: None };
    }
    overlay.flash(IndicatorState::Message("Réinstallation du moteur en cours…".into()), 6.0);
    std::thread::spawn(move || {
        let error = run_repair(&app, &downloads_list, installer).err();
        if let Some(e) = &error {
            app.log.write(&format!("moteurs: réinstallation impossible : {e}"));
        }
        set_repair(false, error.clone());
        if app.controller.is_recording() || app.controller.is_busy() {
            return;
        }
        match error {
            None => overlay.flash(IndicatorState::Message("Moteur réinstallé : tu peux redicter.".into()), 6.0),
            Some(e) => overlay.fail(Failure::new(FailureKind::Dictation, format!("Réinstallation du moteur impossible — {e}"))),
        }
    });
    Ok(())
}

fn run_repair(app: &App, list: &Arc<downloads::Downloads>, installer: downloads::EngineInstaller) -> Result<(), String> {
    let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
    let data = app.config.folder().to_path_buf();
    let mut items = Vec::new();
    for engine in damaged(&engines) {
        let program = engine.program.ok_or_else(|| format!("{} : ce programme n'est pas proposé sur ce système", engine.label))?;
        let same = format!("{program}@{}", engine.version);
        let (id, resolved) = match downloads::resolve(&same, &data) {
            Ok(resolved) => (same, resolved),
            // Une version que le manifeste ne garde plus : celle par défaut la remplace (essayée avant la bascule).
            Err(_) => (program.to_string(), downloads::resolve(program, &data)?),
        };
        items.push((id, resolved));
    }
    let ids: Vec<String> = items.iter().map(|(id, _)| id.clone()).collect();
    if ids.is_empty() {
        return Ok(());
    }
    list.start_sequence(items, app.log.clone() as Arc<dyn Log>, installer)?;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let progress = list.progress();
        let pending = |id: &String| matches!(progress.get(id), Some(downloads::Progress::Running { .. } | downloads::Progress::Queued));
        if !ids.iter().any(pending) {
            let failed = ids.iter().find_map(|id| match progress.get(id) {
                Some(downloads::Progress::Failed(e)) => Some(e.clone()),
                _ => None,
            });
            return failed.map_or(Ok(()), Err);
        }
    }
}

/// La variante à montrer quand aucun moteur géré n'est en service : celle du processeur (Metal sur Mac).
fn default_variant() -> String {
    if cfg!(target_os = "macos") { "metal" } else { "cpu" }.to_string()
}

/// Retour manuel d'un moteur à sa version précédente gardée : même essai que la bascule (moteur arrêté s'il n'y a pas de dictée, essai
/// par cycle de vie avec les modèles réellement configurés) ; raté = rien ne change, l'erreur dit pourquoi. Réussi : `actuels.json`
/// réécrit, `record_switch`, le programme du moteur change pour la prochaine dictée.
pub fn go_back(app: &Arc<App>, id: &str) -> Result<engine_update::GoneBack, String> {
    if id != "whisper" && id != "llama" {
        return Err("moteur inconnu".into());
    }
    let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
    let _operation = engine_update::operation_lock();
    let log: Arc<dyn Log> = app.log.clone();
    let settings = app.config.settings();
    let rt = runtime(log.clone());
    let data = app.config.folder().to_path_buf();
    let stop_running = |id: &str| stop_if_idle(app, id);
    // Les options obligatoires de la version précédente ne sont plus connues ici : l'essai vérifie démarrage et requête (comme le retour automatique).
    let trial = |program: &Path| try_program(&rt, id, program, &[], &settings, &data);
    let io = engine_update::BackIo { stop_running: &stop_running, trial: &trial, log: log.as_ref() };
    let gone = engine_update::go_back(&engines, id, label_of(id), program_name(id), &io)?;
    // Le choix suit la version en service : revenir à la version par défaut l'efface, revenir à une autre version du catalogue la choisit.
    engine_update::sync_choice(&engines, id, &upstream::listed(&engines, id));
    // Le serveur a été arrêté pour l'essai : la prochaine dictée lance le programme rétabli.
    let program = engines.join(id).join(&gone.to).join(program_name(id));
    if id == "whisper" {
        app.whisper.shared_binary().set(program, Origin::Managed);
    } else {
        app.llama.launcher().shared_binary().set(program, Origin::Managed);
    }
    Ok(gone)
}

/// Branche le retour automatique sur les serveurs de whisper et de llama.cpp ; rend les surveillances (leur message va à la page).
pub fn watch(app: &App) -> Vec<Arc<Watch>> {
    let Some(engines) = scriibe_engines::engines_folder() else { return Vec::new() };
    let version = update::current_version();
    let make = |id: &'static str, label: &'static str, binary: Arc<Binary>| {
        let config = app.config.clone();
        let log: Arc<dyn Log> = app.log.clone();
        let rt = runtime(log.clone());
        let trial: rollback::TrialFn = Box::new(move |program: &Path| {
            // Les options obligatoires de la version précédente ne sont plus connues ici : l'essai vérifie démarrage et requête.
            try_program(&rt, id, program, &[], &config.settings(), config.folder())
        });
        Watch::new(engines.clone(), id, label, program_name(id), version, binary, trial, log)
    };
    let whisper = make("whisper", "whisper.cpp", app.whisper.shared_binary());
    let llama = make("llama", "llama.cpp", app.llama.launcher().shared_binary());
    for (watch, set) in [(whisper.clone(), true), (llama.clone(), false)] {
        let hook: scriibe_engines::server::StartHook = Arc::new(move |report| {
            let watch = watch.clone();
            // L'essai de la version précédente peut durer : hors du fil de la dictée.
            std::thread::spawn(move || watch.report(report));
        });
        if set {
            app.whisper.set_start_hook(hook);
        } else {
            app.llama.set_start_hook(hook);
        }
    }
    vec![whisper, llama]
}

/// Le message du dernier retour automatique de chaque moteur (« llama.cpp b8123 n'a pas démarré, retour à b8001 »).
pub fn notices(watches: &[Arc<Watch>]) -> Vec<String> {
    let mut notices: Vec<String> = watches.iter().filter_map(|w| w.notice.lock().ok().and_then(|n| n.clone())).collect();
    // Une mise en service ratée au premier démarrage de cette version : la page le dit.
    let first =
        scriibe_engines::engines_folder().and_then(|engines| engine_update::first_start_notice(&engines, update::current_version()));
    notices.extend(first);
    notices
}

#[cfg(test)]
mod tests {
    use super::*;
    use scriibe_core::settings::TranscriptionEngine;
    use scriibe_engines::managed::{EngineFile, Lifecycle};

    /// L'alerte « Ne dicte pas » suit le serveur : un test de versions, ou un essai de version en cours (même sur une erreur : le garde se
    /// libère à la sortie de `try_program`, quelle qu'elle soit).
    #[test]
    fn engine_busy_reports_a_test_or_a_running_trial() {
        assert_eq!(engine_busy(true), Some("test"), "le test prime");
        let guard = TrialRunning::begin();
        assert_eq!(engine_busy(false), Some("trial"));
        assert_eq!(engine_busy(true), Some("test"));
        drop(guard);
    }

    fn engine(variants: &[&str]) -> ManagedEngine {
        let file = EngineFile { name: "z.zip".into(), size: 1, sha256: [0; 32], root: None, required_options: Vec::new() };
        ManagedEngine::new(
            "llama",
            Lifecycle::Server,
            "b2",
            variants.iter().map(|v| ("windows-x64".to_string(), v.to_string(), file.clone())).collect(),
        )
    }

    #[test]
    fn only_the_engines_in_service_are_fetched_and_tried() {
        let mut settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..Default::default() };
        settings.cleanup_engine = CleanupEngine::LlamaCpp;
        settings.cleanup_enabled = true;
        assert_eq!(in_service(&settings), ["whisper", "llama"]);
        settings.cleanup_enabled = false;
        assert_eq!(in_service(&settings), ["whisper"], "mise au propre coupée : pas de llama.cpp");
        settings.cleanup_enabled = true;
        settings.cleanup_engine = CleanupEngine::OpenRouter;
        settings.transcription_engine = TranscriptionEngine::Deepgram;
        assert!(in_service(&settings).is_empty(), "moteurs en ligne : rien à télécharger");
    }

    /// Relecture du lot 3, I2 : avec « moteurs du système » et un programme du système trouvé, le moteur géré n'est ni téléchargé ni
    /// essayé (un essai raté refuserait toute mise à jour) ; sans programme du système, il reste en service (recours).
    #[test]
    fn a_system_engine_that_wins_is_not_fetched_or_tried() {
        let mut settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..Default::default() };
        settings.cleanup_engine = CleanupEngine::LlamaCpp;
        settings.cleanup_enabled = true;
        settings.use_system_engines = true;
        assert!(in_service_with(&settings, &|_| true).is_empty());
        assert_eq!(in_service_with(&settings, &|id| id == "llama"), ["whisper"], "seul le moteur du système qui existe passe avant");
        assert_eq!(in_service_with(&settings, &|_| false), ["whisper", "llama"], "aucun programme du système : le géré reste en service");
    }

    #[test]
    fn the_variant_follows_the_engine_in_service() {
        let both = engine(&["cpu", "vulkan"]);
        let v = |e: &ManagedEngine, cur: Option<&str>, legacy: bool, gpu: bool| variant_for(e, "windows-x64", cur, legacy, gpu);
        assert_eq!(v(&both, Some("b1-vulkan"), false, false).as_deref(), Some("vulkan"));
        assert_eq!(v(&both, Some("b1-cpu"), true, false).as_deref(), Some("cpu"));
        assert_eq!(v(&both, None, true, false).as_deref(), Some("vulkan"), "ancien rangement Vulkan");
        assert_eq!(v(&both, None, false, false).as_deref(), Some("cpu"), "aucune carte : processeur");
        assert_eq!(variant_for(&engine(&["metal"]), "windows-x64", Some("b1-cpu"), false, false).as_deref(), Some("metal"));
        assert_eq!(variant_for(&both, "linux-x64", None, false, false), None, "rien pour ce système");
    }

    /// Tâche 4 : installation neuve, Vulkan quand une carte compatible est détectée (NVIDIA ou Radeon : la détection ne distingue pas
    /// les marques, `Gpu::is_capable`), processeur sinon.
    /// Tâche 5 : whisper.cpp CUDA est une bêta que le testeur doit valider : jamais choisie par défaut, ni sur installation neuve, ni sur
    /// carte NVIDIA (le drapeau carte ne concerne que llama.cpp) ; gardée seulement si elle est déjà en service.
    #[test]
    fn whisper_cuda_is_never_chosen_by_default() {
        let mut whisper = engine(&["cpu", "cuda"]);
        whisper.id = "whisper".into();
        assert_eq!(variant_for(&whisper, "windows-x64", None, false, false).as_deref(), Some("cpu"));
        assert_eq!(
            variant_for(&whisper, "windows-x64", Some("b5907-cpu"), false, false).as_deref(),
            Some("cpu"),
            "pas de bascule d'office"
        );
        assert_eq!(
            variant_for(&whisper, "windows-x64", Some("b5907-cuda"), false, false).as_deref(),
            Some("cuda"),
            "gardée une fois choisie"
        );
        let cuda_only = engine(&["cuda"]);
        assert_eq!(variant_for(&cuda_only, "windows-x64", None, false, false).as_deref(), Some("cuda"), "seul fichier du manifeste");
    }

    #[test]
    fn a_fresh_install_takes_vulkan_with_a_capable_card() {
        let both = engine(&["cpu", "vulkan"]);
        for (card, gpu) in [("NVIDIA GeForce GTX 1650", true), ("AMD Radeon RX 6600", true), ("aucune carte", false)] {
            let want = if gpu { "vulkan" } else { "cpu" };
            assert_eq!(variant_for(&both, "windows-x64", None, false, gpu).as_deref(), Some(want), "{card}");
        }
        assert_eq!(variant_for(&engine(&["cpu"]), "windows-x64", None, false, true).as_deref(), Some("cpu"), "pas de Vulkan au manifeste");
    }

    /// Tâche 4 : une installation existante sur processeur n'est pas basculée d'office ; Vulkan est seulement proposé.
    #[test]
    fn an_existing_cpu_install_is_offered_vulkan_not_switched() {
        let both = engine(&["cpu", "vulkan"]);
        assert_eq!(variant_for(&both, "windows-x64", Some("b1-cpu"), false, true).as_deref(), Some("cpu"), "reste sur processeur");
        assert!(vulkan_proposed(true, Some("cpu"), true), "carte + processeur : proposé");
        assert!(!vulkan_proposed(true, Some("cpu"), false), "aucune carte : rien à proposer");
        assert!(!vulkan_proposed(true, Some("vulkan"), true), "déjà Vulkan");
        assert!(!vulkan_proposed(true, None, true), "pas de moteur géré en service");
        assert!(!vulkan_proposed(false, Some("cpu"), true), "pas de variante Vulkan pour ce système");
    }

    #[test]
    fn a_versioned_folder_without_mark_is_reported_with_its_repair_button() {
        let engines = std::env::temp_dir().join(format!("scriibe-abimes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&engines);
        let variant = default_variant();
        for id in ["whisper", "llama"] {
            let folder = engines.join(id).join(format!("b1-{variant}"));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join(program_name(id)), "programme").unwrap();
        }
        let current = serde_json::json!({"whisper": format!("b1-{variant}"), "llama": format!("b1-{variant}")});
        std::fs::write(engines.join(CURRENT_ENGINES_FILE), current.to_string()).unwrap();
        // Les deux refusés à la fois, chacun avec son bouton et sa version.
        let found = damaged(&engines);
        assert_eq!(found.iter().map(|d| (d.id, d.version.as_str())).collect::<Vec<_>>(), [("whisper", "b1"), ("llama", "b1")]);
        assert!(found.iter().all(|d| d.program.is_some()), "{found:?}");
        // Rien en service : rien à réparer.
        std::fs::remove_file(engines.join(CURRENT_ENGINES_FILE)).unwrap();
        assert!(damaged(&engines).is_empty());
        let _ = std::fs::remove_dir_all(&engines);
    }

    #[test]
    fn strict_offline_refuses_the_repair_before_any_download() {
        assert_eq!(repair_refusal(true, false), Some(scriibe_core::offline::ENGINE_DOWNLOAD));
        assert_eq!(repair_refusal(false, true), Some("déjà en cours"));
        assert_eq!(repair_refusal(false, false), None);
    }
}
