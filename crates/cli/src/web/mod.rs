//! L'interface locale : un petit serveur sur 127.0.0.1 (port libre, adresse secrète) qui sert une page web et ses commandes. Elle permet,
//! sans taper de commande : de voir ce qui est installé, de télécharger ce qui manque (après confirmation), d'enregistrer une phrase du
//! banc de dictée de Scribe et de voir ce que Whisper a entendu, ce qui serait collé, les contrôles et les temps, puis de copier un rapport.

mod assets;
mod backup;
mod bench_view;
pub(crate) mod catalog;
mod commands_io;
pub(crate) mod data;
mod dictionary_io;
pub(crate) mod downloads;
pub(crate) mod engines_step;
mod engines_test;
mod export;
mod first_launch;
pub(crate) mod hub;
mod import;
pub(crate) mod manifest;
mod permissions_view;
mod profiles_io;
mod sinks;
mod trial;
mod uninstall;
mod unsloth_load;
pub(crate) mod update;
mod user_file_io;

pub(crate) use profiles_io::switch as switch_profile;
pub use sinks::{SwitchHistory, SwitchPaster, TeeIndicator, TestSinks};
pub use update::current_version as app_version;
pub use update::remove_leftovers as remove_update_leftovers;
pub use update::report as update_report;
pub use update::{launch_reverted, revert as revert_previous, Relaunch};

/// Les identifiants des éléments de la page Installation (l'assistant vérifie que ce qu'il demande existe).
#[cfg(test)]
pub fn download_ids() -> Vec<&'static str> {
    downloads::ITEMS.iter().map(|i| i.id).collect()
}

use crate::app::{models_folder, App};
use crate::assistant;
use crate::overlay::OverlayModel;
use downloads::{Downloads, Progress};
use profiles_io::{given, guard, Failure};
use scriibe_core::bench;
use scriibe_core::bench_archive::{self, BenchRun, BenchSetup};
use scriibe_core::dictionary::{dedup_corrections, word_key, Correction, UserDictionary};
use scriibe_core::history::Cleanup;
use scriibe_core::microphone::MicLevel;
use scriibe_core::settings::{is_device_name, owner_of, AppSettings, CleanupEngine, Owner, TranscriptionEngine};
use scriibe_engines::cpp_runtime::{CppRuntime, CppRuntimeProbe};
use scriibe_engines::fs::RealFs;
use scriibe_engines::llama::{self, LlamaLauncher};
use scriibe_engines::managed;
use scriibe_engines::runtime::{KeyKind, Log};
use scriibe_engines::server::Launcher;
use scriibe_engines::whisper::{self, WhisperLauncher};
use scriibe_platform::audio::Recording;
use scriibe_platform::bench_store::BenchStore;
use scriibe_platform::storage::{FileConfig, FileHistory};
use scriibe_platform::ui_state::UiStateStore;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tiny_http::{Header, Method, Request, Response, Server};

pub struct Context {
    app: Arc<App>,
    /// Retour automatique des moteurs gérés (lot 3) : leur dernier message va à la page Installation.
    engine_watches: Vec<Arc<scriibe_engines::rollback::Watch>>,
    history: Arc<FileHistory>,
    bench: BenchStore,
    /// Les états d'affichage de la page (cartes repliées…), retenus d'un lancement à l'autre : le stockage du navigateur repart vide (port libre à chaque fois).
    ui_state: UiStateStore,
    overlay: Arc<OverlayModel>,
    sinks: Arc<TestSinks>,
    downloads: Arc<Downloads>,
    /// Installe un moteur des boutons de la page Installation avec essai et bascule (comme la mise à jour).
    engine_installer: downloads::EngineInstaller,
    /// « Tester » une version d'un moteur et la veille des nouvelles versions : résultats et prises du micro en mémoire seulement.
    engine_test: Arc<engines_test::EngineTest>,
    /// Le chargement d'un modèle du catalogue par Unsloth Desktop (un seul à la fois) et son avancement.
    unsloth_loads: Arc<unsloth_load::UnslothLoads>,
    updater: Arc<update::Updater>,
    /// Dernière version trouvée par « Chercher » : c'est elle, vue et confirmée, que « Installer » télécharge.
    found: Mutex<Option<update::Latest>>,
    token: String,
    port: u16,
    last: Mutex<Option<Recording>>,
    recording_since: Mutex<Option<Instant>>,
    /// Ce que la touche globale n'a pas pu démarrer (affiché dans l'état).
    keys_error: Mutex<Option<String>>,
    /// La machine, mesurée à la première demande de l'assistant (la recherche des cartes graphiques prend quelques secondes).
    machine: Mutex<Option<scriibe_platform::machine::MachineInfo>>,
    /// Ce que la capture de touche en cours règle : « dictation » ou « translate ».
    capture_kind: Mutex<String>,
    /// Les touches que la page dit tenues pendant une capture (la fenêtre de Scriibe ne reçoit rien du crochet quand elle a le focus).
    capture_held: Mutex<Vec<scriibe_core::hotkey::Key>>,
    /// La dernière capture refusée écrite au journal (type, touches, refus) : la page relit l'état plusieurs fois par seconde, le refus
    /// n'est noté qu'une fois par capture.
    capture_refusal_logged: Mutex<String>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Version affichée dans la page : le numéro et le commit compilé, sinon « dev ».
pub fn build_id() -> String {
    format!("{} ({})", update::current_version(), update::current_commit().map_or("dev", |s| &s[..s.len().min(7)]))
}

/// Démarre le serveur dans un fil et rend son adresse complète.
pub fn start(
    app: Arc<App>,
    history: Arc<FileHistory>,
    sinks: Arc<TestSinks>,
    overlay: Arc<OverlayModel>,
    keys_error: Option<String>,
) -> Result<(Arc<Context>, String), String> {
    let server = Server::http("127.0.0.1:0").map_err(|e| format!("serveur local impossible : {e}"))?;
    let port = server.server_addr().to_ip().map(|a| a.port()).ok_or("port inconnu")?;
    let token = scriibe_core::modes::new_id();
    let url = format!("http://127.0.0.1:{port}/{token}/");
    scriibe_core::offline::set_strict(app.config.settings().strict_offline);
    let _ = PAGE_LOG.set(app.log.clone());
    let bench = BenchStore::open(BenchStore::standard_folder(app.config.folder()));
    let ui_state = UiStateStore::new(app.config.folder());
    app.prefill.set_url(url.clone());
    let engine_watches = engines_step::watch(&app);
    let updater = Arc::new(update::Updater::default());
    updater.set_engine_step(engines_step::step(app.clone()));
    let engine_installer = engines_step::installer(app.clone());
    let context = Arc::new(Context {
        engine_watches,
        app,
        history,
        bench,
        ui_state,
        overlay,
        sinks,
        downloads: Arc::new(Downloads::default()),
        engine_installer,
        engine_test: Arc::default(),
        unsloth_loads: Arc::default(),
        updater,
        found: Mutex::new(None),
        token,
        port,
        last: Mutex::new(None),
        recording_since: Mutex::new(None),
        keys_error: Mutex::new(keys_error),
        machine: Mutex::new(None),
        capture_kind: Mutex::new("dictation".into()),
        capture_held: Mutex::new(Vec::new()),
        capture_refusal_logged: Mutex::new(String::new()),
    });
    let shared = context.clone();
    std::thread::Builder::new()
        .name("scriibe-page".into())
        .spawn(move || {
            for request in server.incoming_requests() {
                let context = shared.clone();
                // Un fil par requête : un essai de plusieurs secondes ne bloque pas le vumètre ni la progression.
                std::thread::spawn(move || handle(&context, request));
            }
        })
        .map_err(|e| e.to_string())?;
    spawn_update_checker(&context);
    spawn_first_start(&context);
    Ok((context, url))
}

/// Au premier démarrage d'une version venue d'une mise à jour sans étape des moteurs (0.15 ou avant), met en service les moteurs du
/// manifeste (télécharger, essayer, basculer : `engines_step::first_start`). Une minute après le lancement, puis toutes les minutes tant
/// qu'une dictée est en cours (au plus un quart d'heure) ; hors ligne, rien n'est noté et le démarrage suivant réessaie. Sans effet si
/// ce n'est pas attendu.
fn spawn_first_start(ctx: &Arc<Context>) {
    let app = ctx.app.clone();
    let _ = std::thread::Builder::new().name("scriibe-moteurs-demarrage".into()).spawn(move || {
        for _ in 0..15 {
            std::thread::sleep(Duration::from_secs(60));
            if first_start_tick(&app.config.settings(), || engines_step::first_start(&app)) == FirstStartTick::Stop {
                return;
            }
        }
    });
}

/// Ce que fait un tour de la mise en service des moteurs au premier démarrage : continuer (un tour plus tard) ou s'arrêter.
#[derive(Debug, PartialEq, Eq)]
enum FirstStartTick {
    Again,
    Stop,
}

/// Un tour de `spawn_first_start`. **Hors ligne strict** : rien ne part (`run`, qui télécharge, n'est pas appelé) et l'état « dû » n'est pas
/// touché : la mise en service reste due pour un démarrage sans l'option, ou pour un tour suivant si l'option est décochée entre-temps.
fn first_start_tick(settings: &AppSettings, run: impl FnOnce() -> scriibe_engines::engine_update::FirstStart) -> FirstStartTick {
    use scriibe_engines::engine_update::FirstStart;
    if settings.strict_offline {
        return FirstStartTick::Again;
    }
    match run() {
        FirstStart::Busy => FirstStartTick::Again,
        FirstStart::NotDue | FirstStart::Offline(_) | FirstStart::Failed(_) | FirstStart::Done(_) => FirstStartTick::Stop,
    }
}

/// Le délai entre deux vérifications automatiques de nouvelle version.
const UPDATE_CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

/// Cherche une nouvelle version toutes les 6 heures (d'abord 30 s après le lancement), si le réglage est actif. Une requête légère vers
/// GitHub (la dernière Release publique), rien d'autre ne part ; une erreur (réseau coupé) est notée au journal et réessayée à l'heure.
fn spawn_update_checker(ctx: &Arc<Context>) {
    let ctx = ctx.clone();
    let _ = std::thread::Builder::new().name("scriibe-update".into()).spawn(move || {
        std::thread::sleep(Duration::from_secs(30));
        let mut last: Option<Instant> = None;
        loop {
            update_check_tick(&ctx.app.config.settings(), ctx.app.config.folder(), ctx.app.log.as_ref(), &mut last, &update::latest);
            std::thread::sleep(Duration::from_secs(60));
        }
    });
}

/// La vérification automatique est-elle due ? Réglage `check_updates` actif **et** pas de hors ligne strict (D2 : la vérification d'elle-même
/// est coupée ; « Chercher » / « Vérifier maintenant » reste, c'est un clic), et six heures passées depuis la précédente.
fn auto_check_due(settings: &AppSettings, last: Option<Instant>) -> bool {
    settings.check_updates && !settings.strict_offline && last.is_none_or(|t| t.elapsed() >= UPDATE_CHECK_EVERY)
}

/// Un tour (chaque minute) du vérificateur automatique : `latest` n'est appelé que si la vérification est due (donc jamais en hors ligne strict).
fn update_check_tick(
    settings: &AppSettings,
    folder: &std::path::Path,
    log: &dyn Log,
    last: &mut Option<Instant>,
    latest: &dyn Fn() -> Result<update::Latest, String>,
) {
    if !auto_check_due(settings, *last) {
        return;
    }
    *last = Some(Instant::now());
    match latest() {
        Ok(latest) => {
            // Une version déjà refusée (elle n'a pas démarré) n'est plus proposée d'elle-même, ni une plus ancienne ; seule une
            // version plus récente l'est. « Chercher » à la main la montre toujours : « réessayer ».
            let skipped = scriibe_platform::pending_update::auto_check_skips(folder, &latest.version);
            let found = (latest.is_newer() && !skipped).then(|| latest.available());
            if let Some(v) = &found {
                log.write(&format!("mise à jour: nouvelle version disponible ({})", v.version));
            }
            update::set_available(found);
        }
        Err(e) => log.write(&format!("mise à jour: vérification impossible ({e})")),
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("en-tête valide")
}

/// Le journal des réponses en échec (posé au démarrage du serveur de la page) et la dernière ligne écrite : la page interroge en boucle,
/// une même erreur n'est notée qu'une fois de suite.
static PAGE_LOG: std::sync::OnceLock<Arc<dyn scriibe_engines::runtime::Log>> = std::sync::OnceLock::new();
static LAST_PAGE_ERROR: Mutex<String> = Mutex::new(String::new());

/// La ligne à consigner pour une réponse en échec (`None` : réussite). Sans le jeton de l'adresse ni ses paramètres.
fn page_error_line(url: &str, status: u16, body: &Value) -> Option<String> {
    if status < 400 && body["ok"] != json!(false) {
        return None;
    }
    let path = url.trim_start_matches('/').split_once('/').map_or("", |(_, p)| p).split('?').next().unwrap_or("");
    Some(format!("page: échec de « {path} » ({status}) : {}", body["error"].as_str().unwrap_or("sans message")))
}

fn reply_json(request: Request, status: u16, body: &Value) {
    if let (Some(log), Some(line)) = (PAGE_LOG.get(), page_error_line(request.url(), status, body)) {
        let mut last = LAST_PAGE_ERROR.lock().unwrap_or_else(|p| p.into_inner());
        if *last != line {
            log.write(&line);
            *last = line;
        }
    }
    let response = Response::from_string(body.to_string())
        .with_status_code(status)
        .with_header(header("Content-Type", "application/json; charset=utf-8"))
        .with_header(header("Cache-Control", "no-store"));
    let _ = request.respond(response);
}

fn ok(request: Request, body: Value) {
    reply_json(request, 200, &body);
}

fn fail(request: Request, status: u16, message: &str) {
    reply_json(request, status, &json!({"ok": false, "error": message}));
}

/// La réponse d'une requête qui écrit chez l'utilisateur actif : refusée en 409 avec `stale` si ce n'est plus lui (la page se recharge).
fn guarded(request: Request, result: Result<Value, Failure>) {
    match result {
        Ok(body) => ok(request, body),
        Err(Failure::Stale) => reply_json(
            request,
            409,
            &json!({"ok": false, "stale": true, "error": scriibe_platform::profiles::ProfileError::Stale.message()}),
        ),
        Err(Failure::Refused(message)) => fail(request, 400, &message),
        Err(Failure::Failed(message)) => fail(request, 500, &message),
    }
}

/// Les routes qui font sortir une requête de l'ordinateur sur un geste de l'utilisateur : modèles (résoudre, télécharger), recherche
/// Hugging Face, mise à jour de Scriibe (chercher, versions, vérifier, réinstaller, installer). Refusées en hors ligne strict.
fn outgoing_gesture(method: &Method, path: &str) -> Option<scriibe_core::offline::Outgoing> {
    use scriibe_core::offline::Outgoing;
    if *method != Method::Post {
        return None;
    }
    match path {
        "api/downloads/resolve" | "api/downloads/start" | "api/premier-lancement/plan" | "api/premier-lancement/installer" => {
            Some(Outgoing::ModelDownload)
        }
        "api/hub/look" => Some(Outgoing::HubSearch),
        "api/unsloth/load" => Some(Outgoing::UnslothLoad),
        "api/update/check" | "api/update/versions" | "api/update/version-check" | "api/update/reinstall-check" | "api/update/install" => {
            Some(Outgoing::ScriibeUpdate)
        }
        _ => None,
    }
}

fn handle(ctx: &Context, mut request: Request) {
    // Seule la page ouverte depuis cette machine, avec l'adresse secrète, peut parler au serveur.
    let host_ok = request.headers().iter().any(|h| h.field.equiv("Host") && h.value.as_str() == format!("127.0.0.1:{}", ctx.port));
    let url = request.url().to_string();
    let prefix = format!("/{}/", ctx.token);
    let Some(path) = url.strip_prefix(&prefix).map(|p| p.split('?').next().unwrap_or("").to_string()).filter(|_| host_ok) else {
        let _ = request.respond(Response::from_string("Introuvable").with_status_code(404));
        return;
    };
    let mut body = String::new();
    let _ = request.as_reader().read_to_string(&mut body);
    let input: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    // Hors ligne strict (C2, R2) : l'état de l'option est relu à chaque requête, pour les fonctions réseau qui n'ont pas les réglages
    // (second rempart), et les gestes qui sortent de l'ordinateur sont refusés ici, **avant** tout travail (403, rien n'est envoyé).
    let strict = ctx.app.config.settings().strict_offline;
    scriibe_core::offline::set_strict(strict);
    if let Some(message) = outgoing_gesture(request.method(), &path).and_then(|what| scriibe_core::offline::outgoing_refusal(strict, what))
    {
        return fail(request, 403, message);
    }
    match (request.method().clone(), path.as_str()) {
        (Method::Get, "api/status") => ok(request, status(ctx)),
        // Les packs de langue livrés : la liste (code, nom), puis la traduction de l'interface d'un pack (« texte français » → traduction).
        (Method::Get, "api/langues") => ok(request, crate::langues::list()),
        // La carte « Langues » des Réglages : packs livrés, packs ajoutés (acceptés ou écartés, avec la raison), dossier où les poser.
        (Method::Get, "api/langues/etat") => ok(request, crate::langues::status()),
        // « Ouvrir le dossier des langues » : le crée au besoin, puis l'ouvre dans le gestionnaire de fichiers du système.
        (Method::Post, "api/langues/dossier") => match scriibe_core::packs::added_folder() {
            Some(folder) => match std::fs::create_dir_all(folder) {
                Ok(()) => {
                    scriibe_platform::open::open(&folder.to_string_lossy());
                    ok(request, json!({"ok": true}))
                }
                Err(e) => fail(request, 500, &format!("impossible de créer le dossier des langues ({e})")),
            },
            None => fail(request, 500, "dossier des langues inconnu"),
        },
        (Method::Get, p) if p.starts_with("api/langues/") && p.ends_with("/interface") => {
            let code = &p["api/langues/".len()..p.len() - "/interface".len()];
            match crate::langues::pack(code) {
                Some(pack) => ok(request, json!(pack.interface)),
                None => fail(request, 404, "langue inconnue"),
            }
        }
        // L'Aide d'un pack (Markdown) : celle de la langue, sinon l'anglaise, sinon la française ; `code` dit laquelle est servie.
        (Method::Get, p) if p.starts_with("api/langues/") && p.ends_with("/aide") => {
            let code = &p["api/langues/".len()..p.len() - "/aide".len()];
            match crate::langues::help(code) {
                Some((served, text)) => ok(request, json!({"code": served, "text": text})),
                None => fail(request, 404, "aide introuvable"),
            }
        }
        // Les états d'affichage gardés (lus une fois avant d'afficher la page) et leur mise à jour par fragment. Jamais d'erreur côté page : sans réponse, elle garde ses états en mémoire.
        (method @ (Method::Get | Method::Post), "api/ui-state") => {
            match scriibe_platform::ui_state::route(&ctx.ui_state, method == Method::Post, &input) {
                Ok(state) => ok(request, state),
                Err(message) => fail(request, 500, &message),
            }
        }
        // L'état de la dictée seul, léger : la ligne d'état de la barre latérale le relit chaque seconde.
        (Method::Get, "api/activity") => ok(
            request,
            json!({"recording": ctx.app.controller.is_recording(), "busy": ctx.app.controller.is_busy(), "keys_error": lock(&ctx.keys_error).clone(), "prefill": ctx.app.prefill.has_pending(), "nav": ctx.app.prefill.has_nav(),
                   "engine_busy": engines_step::engine_busy(ctx.engine_test.is_running())}),
        ),
        // La pastille d'un message qui cite une carte a été cliquée : la fenêtre principale s'ouvre sur cette carte (la page prend la demande).
        (Method::Post, "api/overlay/open") => {
            let opened = ctx.app.prefill.request_nav(input["kind"].as_str().unwrap_or(""), input["id"].as_str().unwrap_or(""));
            if opened {
                ctx.overlay.dismiss();
            }
            ok(request, json!({"ok": opened}))
        }
        (Method::Post, "api/nav") => {
            let target = ctx.app.prefill.take_nav().map(|(kind, id)| json!({"kind": kind, "id": id}));
            ok(request, json!({"target": target}))
        }
        // Une deuxième Scriibe lancée par l'utilisateur demande de montrer cette fenêtre, puis s'arrête.
        (Method::Post, "api/instance/show") => {
            scriibe_platform::open::open(&format!("http://127.0.0.1:{}/{}/", ctx.port, ctx.token));
            ok(request, json!({"ok": true}));
        }
        // La page prend le texte d'« Ajouter au dictionnaire » par la voix (une seule fois ; jamais écrit ailleurs qu'en mémoire).
        (Method::Post, "api/prefill") => ok(
            request,
            json!({"heard": ctx.app.prefill.take().map(|t| t.expose().to_string()), "can_correct": ctx.app.prefill.can_correct()}),
        ),
        // La page a validé le mot dans le dictionnaire : le corriger aussi dans l'appli d'origine (une seule fois ; rien n'est collé si la
        // sélection n'y est plus). Seul le mot écrit arrive ici ; les raisons du refus sont des textes fixes.
        (Method::Post, "api/prefill/correct") => {
            let written = input["written"].as_str().unwrap_or("");
            match ctx.app.prefill.take_correction() {
                None => ok(request, json!({"ok": false, "error": "la demande a expiré"})),
                Some((origin, original)) => match ctx.app.controller.correct_origin(&origin, &original, written) {
                    Ok(()) => ok(request, json!({"ok": true})),
                    Err(why) => ok(request, json!({"ok": false, "error": why})),
                },
            }
        }
        (Method::Get, "api/phrases") => ok(request, phrases(ctx.app.config.settings().language)),
        (Method::Get, "api/signs") => ok(
            request,
            json!({"signs": scriibe_core::packs::signs().iter().map(|s| json!({
                "said": s.said,
                "written": s.written,
                // Pour n'afficher que les signes de la langue de l'interface (les signes anglais restent actifs en dictée anglaise) :
                // le code de la langue du signe, ou « both » pour un signe commun (ceux de Scribe, actifs sauf en dictée espagnole seule).
                "langs": if s.common { "both" } else { s.lang },
            })).collect::<Vec<_>>()}),
        ),
        // Carte « Commandes vocales » : les commandes, leurs phrases par défaut et en vigueur, puis le contrôle d'une phrase ou d'un raccourci.
        (Method::Get, "api/commands") => ok(request, commands_view(&ctx.app.config.settings())),
        // Exporter et importer les commandes perso : aperçu d'abord, rien d'écrit avant l'accord, la fusion ajoute sans remplacer.
        (Method::Post, "api/commands/export") => ok(request, commands_io::export(&ctx.app.config.settings())),
        (Method::Post, "api/commands/import/read") => ok(request, commands_io::read(&ctx.app.config.settings(), &input)),
        (Method::Post, "api/commands/import/apply") => guarded(
            request,
            (|| {
                let _guard = guard(&ctx.app.config, given(&input))?;
                let mut settings = ctx.app.config.settings();
                let outcome = commands_io::apply_pending(&mut settings, &input).map_err(Failure::Refused)?;
                ctx.app.config.save_settings(&settings).map_err(|e| Failure::Failed(e.to_string()))?;
                commands_io::consume();
                Ok(commands_io::outcome_json(&outcome))
            })(),
        ),
        // L'interrupteur d'une commande (page Commandes vocales) : écrit sous le verrou de réglages, chez l'utilisateur actif.
        (Method::Post, "api/commands/enabled") => guarded(
            request,
            (|| {
                let _guard = guard(&ctx.app.config, given(&input))?;
                let enabled = input["enabled"].as_bool().ok_or_else(|| Failure::Refused("interrupteur illisible".into()))?;
                let mut settings = ctx.app.config.settings();
                scriibe_core::commands::set_enabled(&mut settings, input["id"].as_str().unwrap_or(""), enabled)
                    .map_err(Failure::Refused)?;
                ctx.app.config.save_settings(&settings).map_err(|e| Failure::Failed(e.to_string()))?;
                Ok(json!({"ok": true, "disabled": ctx.app.config.settings().disabled_commands}))
            })(),
        ),
        (Method::Post, "api/commands/import/cancel") => ok(request, commands_io::cancel()),
        // Un modèle d'adresse de site de recherche : l'hôte qu'il fixe, ou la raison (texte fixe, traduit par la page) du refus.
        (Method::Post, "api/web-searches/check") => ok(
            request,
            match scriibe_core::web_search::check_template(input["url"].as_str().unwrap_or("")) {
                Ok(host) => json!({"ok": true, "host": host}),
                Err(why) => json!({"ok": false, "error": why.reason()}),
            },
        ),
        // Le texte d'un extrait tel qu'il serait gardé (fins de ligne unifiées, bords nettoyés), ou la raison du refus (texte fixe, traduit par la page).
        (Method::Post, "api/snippets/check") => ok(
            request,
            match scriibe_core::snippet::clean_text(input["text"].as_str().unwrap_or("")) {
                Some(text) => json!({"ok": true, "text": text}),
                None => json!({"ok": false, "error": "Le texte doit être non vide et ne pas dépasser 5 000 signes"}),
            },
        ),
        // Les applications installées (liste fraîche, triée par nom) où la personne choisit celles que la voix peut ouvrir : identifiant et nom.
        (Method::Get, "api/installed-apps") => ok(
            request,
            json!({"apps": scriibe_platform::installed_apps::installed_apps().iter().map(|a| json!({"id": a.id, "name": a.name})).collect::<Vec<_>>()}),
        ),
        (Method::Post, "api/commands/validate-phrase") => ok(request, validate_command_phrase(&ctx.app.config.settings(), &input)),
        (Method::Post, "api/commands/validate-shortcut") => ok(
            request,
            match scriibe_core::shortcut::Shortcut::parse(input["text"].as_str().unwrap_or("")) {
                Some(shortcut) => json!({"ok": true, "label": shortcut.to_string()}),
                None => json!({"ok": false}),
            },
        ),
        (Method::Get, "api/trial/samples") => {
            ok(request, json!({"samples": scriibe_core::clean_test::samples_for(ctx.app.config.settings().language)}))
        }
        (Method::Post, "api/trial/samples") => {
            let mut settings = ctx.app.config.settings();
            if let Some(choice) = input["mode"].as_str() {
                settings.set_mode_choice(choice);
            }
            ok(request, json!({"samples": trial::sample_list(&settings, settings.language)}))
        }
        (Method::Post, "api/trial/sample") => ok(request, trial::sample(ctx, &input)),
        (Method::Post, "api/trial/candidate") => ok(request, trial::candidate(ctx, &input)),
        (Method::Post, "api/pick-file") => ok(request, pick_file(input["kind"].as_str().unwrap_or(""))),
        (Method::Post, "api/pick-folder") => ok(request, pick_folder()),
        (Method::Get, "api/models/lm-studio") => ok(request, json!({"path": lm_studio_folder().map(|p| p.display().to_string())})),
        (Method::Post, "api/sounds/play") => {
            let volume = input["volume"].as_f64().unwrap_or(0.5);
            ctx.app.platform.sounds.play(input["name"].as_str().unwrap_or(""), volume);
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/local-models") => ok(request, local_models(ctx, input["engine"].as_str().unwrap_or(""))),
        (Method::Get, "api/llama/devices") => ok(request, json!({"lines": llama_devices(ctx)})),
        (Method::Get, "api/log") => ok(request, json!({"lines": log_tail(ctx, 60)})),
        (Method::Get, "api/bench/runs") => {
            ok(request, json!({"runs": ctx.bench.runs().iter().map(bench_view::run_summary).collect::<Vec<_>>()}))
        }
        (Method::Post, "api/bench/save") => match BenchRun::from_value(&input) {
            Some(run) => {
                ctx.bench.save(run);
                ok(request, json!({"ok": true, "deleted": ctx.bench.is_deleted(input["id"].as_str().unwrap_or(""))}))
            }
            None => fail(request, 400, "passage illisible"),
        },
        (Method::Post, "api/bench/discard") => {
            ctx.bench.discard(input["id"].as_str().unwrap_or(""));
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/bench/delete") => {
            ctx.bench.delete(input["id"].as_str().unwrap_or(""));
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/bench/compare") => {
            let runs = ctx.bench.runs();
            let pick = |key: &str| input[key].as_str().and_then(|id| ctx.bench.get(id));
            let pair = match (pick("older"), pick("newer")) {
                (Some(older), Some(newer)) => Some((older, newer)),
                _ => bench_archive::default_pair(&runs).map(|(o, n)| (o.clone(), n.clone())),
            };
            match pair {
                Some((older, newer)) => ok(request, bench_view::comparison(&older, &newer)),
                None => fail(request, 404, "il faut deux passages pour comparer"),
            }
        }
        (Method::Post, "api/keys/capture/start") => {
            *lock(&ctx.capture_kind) = match input["kind"].as_str() {
                Some("translate") => "translate".into(),
                Some("command") => "command".into(),
                _ => "dictation".into(),
            };
            lock(&ctx.capture_held).clear();
            lock(&ctx.capture_refusal_logged).clear();
            ctx.app.controller.start_capture();
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/keys/capture/key") => {
            let key = input["code"].as_str().and_then(scriibe_platform::keys::key_of_web_code);
            if let Some(key) = key {
                let down = input["down"].as_bool().unwrap_or(false);
                let event = scriibe_platform::keys::translate_key(&mut lock(&ctx.capture_held), key, down);
                if let Some(event) = event {
                    ctx.app.controller.feed_capture(event);
                }
            }
            ok(request, json!({"ok": true}))
        }
        // Le clavier de la fenêtre de Scriibe, relayé par la page : le crochet du système n'y reçoit rien.
        // Sous Wayland, les touches viennent du raccourci de GNOME ; relayer aussi celles de la page mêlerait deux sources. Seul un
        // relâchement vu par la page sert : GNOME ne le signale pas quand la fenêtre de Scriibe a le focus (`wayland::release_hint`).
        (Method::Post, "api/keys/page") if gnome_shortcut().is_some() => {
            #[cfg(target_os = "linux")]
            if input["release"].as_bool() == Some(true) || input["down"].as_bool() == Some(false) {
                scriibe_platform::linux::wayland_release_hint();
            }
            ok(request, json!({"ok": true, "wayland": true}))
        }
        (Method::Post, "api/keys/page") => {
            if let Some(editable) = input["editable"].as_bool() {
                ctx.app.controller.set_page_text_field(editable);
            }
            if input["release"].as_bool() == Some(true) {
                ctx.app.controller.release_page_keys();
            } else if let Some(key) = input["code"].as_str().and_then(scriibe_platform::keys::key_of_web_code) {
                ctx.app.controller.handle_page_key(key, input["down"].as_bool().unwrap_or(false));
            }
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/keys/capture/stop") => {
            ctx.app.controller.stop_capture();
            ok(request, json!({"ok": true}))
        }
        (Method::Get, "api/keys/capture") => ok(request, capture_view(ctx)),
        (Method::Get, "api/overlay") => ok(request, overlay_view(ctx)),
        (Method::Post, "api/overlay/preview") => {
            ctx.overlay.preview();
            ok(request, json!({"ok": true}))
        }
        // La croix de la pastille d'erreur, et la taille mesurée de sa capsule (la fenêtre s'y réduit pour devenir cliquable).
        (Method::Post, "api/overlay/dismiss") => {
            ctx.overlay.dismiss();
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/overlay/shape") => {
            ctx.overlay.set_shape(input["width"].as_f64().unwrap_or(0.0), input["height"].as_f64().unwrap_or(0.0));
            ok(request, json!({"ok": true}))
        }
        (Method::Get, "api/assistant") => ok(request, assistant_view(ctx)),
        (Method::Post, "api/assistant/apply") => {
            match assistant_apply(ctx, input["chain"].as_str().unwrap_or(""), input["finish"].as_bool() != Some(false)) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 400, &e),
            }
        }
        (Method::Post, "api/assistant/skip") | (Method::Post, "api/assistant/finish") => match assistant_done(ctx) {
            Ok(()) => ok(request, json!({"ok": true})),
            Err(e) => fail(request, 400, &e),
        },
        (Method::Get, "api/modes") => ok(request, data::modes(&ctx.app.config.settings())),
        (Method::Post, "api/modes/choose") => {
            guarded(request, pick_mode(&ctx.app.config, given(&input), input["choice"].as_str().unwrap_or("")))
        }
        // Exporter un mode personnel : l'utilisateur choisit où enregistrer (boîte « Enregistrer sous » du système).
        (Method::Post, "api/modes/export") => ok(request, export::export_mode(&ctx.app.config.settings(), &input)),
        // Importer un mode : lire et contrôler le fichier (aperçu), puis l'appliquer ou l'abandonner. Rien n'est écrit avant l'accord.
        (Method::Post, "api/modes/import/read") => ok(request, import::read(&ctx.app.config.settings(), &input)),
        (Method::Post, "api/modes/import/apply") => guarded(
            request,
            (|| {
                let _guard = guard(&ctx.app.config, given(&input))?;
                let mut settings = ctx.app.config.settings();
                let outcome = import::apply_pending(&mut settings, &input).map_err(Failure::Refused)?;
                ctx.app.config.save_settings(&settings).map_err(|e| Failure::Failed(e.to_string()))?;
                import::consume();
                Ok(import::outcome_json(&outcome))
            })(),
        ),
        (Method::Post, "api/modes/import/cancel") => ok(request, import::cancel()),
        // Exporter le dictionnaire (l'utilisateur choisit où enregistrer) ; l'importer : aperçu d'abord, rien d'écrit avant l'accord, la fusion
        // ajoute sans jamais remplacer.
        (Method::Post, "api/dictionary/export") => ok(request, dictionary_io::export(&ctx.app.config.dictionary(), &input)),
        (Method::Post, "api/dictionary/import/read") => ok(request, dictionary_io::read(&ctx.app.config.dictionary(), &input)),
        (Method::Post, "api/dictionary/import/apply") => guarded(
            request,
            (|| {
                let _guard = guard(&ctx.app.config, given(&input))?;
                let mut dictionary = ctx.app.config.dictionary();
                let outcome = dictionary_io::apply_pending(&mut dictionary, &input).map_err(Failure::Refused)?;
                ctx.app.config.save_dictionary(&dictionary).map_err(|e| Failure::Failed(e.to_string()))?;
                dictionary_io::consume();
                Ok(dictionary_io::outcome_json(&outcome))
            })(),
        ),
        (Method::Post, "api/dictionary/import/cancel") => ok(request, dictionary_io::cancel()),
        // Tableur : le dictionnaire en CSV (filtrer, trier, regrouper dans Excel, Numbers, LibreOffice), puis le CSV modifié le **remplace**
        // (aperçu de ce qui change d'abord, rien d'écrit avant l'accord).
        (Method::Post, "api/dictionary/sheet/export") => ok(request, dictionary_io::sheet_export(&ctx.app.config.dictionary())),
        (Method::Post, "api/dictionary/sheet/read") => ok(request, dictionary_io::sheet_read(&ctx.app.config.dictionary(), &input)),
        (Method::Post, "api/dictionary/sheet/apply") => guarded(
            request,
            (|| {
                let _guard = guard(&ctx.app.config, given(&input))?;
                let dictionary = dictionary_io::sheet_pending(&input).map_err(Failure::Refused)?;
                ctx.app.config.save_dictionary(&dictionary).map_err(|e| Failure::Failed(e.to_string()))?;
                dictionary_io::sheet_consume();
                Ok(dictionary_view(&dictionary, &ctx.app.config))
            })(),
        ),
        (Method::Post, "api/dictionary/sheet/cancel") => ok(request, dictionary_io::sheet_cancel()),
        (Method::Get, "api/dictionary") => ok(request, dictionary_view(&ctx.app.config.dictionary(), &ctx.app.config)),
        (Method::Post, "api/dictionary") => guarded(request, save_dictionary(ctx, &input)),
        // Les utilisateurs : la liste, créer (vide ou copié de l'actif), renommer, supprimer (mis de côté), changer d'utilisateur.
        (Method::Get, "api/profiles") => ok(request, profiles_io::view(&ctx.app.config)),
        (Method::Post, "api/profiles/create") => guarded(request, profiles_io::create(&ctx.app.config, &input)),
        (Method::Post, "api/profiles/rename") => guarded(request, profiles_io::rename(&ctx.app.config, &input)),
        (Method::Post, "api/profiles/delete") => guarded(request, profiles_io::delete(&ctx.app.config, &input)),
        // Exporter un utilisateur entier (par son identifiant) et en importer un : aperçu d'abord, rien d'écrit avant l'accord, un import crée
        // toujours un nouvel utilisateur.
        (Method::Post, "api/profile/export/preview") => ok(request, user_file_io::export_preview(&ctx.app.config, &input)),
        (Method::Post, "api/profile/export") => ok(request, user_file_io::export(&ctx.app.config, &input)),
        (Method::Post, "api/profile/import/read") => ok(request, user_file_io::read(&input)),
        (Method::Post, "api/profile/import/apply") => guarded(request, user_file_io::apply_pending(&ctx.app.config, &input)),
        (Method::Post, "api/profile/import/cancel") => ok(request, user_file_io::cancel()),
        (Method::Post, "api/profiles/switch") => {
            let busy = ctx.app.controller.is_recording() || ctx.app.controller.is_busy();
            let switched = profiles_io::switch(&ctx.app.config, &ctx.history, busy, input["id"].as_str().unwrap_or(""));
            if let Ok(user) = &switched {
                ctx.app.log.write(&format!("utilisateur: passage à « {} » (demandé par la page)", user.name));
            }
            guarded(request, switched.map(|_| profiles_io::view(&ctx.app.config)));
        }
        // La page Historique le demande toutes les 3 s, et ne relit l'historique que s'il a changé.
        (Method::Get, "api/history/stamp") => ok(request, json!({"stamp": ctx.history.stamp()})),
        (Method::Get, "api/history") => ok(request, ctx.history.read(|store, _, _| data::history(store))),
        (Method::Get, "api/stats") => ok(request, ctx.history.read(data::stats)),
        (Method::Post, "api/history/delete") => {
            let id = input["id"].as_str().unwrap_or("").to_string();
            ctx.history.update(|store, _, _| store.delete(&id));
            ok(request, json!({"ok": true}))
        }
        // Plusieurs dictées d'un coup (tuile d'un jour, cases cochées) : même effet que `delete` répété, en une seule écriture.
        (Method::Post, "api/history/delete_many") => {
            let ids: Vec<String> =
                input["ids"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
            ctx.history.update(|store, _, _| ids.iter().for_each(|id| store.delete(id)));
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/history/clear") => {
            if input["confirmed"].as_bool() != Some(true) {
                return fail(request, 400, "confirmation manquante");
            }
            // Effacer l'historique d'un autre utilisateur que celui que la page montre serait irréparable : contrôle sous verrou.
            let _guard = match guard(&ctx.app.config, given(&input)) {
                Ok(guard) => guard,
                Err(f) => return guarded(request, Err(f)),
            };
            ctx.history.update(|store, _, _| store.clear_history());
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/history/preview") => {
            let (keep_text, keep_command_text, keep_days) = history_choice(&input);
            let change = ctx
                .history
                .read(|store, calendar, now| store.preview_history_change(calendar, now, keep_text, keep_command_text, keep_days));
            ok(request, json!({"ok": true, "purged": change.purged, "erased": change.erased}))
        }
        (Method::Post, "api/history/apply") => {
            if input["confirmed"].as_bool() != Some(true) {
                return fail(request, 400, "confirmation manquante");
            }
            let (keep_text, keep_command_text, keep_days) = history_choice(&input);
            let _guard = match guard(&ctx.app.config, given(&input)) {
                Ok(guard) => guard,
                Err(f) => return guarded(request, Err(f)),
            };
            match apply_history_change(ctx, keep_text, keep_command_text, keep_days) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 500, &e),
            }
        }
        // Sauvegarde complète : l'enregistrer (relue avant de dire « fait »), puis la restaurer (aperçu, accord, relance : les fichiers sont
        // échangés au lancement suivant, avant toute lecture).
        (Method::Post, "api/backup/export") => ok(request, {
            ctx.history.purge_commands();
            backup::export(
                ctx.app.config.folder(),
                ctx.app.config.profile_folder().as_deref(),
                &uninstall::protected_roots(&ctx.app.config.settings()),
            )
        }),
        (Method::Post, "api/backup/import/read") => ok(request, backup::read(&input)),
        (Method::Post, "api/backup/import/cancel") => ok(request, backup::cancel()),
        (Method::Post, "api/backup/import/apply") => {
            // La restauration remplace les fichiers de l'utilisateur actif : contrôle sous verrou, comme pour une suppression d'historique.
            let _guard = match guard(&ctx.app.config, given(&input)) {
                Ok(guard) => guard,
                Err(f) => return guarded(request, Err(f)),
            };
            match backup::apply(ctx.app.config.folder(), ctx.app.config.profile_folder().as_deref(), &input) {
                Ok(()) => {
                    ok(request, json!({"ok": true}));
                    backup::cancel();
                    let app = ctx.app.clone();
                    ctx.app.log.write("restauration: sauvegarde préparée, relance de Scriibe");
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(800));
                        restart(&app, update::Relaunch::Plain);
                    });
                }
                Err(e) => fail(request, 409, &e),
            }
        }
        // Désinstaller : la liste exacte, puis, sur accord, l'assistant (tout se fait après la sortie de Scriibe).
        (Method::Post, "api/uninstall/plan") => ok(request, uninstall::plan_view(&ctx.app.config.settings(), &input)),
        (Method::Post, "api/uninstall/run") => match uninstall::run(&ctx.app, &input) {
            Ok(result) => {
                ok(request, result);
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_millis(1500));
                    std::process::exit(0);
                });
            }
            Err(e) => fail(request, 409, &e),
        },
        (Method::Get, "api/autostart") => ok(request, autostart_view()),
        (Method::Post, "api/autostart") => match scriibe_platform::autostart::set(input["enabled"].as_bool().unwrap_or(false)) {
            Ok(()) => {
                ctx.app.log.write(&format!(
                    "démarrage: {}",
                    if input["enabled"].as_bool().unwrap_or(false) { "entrée créée" } else { "entrée retirée" }
                ));
                ok(request, autostart_view())
            }
            Err(e) => fail(request, 409, &e),
        },
        (Method::Get, "api/settings") => ok(request, json!({"settings": ctx.app.config.settings()})),
        (Method::Post, "api/settings") => {
            let result = patch_settings(ctx, &input).map(|settings| json!({"ok": true, "settings": settings}));
            // Cocher la case coupe tout de suite un téléchargement en cours (il s'arrête au prochain morceau).
            scriibe_core::offline::set_strict(ctx.app.config.settings().strict_offline);
            guarded(request, result)
        }
        (Method::Post, "api/record/start") => match record_start(ctx) {
            Ok(description) => ok(request, json!({"ok": true, "description": description})),
            Err(e) => fail(request, 409, &e),
        },
        (Method::Get, "api/record/level") => {
            let seconds = lock(&ctx.recording_since).map_or(0.0, |t| t.elapsed().as_secs_f64());
            ok(request, json!({"seconds": seconds, "level": ctx.sinks.level(), "loudest": ctx.app.platform.recorder.loudest_so_far()}));
        }
        (Method::Post, "api/record/stop") => ok(request, record_stop(ctx)),
        (Method::Get, "api/record/audio") => match lock(&ctx.last).as_ref() {
            Some(recording) => {
                let _ = request.respond(
                    Response::from_data(recording.wav.clone())
                        .with_header(header("Content-Type", "audio/wav"))
                        .with_header(header("Cache-Control", "no-store")),
                );
            }
            None => fail(request, 404, "aucune prise"),
        },
        (Method::Post, "api/bench/model") => ok(request, bench_model(ctx, &input)),
        (Method::Post, "api/transcribe") => match transcribe(ctx, &input) {
            Ok(result) => ok(request, result),
            Err(e) => fail(request, 409, &e),
        },
        (Method::Get, "api/downloads") => ok(request, downloads_state(ctx)),
        (Method::Get, "api/models") => ok(request, models_state(ctx)),
        (Method::Post, "api/models/delete") => {
            let folder = models_folder(ctx.app.config.folder());
            match hub::delete_installed(&folder, std::path::Path::new(input["path"].as_str().unwrap_or(""))) {
                Ok(()) => {
                    ctx.app.log.write(&format!("modèles: {} supprimé à la demande de l'interface", input["name"].as_str().unwrap_or("?")));
                    ok(request, json!({"ok": true}))
                }
                Err(e) => fail(request, 409, &e),
            }
        }
        (Method::Post, "api/hub/look") => match hub_look(&input) {
            Ok(result) => ok(request, result),
            Err(e) => fail(request, 502, &e),
        },
        (Method::Post, "api/downloads/resolve") => {
            let id = input["id"].as_str().unwrap_or("");
            match downloads::resolve(id, ctx.app.config.folder()) {
                Ok(r) => {
                    ok(request, json!({"ok": true, "name": r.name, "size": r.size, "url": r.url, "dest": r.dest.display().to_string()}))
                }
                Err(e) => fail(request, 502, &e),
            }
        }
        (Method::Post, "api/downloads/start") => {
            let id = input["id"].as_str().unwrap_or("").to_string();
            if input["confirmed"].as_bool() != Some(true) {
                return fail(request, 400, "confirmation manquante");
            }
            // Un moteur n'est arrêté qu'au moment de l'essai (`engines_step::installer`), jamais pendant une dictée.
            let result = downloads::resolve(&id, ctx.app.config.folder())
                .and_then(|resolved| ctx.downloads.start(&id, resolved, ctx.app.log.clone() as Arc<dyn Log>, ctx.engine_installer.clone()));
            match result {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 502, &e),
            }
        }
        // Accueil du premier lancement (premier contact, P7) : la liste de ce que « Tout installer » mettrait sur l'ordinateur (refusée en
        // hors ligne strict plus haut : elle interroge GitHub et Hugging Face), l'installation de toute la liste sur un seul accord
        // (`confirmed: true` ; sinon 400, sans rien résoudre), et le suivi par élément (local).
        (Method::Post, "api/premier-lancement/plan") => {
            let machine = lock(&ctx.machine).get_or_insert_with(scriibe_platform::machine::probe).clone();
            match first_launch::plan(&machine, input["chain"].as_str(), ctx.app.config.folder()) {
                Ok(plan) => ok(request, plan.to_json()),
                Err(e) => fail(request, 502, &e),
            }
        }
        (Method::Post, "api/premier-lancement/installer") => {
            let machine = lock(&ctx.machine).get_or_insert_with(scriibe_platform::machine::probe).clone();
            let data = ctx.app.config.folder().to_path_buf();
            let settings = ctx.app.config.settings();
            let asked = input["chain"].as_str();
            // Une chaîne en ligne refusée en hors ligne strict (déjà couvert plus haut par la route) : même refus que l'assistant.
            if let Some(refusal) = first_launch::chain_for(&machine, asked).ok().and_then(|c| assistant::offline_refusal(c, &settings)) {
                return fail(request, 403, refusal);
            }
            let make_plan = |chain: Option<&str>| first_launch::plan(&machine, chain, &data);
            match first_launch::installable(&input, &make_plan) {
                Ok((chain, todo)) => {
                    let ids: Vec<String> = todo.iter().map(|(id, _)| id.clone()).collect();
                    let started = ctx.downloads.start_sequence(todo, ctx.app.log.clone() as Arc<dyn Log>, ctx.engine_installer.clone());
                    match started {
                        Ok(()) => {
                            ctx.app.log.write(&format!("accueil: installation de la chaîne « {chain} » lancée ({} éléments)", ids.len()));
                            ok(request, json!({"ok": true, "chain": chain, "items": ids}))
                        }
                        Err(e) => fail(request, 409, &e),
                    }
                }
                Err(refusal) => fail(request, refusal.status, &refusal.message),
            }
        }
        (Method::Get, "api/premier-lancement/etat") => ok(request, first_launch_state(ctx)),
        // Autorisations du système (accueil, écran 2) : lues sans rien demander ; ouvrir le panneau d'une autorisation (désignée par son
        // identifiant, jamais par une adresse) ; relancer Scriibe quand une autorisation donnée après le lancement n'est pas prise en compte.
        (Method::Get, "api/autorisations") => ok(request, permissions_view::current()),
        (Method::Post, "api/autorisations/ouvrir") => {
            match permissions_view::open(input["id"].as_str().unwrap_or(""), &scriibe_platform::permissions::open_settings) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err((status, message)) => fail(request, status, message),
            }
        }
        (Method::Post, "api/autorisations/relancer") => {
            ok(request, json!({"ok": true}));
            let app = ctx.app.clone();
            ctx.app.log.write("accueil: relance de Scriibe demandée pour prendre en compte une autorisation");
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(800));
                restart(&app, update::Relaunch::Plain);
            });
        }
        // Les versions du catalogue livré et leur état sur cet ordinateur ; l'installation passe par `api/downloads/start` avec l'identifiant
        // `programme@version` (mise en service) ou `programme@version#a-cote` (installée à côté, sans bascule).
        (Method::Post, "api/engines/versions") => {
            let id = input["id"].as_str().unwrap_or("");
            ok(request, engines_step::versions_view(id))
        }
        // Les moteurs en service refusés au lancement, et « Réinstaller » (un clic : pastille d'erreur et « État de l'installation »).
        (Method::Get, "api/engines/damaged") => ok(request, damaged_view(ctx)),
        (Method::Post, "api/engines/reinstall") => {
            let app = ctx.app.clone();
            match engines_step::repair(app, ctx.downloads.clone(), ctx.engine_installer.clone(), ctx.overlay.clone()) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(message) => fail(request, 409, message),
            }
        }
        (Method::Post, "api/engines/back") => {
            let id = input["id"].as_str().unwrap_or("");
            match engines_step::go_back(&ctx.app, id) {
                Ok(gone) => ok(
                    request,
                    json!({"ok": true, "from": managed::describe_folder(&gone.from).0, "to": managed::describe_folder(&gone.to).0}),
                ),
                Err(e) => fail(request, 409, &e),
            }
        }
        // « Désinstaller » une version : sans `confirmed`, l'aperçu (place libérée, précédente ou non, refus) ; avec, la suppression définitive.
        (Method::Post, "api/engines/uninstall") => {
            let (id, version) = (input["id"].as_str().unwrap_or(""), input["version"].as_str().unwrap_or(""));
            let result = if input["confirmed"].as_bool() == Some(true) {
                engines_step::uninstall(&ctx.app, &ctx.engine_test, id, version)
            } else {
                engines_step::uninstall_preview(id, version)
            };
            match result {
                Ok(done) => ok(request, done),
                Err(e) => fail(request, 409, &e),
            }
        }
        // « Tester » une version (résultats en mémoire, rien n'est basculé) et la veille (lecture seule, refusée hors ligne strict).
        (Method::Post, "api/engines/test/state") => ok(request, ctx.engine_test.state(&ctx.app.config.settings())),
        (Method::Post, "api/engines/test/start") => {
            match ctx.engine_test.start(&ctx.app, input["id"].as_str().unwrap_or(""), input["version"].as_str().unwrap_or("")) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 409, &e),
            }
        }
        (Method::Post, "api/engines/test/record/start") => match record_start(ctx) {
            Ok(description) => ok(request, json!({"ok": true, "description": description})),
            Err(e) => fail(request, 409, &e),
        },
        (Method::Post, "api/engines/test/record/stop") => {
            *lock(&ctx.recording_since) = None;
            let recording = ctx.app.platform.recorder.stop();
            let index = input["index"].as_u64().map_or(usize::MAX, |i| i as usize);
            match ctx.engine_test.keep_take(index, recording.wav.clone(), recording.duration) {
                Ok(()) => ok(request, json!({"ok": true, "duration": recording.duration, "verdict": verdict(recording.level)})),
                Err(e) => fail(request, 409, &e),
            }
        }
        (Method::Post, "api/engines/test/clear") => {
            ctx.engine_test.clear();
            ok(request, json!({"ok": true}))
        }
        // Catalogue Unsloth (C2, tâche 3) : la liste fermée avec l'état d'Unsloth, le chargement d'un modèle de la liste (sur clic, après
        // confirmation, refusé en hors ligne strict plus haut), et son avancement. La route ne reçoit qu'un identifiant de la table.
        (Method::Get, "api/unsloth/models") => ok(request, unsloth_catalog_view(ctx)),
        (Method::Get, "api/unsloth/progress") => {
            let settings = ctx.app.config.settings();
            ok(request, ctx.unsloth_loads.view(|| ctx.app.cleaner.unsloth_progress(&settings).ok()))
        }
        (Method::Post, "api/unsloth/ack") => {
            ctx.unsloth_loads.acknowledge();
            ok(request, json!({"ok": true}))
        }
        (Method::Post, "api/unsloth/load") => match unsloth_load_start(ctx, &input) {
            Ok(()) => ok(request, json!({"ok": true})),
            Err((status, message)) => fail(request, status, &message),
        },
        (Method::Post, "api/engines/upstream") => {
            ok(request, ctx.engine_test.choose_upstream(ctx, input["kind"].as_str().unwrap_or_default()))
        }
        (Method::Post, "api/engines/watch") => ok(request, ctx.engine_test.watch(ctx, input["refresh"].as_bool().unwrap_or(false))),
        // Un lien de la page (Voir sur GitHub) : la fenêtre de Scriibe n'ouvre pas `target="_blank"` ; le navigateur du système l'ouvre, sur un
        // clic seulement, et seulement pour une adresse https de github.com, ou celle du composant Visual C++ chez Microsoft.
        (Method::Post, "api/open-link") => {
            let url = input["url"].as_str().unwrap_or_default();
            if !url.starts_with("https://github.com/") && url != scriibe_engines::cpp_runtime::DOWNLOAD_URL {
                return fail(request, 400, "adresse refusée");
            }
            match scriibe_platform::open::open_address(url) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 400, e),
            }
        }
        (Method::Get, "api/update") => ok(request, update_state(ctx)),
        (Method::Post, "api/keys") => {
            let kind = match input["kind"].as_str() {
                Some("deepgram") => KeyKind::Deepgram,
                Some("openrouter") => KeyKind::OpenRouter,
                Some("unsloth") => KeyKind::Unsloth,
                _ => return fail(request, 400, "clé inconnue"),
            };
            match save_key(ctx, kind, input["value"].as_str().unwrap_or("")) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 400, &e),
            }
        }
        (Method::Post, "api/update/check") => match check_update(ctx) {
            Ok(found) => ok(request, found),
            Err(e) => fail(request, 502, &e),
        },
        (Method::Post, "api/update/notice-seen") => match scriibe_platform::pending_update::dismiss_notice(ctx.app.config.folder()) {
            Ok(()) => ok(request, json!({"ok": true})),
            Err(e) => fail(request, 500, &e.to_string()),
        },
        (Method::Post, "api/update/versions") => match list_versions() {
            Ok(list) => ok(request, list),
            Err(e) => fail(request, 502, &e),
        },
        (Method::Post, "api/update/version-check") => match input["version"].as_str().map(|v| check_chosen(ctx, v)) {
            Some(Ok(found)) => ok(request, found),
            Some(Err(e)) => fail(request, 502, &e),
            None => fail(request, 400, "version manquante"),
        },
        (Method::Post, "api/update/reinstall-check") => match check_reinstall(ctx) {
            Ok(found) => ok(request, found),
            Err(e) => fail(request, 502, &e),
        },
        (Method::Post, "api/update/install") => {
            if input["confirmed"].as_bool() != Some(true) {
                return fail(request, 400, "confirmation manquante");
            }
            // La version que la page a montrée et fait confirmer (M2 du lot 2) : toute autre est refusée.
            let Some(version) = input["version"].as_str() else { return fail(request, 400, "version manquante") };
            match install_update(ctx, version, input["settings"].as_str()) {
                Ok(()) => ok(request, json!({"ok": true})),
                Err(e) => fail(request, 409, &e),
            }
        }
        (Method::Post, "api/update/revert") => {
            if input["confirmed"].as_bool() != Some(true) {
                return fail(request, 400, "confirmation manquante");
            }
            // Une vraie exclusion (M7 du lot 2) : ni installation ni autre retour ne part tant que celui-ci tourne, et inversement.
            match ctx.updater.revert_exclusive(|| update::revert(ctx.app.config.folder(), ctx.app.log.as_ref())) {
                Ok(relaunch) => {
                    ok(request, json!({"ok": true}));
                    let app = ctx.app.clone();
                    // De quoi laisser la page lire la réponse avant que le programme s'arrête.
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(1500));
                        restart(&app, relaunch);
                    });
                }
                Err(e) => fail(request, 409, &e),
            }
        }
        (Method::Post, "api/quit") => {
            ok(request, json!({"ok": true}));
            ctx.app.whisper.stop();
            ctx.app.llama.stop();
            std::process::exit(0);
        }
        (Method::Get, asset) if !asset.starts_with("api/") => match assets::get(asset) {
            Some((bytes, kind)) => {
                let _ = request.respond(
                    Response::from_data(bytes.into_owned())
                        .with_header(header("Content-Type", kind))
                        .with_header(header("Cache-Control", "no-store")),
                );
            }
            None => {
                let _ = request.respond(Response::from_string("Introuvable").with_status_code(404));
            }
        },
        _ => {
            let _ = request.respond(Response::from_string("Introuvable").with_status_code(404));
        }
    }
}

fn phrases(language: scriibe_core::settings::DictationLanguage) -> Value {
    let list: Vec<Value> = bench::phrases_for(language)
        .iter()
        .map(|p| json!({"category": p.category, "text": p.text, "expect": p.expect, "checks": p.checks.iter().map(|c| c.label()).collect::<Vec<_>>()}))
        .collect();
    json!({"phrases": list})
}

fn log_tail(ctx: &Context, count: usize) -> Vec<String> {
    let text = std::fs::read_to_string(ctx.app.log.path()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(count)..].iter().map(|l| (*l).to_string()).collect()
}

fn profile_json(recording: &Recording) -> Value {
    let p = scriibe_platform::audio::profile(&recording.wav);
    json!({"peak": p.peak, "clipped": p.clipped, "levels": p.levels})
}

fn verdict(level: f32) -> &'static str {
    match MicLevel::assess(level) {
        MicLevel::Silent => "muet",
        MicLevel::Weak => "faible",
        MicLevel::Ok => "correct",
    }
}

/// Les modèles que LM Studio ou Ollama proposent, avec la phrase qui dit où on en est (les messages de Scribe).
fn local_models(ctx: &Context, engine: &str) -> Value {
    if engine == "unsloth" {
        return unsloth_models(ctx);
    }
    let engine = match engine {
        "lmStudio" => CleanupEngine::LmStudio,
        "ollama" => CleanupEngine::Ollama,
        _ => return json!({"ok": false, "error": "moteur inconnu", "models": [], "status": ""}),
    };
    let settings = ctx.app.config.settings();
    match ctx.app.cleaner.local_models(engine, &settings) {
        Ok(models) => {
            let status = if models.is_empty() {
                format!("{} répond, mais aucun modèle n'est installé", engine.name())
            } else {
                let plural = if models.len() > 1 { "s" } else { "" };
                format!(
                    "{} en marche · {} modèle{plural} · le premier appel charge le modèle (quelques secondes)",
                    engine.name(),
                    models.len()
                )
            };
            json!({"ok": true, "models": models, "status": status})
        }
        Err(_) => json!({"ok": false, "models": [], "status": local_models_failure(&settings, engine)}),
    }
}

/// Unsloth Desktop : la ligne d'état (« ouvert · modèle chargé : … » ou la raison du refus). La page ne reçoit jamais la clé ; Scriibe ne
/// charge rien dans Unsloth, la liste ne contient que le modèle déjà chargé.
fn unsloth_models(ctx: &Context) -> Value {
    let settings = ctx.app.config.settings();
    match ctx.app.cleaner.unsloth_status(&settings) {
        Ok(model) => json!({"ok": true, "models": [model], "status": format!("Unsloth Desktop ouvert · modèle chargé : {model}")}),
        Err(e) => json!({"ok": false, "models": [], "status": e.message}),
    }
}

/// Le modèle chargé dans Unsloth est-il celui de cette entrée du catalogue ? Unsloth le nomme par son dépôt ou son fichier, selon la
/// version : on reconnaît l'un ou l'autre, sans tenir compte de la casse.
fn entry_is_loaded(entry: &scriibe_core::unsloth_catalog::CatalogEntry, loaded: &str) -> bool {
    let loaded = loaded.to_lowercase();
    loaded.contains(&entry.repo.to_lowercase()) || loaded.contains(&entry.file.to_lowercase())
}

/// Le catalogue pour la page (Réglages, bloc Unsloth Desktop) : les modèles proposés, l'état d'Unsloth (ouvert ? modèle chargé ?) et,
/// pour chacun, « déjà téléchargé » (`null` : inconnu). Lecture seule ; la clé n'est jamais renvoyée.
fn unsloth_catalog_view(ctx: &Context) -> Value {
    let settings = ctx.app.config.settings();
    let status = ctx.app.cleaner.unsloth_status(&settings);
    let (open, loaded, message) = match &status {
        Ok(model) => (true, Some(model.clone()), String::new()),
        Err(e) => (e.message.contains("aucun modèle chargé"), None, e.message.clone()),
    };
    let models: Vec<Value> = scriibe_core::unsloth_catalog::offered()
        .map(|e| {
            let cached = if open { ctx.app.cleaner.unsloth_cached(&settings, e) } else { None };
            json!({
                "id": e.id, "name": e.name, "file": e.file, "bytes": e.bytes, "memoryGb": e.memory_gb, "hint": e.hint,
                "cached": cached, "loaded": loaded.as_deref().is_some_and(|m| entry_is_loaded(e, m)),
            })
        })
        .collect();
    json!({"ok": true, "open": open, "loaded": loaded, "message": message, "models": models})
}

/// `POST api/unsloth/load` : refuse un identifiant qui n'est pas dans la table (400), une confirmation manquante (400), un chargement déjà
/// en cours (409) ; le reste (Unsloth fermé, clé absente, refus d'Unsloth) est dit par le fil de chargement et lu par la page.
fn unsloth_load_start(ctx: &Context, input: &Value) -> Result<(), (u16, String)> {
    let id = input["id"].as_str().unwrap_or("");
    let entry = *scriibe_core::unsloth_catalog::find(id)
        .ok_or((400, "modèle inconnu : seuls les modèles proposés par Scriibe se chargent".to_string()))?;
    if input["confirmed"].as_bool() != Some(true) {
        return Err((400, "confirmation manquante".into()));
    }
    let app = ctx.app.clone();
    let settings = app.config.settings();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()).to_string();
    app.log.write(&format!("unsloth: chargement de {} demandé à Unsloth Desktop", entry.id));
    ctx.unsloth_loads
        .start(entry.id, entry.name, move || app.cleaner.unsloth_load(&settings, &entry, &stamp).map_err(|e| e.message))
        .map_err(|e| (409, e))
}

/// Le texte montré quand la liste des modèles locaux manque : le refus du hors ligne strict s'il en est la cause (adresse qui n'est pas cet
/// ordinateur : le serveur n'a même pas été appelé, « ne répond pas » serait faux), sinon le serveur qui ne répond pas.
fn local_models_failure(settings: &AppSettings, engine: CleanupEngine) -> &'static str {
    if let Some(refusal) = scriibe_core::offline::engine_refusal(settings, engine) {
        return refusal;
    }
    if engine == CleanupEngine::LmStudio {
        "LM Studio ne répond pas : ouvre-le et démarre son serveur (onglet Developer)"
    } else {
        "Ollama ne répond pas : installe-le depuis ollama.com, puis lance-le"
    }
}

/// « Parcourir… » : la boîte d'ouverture de fichier du système (Windows et macOS), `{"path": null}` si on annule.
fn pick_file(kind: &str) -> Value {
    #[cfg(windows)]
    {
        let (title, filter): (&str, &[(&str, &str)]) = match kind {
            "whisper" => ("Choisir un modèle Whisper (fichier ggml .bin)", &[("Modèles Whisper (*.bin)", "*.bin")]),
            _ => return json!({"ok": false, "error": "type de fichier inconnu"}),
        };
        json!({"ok": true, "path": scriibe_platform::windows::file_dialog::pick_file(title, filter)})
    }
    #[cfg(target_os = "macos")]
    {
        let (title, filter): (&str, &[(&str, &str)]) = match kind {
            "whisper" => ("Choisir un modèle Whisper (fichier ggml .bin)", &[("Modèles Whisper (*.bin)", "*.bin")]),
            _ => return json!({"ok": false, "error": "type de fichier inconnu"}),
        };
        json!({"ok": true, "path": scriibe_platform::macos::file_dialog::pick_file(title, filter)})
    }
    #[cfg(target_os = "linux")]
    {
        let (title, filter): (&str, &[(&str, &str)]) = match kind {
            "whisper" => ("Choisir un modèle Whisper (fichier ggml .bin)", &[("Modèles Whisper (*.bin)", "*.bin")]),
            _ => return json!({"ok": false, "error": "type de fichier inconnu"}),
        };
        match scriibe_platform::linux::file_dialog::try_pick_file(title, filter) {
            Ok(path) => json!({"ok": true, "path": path}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = kind;
        json!({"ok": false, "error": "le choix d'un fichier n'est pas encore pris en charge sur ce système"})
    }
}

/// « Choisir un dossier… » (dossier des modèles) : la boîte de choix de dossier du système, `{"path": null}` si on annule. Le chemin
/// n'est pas enregistré ici : la page l'écrit dans `extraModelsFolder` (réglage de l'ordinateur), comme un autre réglage.
fn pick_folder() -> Value {
    const TITLE: &str = "Choisir le dossier des modèles (lu sur place, jamais modifié)";
    #[cfg(windows)]
    {
        json!({"ok": true, "path": scriibe_platform::windows::file_dialog::pick_folder(TITLE)})
    }
    #[cfg(target_os = "macos")]
    {
        match scriibe_platform::macos::file_dialog::pick_folder(TITLE) {
            Ok(path) => json!({"ok": true, "path": path}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    }
    #[cfg(target_os = "linux")]
    {
        match scriibe_platform::linux::file_dialog::pick_folder(TITLE) {
            Ok(path) => json!({"ok": true, "path": path}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = TITLE;
        json!({"ok": false, "error": "le choix d'un dossier n'est pas encore pris en charge sur ce système"})
    }
}

/// Le dossier des modèles de LM Studio sur cet ordinateur, s'il existe (bouton « Dossier de LM Studio ») : ses réglages sont lus, jamais
/// écrits.
fn lm_studio_folder() -> Option<std::path::PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(std::path::PathBuf::from)?;
    scriibe_engines::library::lm_studio_folder(&home, cfg!(target_os = "linux"), |p| std::fs::read_to_string(p).ok(), |p| p.is_dir())
}

/// Le modèle en service et combien d'autres sont installés : le modèle choisi dans les réglages, sinon le premier trouvé (comme
/// `effective_models`). La carte « État de l'installation » montre celui-là, jamais la liste entière (C2, R4).
fn in_service(chosen: &str, found: &[String]) -> (String, usize) {
    let current = if chosen.is_empty() { found.first().cloned().unwrap_or_default() } else { chosen.to_string() };
    let others = found.iter().filter(|m| !m.eq_ignore_ascii_case(&current)).count();
    (current, others)
}

/// La ligne « Mise au propre » de la carte : le moteur choisi et son modèle. Seul llama.cpp a des fichiers sur le disque (taille,
/// « et N autres ») ; les autres moteurs montrent le modèle du réglage, sans aucune requête depuis la carte.
fn cleanup_card(settings: &AppSettings, llama_models: &[String], size_of: &dyn Fn(&str) -> u64) -> Value {
    let engine = settings.cleanup_engine;
    let (llama_current, llama_others) = in_service(&settings.llama_cpp_model, llama_models);
    let model = match engine {
        CleanupEngine::LlamaCpp => llama_current.clone(),
        CleanupEngine::LmStudio => settings.lm_studio_model.clone(),
        CleanupEngine::Ollama => settings.ollama_model.clone(),
        CleanupEngine::Unsloth => settings.unsloth_model.clone(),
        CleanupEngine::OpenRouter => settings.cleanup_model.clone(),
        CleanupEngine::None => String::new(),
    };
    let size = (engine == CleanupEngine::LlamaCpp && !llama_current.is_empty()).then(|| size_of(&llama_current));
    json!({
        "engine": engine.name(),
        "id": engine.id(),
        "model": engine.display_model(&model),
        "size": size,
        "others": if engine == CleanupEngine::LlamaCpp { llama_others } else { 0 },
    })
}

fn status(ctx: &Context) -> Value {
    let app = &ctx.app;
    let settings = app.config.settings();
    let folder = app.config.folder().to_path_buf();
    let models = models_folder(&folder);
    let fs = Arc::new(RealFs);
    let path_var = std::env::var_os("PATH");
    let system_first = settings.use_system_engines;
    let whisper_launcher = WhisperLauncher::searched(fs.clone(), whisper::PORT, path_var.as_deref(), system_first);
    let llama_launcher = LlamaLauncher::searched(fs.clone(), llama::PORT, None, path_var.as_deref(), system_first);
    let whisper_binary = whisper_launcher.binary();
    let llama_binary = llama_launcher.binary();
    // Ce que montre la page Installation : origine du moteur et, s'il est géré, sa version (lot 3, § 4.3).
    let current =
        scriibe_engines::engines_folder().and_then(|e| std::fs::read_to_string(e.join(scriibe_engines::fs::CURRENT_ENGINES_FILE)).ok());
    let shown = |binary: &Option<std::path::PathBuf>, origin, id| {
        let found = binary.clone().zip(origin);
        managed::annotate(managed::describe(found.as_ref(), managed::current_folder(current.as_deref(), id).as_deref()), id)
    };
    let whisper_engine = shown(&whisper_binary, whisper_launcher.origin(), "whisper");
    let llama_engine = shown(&llama_binary, llama_launcher.origin(), "llama");
    // La version précédente que le bouton « Revenir » peut rétablir (seulement si c'est le moteur géré qui sert).
    let previous = |id: &str, origin: Option<managed::Origin>| {
        engines_step::previous_for_page(id, origin == Some(managed::Origin::Managed)).map(|folder| {
            let (version, variant) = managed::describe_folder(&folder);
            json!({"version": version, "variant": variant})
        })
    };
    let whisper_previous = previous("whisper", whisper_launcher.origin());
    let llama_previous = previous("llama", llama_launcher.origin());
    let whisper_models = app.library.whisper_models();
    // La carte « État de l'installation » montre ce qui est **en service** (modèle choisi, sinon le premier trouvé), plus « et N autres ».
    let (whisper_current, whisper_others) = in_service(&settings.whisper_model_path, &whisper_models);
    // Le sélecteur GGUF : tous les modèles classés (essayés, adaptés, non adaptés avec leur raison) ; `models` reste la liste lançable.
    let llama_choices = app.library.llama_choices();
    let llama_models: Vec<String> = llama_choices.iter().filter(|c| c.fit.launchable()).map(|c| c.path.clone()).collect();
    let llama_choices: Vec<Value> =
        llama_choices.iter().map(|c| json!({"path": c.path, "size": c.size, "fit": c.fit.code(), "own": c.own})).collect();
    let cleanup_card = cleanup_card(&settings, &llama_models, &|p| std::fs::metadata(p).map_or(0, |m| m.len()));
    let advanced_engines: Vec<&str> = CleanupEngine::ALL.into_iter().filter(|e| e.is_advanced()).map(|e| e.id()).collect();
    let key = |kind| app.platform.secrets.get(kind).is_some();
    let speech_engines = speech_engines_view(
        &settings,
        &whisper_models,
        assistant::Installed {
            whisper_binary: whisper_binary.is_some(),
            whisper_model: (!settings.whisper_model_path.is_empty() && std::path::Path::new(&settings.whisper_model_path).exists())
                || !whisper_models.is_empty(),
            deepgram_key: key(KeyKind::Deepgram),
        },
    );
    let profiles = app.config.cached_profiles();
    let profile_name = app.config.active_profile_name().unwrap_or_default();
    json!({
        "version": build_id(),
        "windows": cfg!(windows),
        "os": std::env::consts::OS,
        "reduced_motion": scriibe_platform::motion::reduced(),
        "first_name": greeting_name(&settings, &profile_name, profiles.len()),
        // L'utilisateur actif (étape 4c) : `null` tant que rien n'est rangé par utilisateur ; le nombre d'utilisateurs sert à n'afficher
        // le nom de l'utilisateur que lorsqu'il y a de quoi les confondre.
        "profile": app.config.active_profile_id().map(|id| json!({"id": id, "name": profile_name})),
        "profile_count": profiles.len(),
        "recording": app.controller.is_recording(),
        "busy": app.controller.is_busy(),
        "keys_error": lock(&ctx.keys_error).clone(),
        "config_problems": app.config.problems().iter().map(config_problem_view).collect::<Vec<_>>(),
        "update": update::available().as_ref().map(|v| json!({"version": v.version, "title": v.title, "date": v.date})),
        "hotkey": format!("{:?}", settings.hotkey),
        "gnome_shortcut": gnome_shortcut(),
        "dictation_label": if let Some(shortcut) = gnome_shortcut() { shortcut } else if settings.dictation_keys.is_empty() { scriibe_platform::keys::default_dictation_label().to_string() } else { scriibe_platform::keys::label(&settings.dictation_keys) },
        "gnome_translate_shortcut": gnome_translate_shortcut(),
        "translate_label": if let Some(shortcut) = gnome_translate_shortcut() { shortcut } else if gnome_shortcut().is_some() { String::new() } else if settings.translate_keys.is_empty() { scriibe_platform::keys::default_translate_label().to_string() } else { scriibe_platform::keys::label(&settings.translate_keys) },
        "gnome_command_shortcut": gnome_command_shortcut(),
        "command_label": if let Some(shortcut) = gnome_command_shortcut() { shortcut } else { scriibe_platform::keys::command_label(&settings).unwrap_or_default() },
        "default_command_label": scriibe_platform::keys::default_command_label(),
        "key_choices": scriibe_platform::keys::layout().selectable().map(|c| json!({"id": c.id, "label": c.label, "modifier": c.modifier})).collect::<Vec<_>>(),
        "default_dictation_label": scriibe_platform::keys::default_dictation_label(),
        "default_translate_label": scriibe_platform::keys::default_translate_label(),
        "default_dictation_id": scriibe_platform::keys::layout().default_dictation_id(&settings),
        "immediate_keys": scriibe_platform::keys::layout().immediate_ids(),
        "paths": {"data": folder.display().to_string(), "settings": app.config.settings_path().display().to_string(), "models": models.display().to_string(),
                  "log": app.log.path().display().to_string(), "engines": scriibe_engines::engines_folder().map(|p| p.display().to_string())},
        "transcription": format!("{:?}", settings.transcription_engine),
        "transcription_engine": settings.transcription_engine.id(),
        // Les moteurs de transcription connus (C10, A2) : `reason` dit en une phrase pourquoi l'un n'est pas utilisable (texte français, traduit
        // par la page) ; jamais la clé. Le champ texte `transcription` reste pour les pages et rapports qui le lisent.
        "speech_engines": speech_engines,
        "cleanup": match settings.cleanup_engine {
            CleanupEngine::None => "none",
            CleanupEngine::LlamaCpp => "llamaCpp",
            CleanupEngine::OpenRouter => "openRouter",
            CleanupEngine::LmStudio => "lmStudio",
            CleanupEngine::Ollama => "ollama",
            CleanupEngine::Unsloth => "unsloth",
        },
        "cleanup_model": settings.cleanup_model,
        "sounds": scriibe_platform::sounds::NAMES,
        "llama_log": engine_hints(&folder.join("llama-server.log")),
        "llama_device": ctx.app.llama.launcher().device(),
        "llama_idle_minutes": settings.llama_idle_minutes,
        "cleanup_label": settings.cleanup_engine.label(),
        "pause_media": settings.pause_media,
        "whisper": {"binary": whisper_binary.map(|p| p.display().to_string()), "engine": whisper_engine, "previous": whisper_previous, "models": whisper_models, "chosen": settings.whisper_model_path, "current": whisper_current, "others": whisper_others},
        // La carte « État de l'installation » : le moteur de mise au propre en service et son modèle (C2, R4) ; `advanced_engines` : les
        // moteurs « avancés » (R1), source unique pour le groupe « Avancé » des sélecteurs.
        "cleanup_card": cleanup_card,
        "advanced_engines": advanced_engines,
        "engine_notices": engines_step::notices(&ctx.engine_watches),
        "cpp_runtime": cpp_runtime_view(scriibe_platform::cpp_runtime::SystemCppRuntime.installed()),
        "llama": {"binary": llama_binary.map(|p| p.display().to_string()), "vulkan_proposed": engines_step::vulkan_proposed(cfg!(windows), llama_engine["variant"].as_str(), engines_step::capable_gpu()), "engine": llama_engine, "previous": llama_previous, "models": llama_models, "choices": llama_choices, "chosen": settings.llama_cpp_model},
        // Reformulation de la sélection : la case « Autoriser l'envoi de la sélection à ce moteur » n'apparaît que pour un moteur hors de
        // cet ordinateur ; `given` dit si l'accord rangé vaut pour le moteur, le modèle et l'adresse choisis.
        "rewrite": {
            "available": !cfg!(target_os = "linux"),
            "needsConsent": scriibe_core::rewrite::needs_consent(&settings),
            "given": scriibe_core::rewrite::consent_matches(&settings),
        },
        "keys": {"deepgram": key(KeyKind::Deepgram), "openrouter": key(KeyKind::OpenRouter), "unsloth": key(KeyKind::Unsloth)},
        "microphones": app.platform.recorder.microphones().iter().map(|m| m.label()).collect::<Vec<_>>(),
        "microphone_list": app.platform.recorder.microphones().iter().map(|m| json!({"uid": m.uid, "label": m.label()})).collect::<Vec<_>>(),
    })
}

/// Le composant Visual C++ de Windows pour la page et le rapport : sa version (`null` : une DLL manque), et ce qu'il faut installer s'il ne
/// convient pas aux moteurs (texte français, traduit par la page). `null` : rien à en dire (Mac, Linux).
fn cpp_runtime_view(runtime: CppRuntime) -> Value {
    let version = match runtime {
        CppRuntime::Unknown => return Value::Null,
        CppRuntime::Missing => None,
        CppRuntime::Found(major, minor) => Some(format!("{major}.{minor}")),
    };
    json!({"version": version, "problem": runtime.problem(), "url": scriibe_engines::cpp_runtime::DOWNLOAD_URL})
}

/// La liste `speech_engines` de `api/status` : pour chaque moteur de transcription, s'il est utilisable (`available`), sinon pourquoi
/// (`reason`), ses modèles (`models`) et si c'est celui qui est choisi (`chosen`).
fn speech_engines_view(settings: &AppSettings, whisper_models: &[String], have: assistant::Installed) -> Vec<Value> {
    TranscriptionEngine::ALL
        .into_iter()
        .map(|engine| {
            let reason = assistant::engine_unavailable(settings, engine, have);
            let models: Vec<String> = match engine.caps().model {
                scriibe_core::speech::ModelFormat::Ggml => whisper_models.to_vec(),
                _ if settings.transcription_model.is_empty() => Vec::new(),
                _ => vec![settings.transcription_model.clone()],
            };
            json!({"id": engine.id(), "available": reason.is_none(), "reason": reason, "local": engine.caps().local, "models": models,
                   "chosen": engine == settings.transcription_engine})
        })
        .collect()
}

/// Le nom de la salutation du Tableau de bord. Avec un seul utilisateur, rien ne change : le prénom choisi, sinon celui du compte de
/// l'ordinateur. Avec plusieurs, un prénom laissé vide cède la place au nom de l'utilisateur actif (le prénom du compte serait le même
/// pour tous : on ne saurait plus qui est actif). L'identifiant de connexion n'est jamais le nom d'un utilisateur (cadrage, décision 6).
fn greeting_name(settings: &AppSettings, profile_name: &str, users: usize) -> String {
    if users >= 2 && settings.first_name.trim().is_empty() && !profile_name.is_empty() {
        return profile_name.to_string();
    }
    settings.greeting_name(scriibe_platform::machine::first_name()).to_string()
}

/// Un fichier de données refusé, pour l'avertissement de la page : `reason` vaut « unreadable » ou « newer » (avec sa `version`).
fn config_problem_view(problem: &scriibe_platform::storage::ConfigProblem) -> Value {
    use scriibe_platform::storage::Refusal;
    let (reason, version) = match problem.reason {
        Refusal::Unreadable => ("unreadable", None),
        Refusal::Newer(v) => ("newer", Some(v)),
    };
    json!({"file": problem.file, "reason": reason, "version": version, "backup": problem.backup})
}

/// Les réglages après des changements (clés et valeurs du fichier de réglages, comme dans Scribe) : lecture tolérante du résultat.
fn merge_settings(before: &AppSettings, changes: &Value) -> Result<AppSettings, String> {
    let Some(changes) = changes.as_object() else { return Err("changements illisibles".into()) };
    let mut merged = serde_json::to_value(before).map_err(|e| e.to_string())?;
    let object = merged.as_object_mut().ok_or("réglages illisibles")?;
    // L'accord de la reformulation (chantier 6, étape 4) ne s'écrit que par `true` (pour le moteur, le modèle et l'adresse choisis, après
    // les autres changements) ou `false` : la page ne peut pas donner un accord pour un autre moteur que celui qu'elle montre.
    let consent = match changes.get("rewriteConsent") {
        None => None,
        Some(Value::Bool(given)) => Some(*given),
        Some(Value::Null) => Some(false),
        Some(_) => return Err("accord illisible".into()),
    };
    for (key, value) in changes {
        if key == "rewriteConsent" {
            continue;
        }
        // Le numéro de version du fichier et l'utilisateur actif ne sont pas des réglages : la page ne les change jamais (la migration
        // et, plus tard, la route de changement d'utilisateur les écrivent seules). Ignorés sans erreur : la page peut renvoyer le bloc entier.
        if key == "schemaVersion" || key == "activeProfile" {
            continue;
        }
        // Toute clé est classée « utilisateur » ou « ordinateur » (décision 1, test de classement) ; le rangement dans le bon fichier
        // se fait à l'écriture (`FileConfig::save_settings`). Une clé sans propriétaire n'est pas un réglage.
        if owner_of(key).is_none() {
            return Err(format!("réglage inconnu : {key}"));
        }
        object.insert(key.clone(), value.clone());
    }
    if changes.get("llamaDevice").and_then(Value::as_str).is_some_and(|d| !is_device_name(d)) {
        return Err("appareil invalide".into());
    }
    let mut merged = AppSettings::from_value(&merged).ok_or_else(|| "réglages illisibles".to_string())?;
    match consent {
        Some(true) => merged.rewrite_consent = scriibe_core::rewrite::binding(&merged),
        Some(false) => merged.rewrite_consent = None,
        None => {}
    }
    // Unsloth Desktop : seule l'adresse de cet ordinateur est enregistrée (la clé ne part jamais ailleurs).
    if changes.get("unslothUrl").is_some() && !scriibe_core::rewrite::is_loopback_address(&merged.unsloth_url) {
        return Err(scriibe_core::offline::UNSLOTH_ADDRESS.into());
    }
    scriibe_platform::keys::validate(&merged.dictation_keys, &merged.translate_keys, &merged.command_keys)?;
    Ok(merged)
}

/// Le verrou des modifications pour un changement de réglages venu de la page, et les changements sans la clé `profile`. `profile` n'est pas
/// un réglage : c'est l'utilisateur que la page croit actif. Il est contrôlé (409) quand le changement touche un réglage de l'utilisateur ;
/// un réglage de l'ordinateur (thème, touches) s'écrit quel que soit l'utilisateur actif.
fn settings_guard<'a>(config: &'a FileConfig, changes: &Value) -> Result<(std::sync::MutexGuard<'a, ()>, Value), Failure> {
    let who = given(changes);
    let mut changes = changes.clone();
    if let Some(object) = changes.as_object_mut() {
        object.remove("profile");
    }
    let writes_user = changes.as_object().is_some_and(|o| o.keys().any(|k| owner_of(k) == Some(Owner::User)));
    Ok((guard(config, if writes_user { who } else { None })?, changes))
}

/// Applique des changements aux réglages, puis fait tout de suite ce qu'il faut pour `llama-server` (appareil, durée de conservation).
/// Rend les réglages enregistrés.
fn patch_settings(ctx: &Context, changes: &Value) -> Result<Value, Failure> {
    let (_guard, changes) = settings_guard(&ctx.app.config, changes)?;
    let before = ctx.app.config.settings();
    let after = merge_settings(&before, &changes)?;
    if after.llama_device != before.llama_device {
        ctx.app.llama.launcher().set_device(&after.llama_device);
        // Le serveur redémarre à la prochaine dictée avec le nouvel appareil.
        ctx.app.llama.stop();
    }
    if after.whisper_idle_minutes != before.whisper_idle_minutes {
        ctx.app.whisper.set_idle_limit(crate::app::idle_limit(after.whisper_idle_minutes));
    }
    if after.llama_idle_minutes != before.llama_idle_minutes {
        ctx.app.llama.set_idle_limit(crate::app::idle_limit(after.llama_idle_minutes));
    }
    ctx.app.config.save_settings(&after).map_err(|e| Failure::Failed(e.to_string()))?;
    if after.transcription_engine != before.transcription_engine {
        // L'ancien moteur local est arrêté, sauf pendant une dictée : elle finit avec lui, puis le contrôleur l'arrête.
        ctx.app.controller.release_unused_engines();
    }
    if changes.get("extraModelsFolder").is_some() {
        // Le dossier choisi (ou rechoisi après y avoir ajouté un modèle) est relu tout de suite, sans attendre la fin du cache.
        ctx.app.library.refresh();
    }
    serde_json::to_value(&after).map_err(|e| Failure::Failed(e.to_string()))
}

/// Ce que la personne tient pendant la capture d'une touche : les touches, leur nom, et si la combinaison peut servir.
fn capture_view(ctx: &Context) -> Value {
    use scriibe_platform::keys;
    let Some(capture) = ctx.app.controller.capture() else { return json!({"active": false}) };
    let kind = lock(&ctx.capture_kind).clone();
    let seen = keys::without_altgr_ctrl(&capture.keys);
    let labels: Vec<String> = seen.iter().map(|k| keys::label_of(*k)).collect();
    let ids: Option<Vec<String>> = seen.iter().map(|k| keys::id_of(*k).map(str::to_string)).collect();
    let mut error = None;
    if capture.finished {
        let settings = ctx.app.config.settings();
        error = match &ids {
            None if kind == "command" => {
                Some(format!("{} ne peut pas servir de touche de commande : elle n'est pas dans la liste.", labels.join(" + ")))
            }
            None if kind == "translate" => {
                Some(format!("{} ne peut pas servir de touche de traduction : elle n'est pas dans la liste.", labels.join(" + ")))
            }
            None => Some(format!("{} ne peut pas servir de touche de dictée : elle sert à taper.", labels.join(" + "))),
            Some(ids) if kind == "translate" => match ids.as_slice() {
                [one] => keys::validate(&settings.dictation_keys, std::slice::from_ref(one), &settings.command_keys).err(),
                _ => Some("une seule touche pour traduire".into()),
            },
            Some(ids) if kind == "command" => keys::validate(&settings.dictation_keys, &settings.translate_keys, ids).err(),
            Some(ids) => keys::validate(ids, &settings.translate_keys, &settings.command_keys).err(),
        };
    }
    // Une capture refusée laisse une trace (enquête C7 : le 16/11 un refus n'a pas pu être retrouvé) : le type, les
    // touches vues (leurs noms, jamais autre chose) et le refus, une seule fois par capture.
    if let Some(message) = &error {
        // Seules les touches de la liste (modificateurs, F1 à F24…) sont nommées : une lettre, un chiffre, Espace ou Entrée tapés pendant la
        // capture ne vont jamais au journal (relecture C7, I3). Le message de refus à l'écran, lui, garde les noms.
        let seen_names: Vec<String> = seen.iter().map(|k| keys::loggable_label(*k)).collect();
        let line = format!(
            "capture des touches: refusée ({kind}) — touches vues : {} — {}",
            if seen_names.is_empty() { "aucune".to_string() } else { seen_names.join(" + ") },
            if ids.is_some() { message.as_str() } else { "combinaison refusée (touche hors liste)" }
        );
        let mut logged = lock(&ctx.capture_refusal_logged);
        if *logged != line {
            ctx.app.log.write(&line);
            *logged = line;
        }
    }
    json!({"active": true, "kind": kind, "finished": capture.finished, "labels": labels, "ids": ids, "error": error})
}

/// Ce que la pastille à l'écran montre (état, niveau, alertes) avec l'apparence choisie.
fn overlay_view(ctx: &Context) -> Value {
    let settings = ctx.app.config.settings();
    let mut view = ctx.overlay.snapshot().json();
    view["os"] = json!(std::env::consts::OS);
    // Un moteur refusé : la pastille propose « Réinstaller » (ou dit pourquoi elle ne le peut pas).
    let shown = view["error"]["message"].as_str().or_else(|| view["message"].as_str()).unwrap_or("");
    if shown.contains(scriibe_engines::engine_update::MODIFIED_MARKER) {
        view["repair"] = json!({"offline": settings.strict_offline});
    }
    view["appearance"] = json!({
        "enabled": settings.overlay_enabled,
        "style": settings.capture_style,
        "position": settings.capture_position,
        "color": settings.capture_color,
        "commandColor": settings.capture_command_color,
        "translationColor": settings.capture_translation_color,
        "opacity": settings.capture_opacity,
    });
    view
}

/// La carte « État de l'installation » : les moteurs refusés (sommes lues hors réparation seulement) et la réparation en cours ou ratée.
fn damaged_view(ctx: &Context) -> Value {
    let repair = engines_step::repair_state();
    let engines = scriibe_engines::engines_folder().filter(|_| !repair.running);
    let damaged: Vec<Value> = engines
        .map(|e| engines_step::damaged(&e))
        .unwrap_or_default()
        .into_iter()
        .map(|d| json!({"label": d.label, "version": d.version}))
        .collect();
    json!({"damaged": damaged, "running": repair.running, "error": repair.error, "offline": ctx.app.config.settings().strict_offline})
}

/// L'assistant de premier lancement : la machine mesurée (une fois), les chaînes proposées et celle qui est conseillée.
fn assistant_view(ctx: &Context) -> Value {
    let machine = lock(&ctx.machine).get_or_insert_with(scriibe_platform::machine::probe).clone();
    let has_key = ctx.app.platform.secrets.get(KeyKind::OpenRouter).is_some();
    json!({
        "done": ctx.app.config.settings().setup_done,
        "machine": assistant::machine_json(&machine),
        "chains": assistant::offered(&machine).into_iter().map(|c| assistant::chain_json(c, &machine)).collect::<Vec<_>>(),
        "recommended": assistant::recommended(&machine),
        "has_openrouter_key": has_key,
    })
}

fn assistant_apply(ctx: &Context, id: &str, finish: bool) -> Result<(), String> {
    let chain = assistant::chain(id).ok_or("chaîne inconnue")?;
    let _guard = ctx.app.config.lock_edit();
    let mut settings = ctx.app.config.settings();
    if let Some(refusal) = assistant::offline_refusal(chain, &settings) {
        return Err(refusal.into());
    }
    assistant::apply(chain, &mut settings, &scriibe_platform::locale::system_language());
    // L'assistant ne se termine que si la transcription est utilisable ; sinon il reste ouvert avec ce qu'il manque.
    // L'Accueil du premier lancement (`finish: false`) continue après la chaîne (installation, autorisations, essai) : seul
    // « Terminer » (`assistant_done`) le ferme, même quand moteur et modèle sont déjà là.
    let missing = assistant::unfinished(&settings, assistant_installed(ctx)).is_some();
    settings.setup_done = assistant::setup_done_after_apply(settings.setup_done, finish, missing);
    ctx.app.config.save_settings(&settings).map_err(|e| e.to_string())?;
    ctx.app.log.write(&format!("assistant: chaîne « {} » appliquée", chain.id));
    Ok(())
}

/// Ce que l'ordinateur a déjà pour transcrire (programme et modèle Whisper, clé Deepgram).
fn assistant_installed(ctx: &Context) -> assistant::Installed {
    let settings = ctx.app.config.settings();
    let fs = Arc::new(RealFs);
    let path_var = std::env::var_os("PATH");
    let launcher = WhisperLauncher::searched(fs.clone(), whisper::PORT, path_var.as_deref(), settings.use_system_engines);
    let chosen = !settings.whisper_model_path.is_empty() && std::path::Path::new(&settings.whisper_model_path).exists();
    assistant::Installed {
        whisper_binary: launcher.binary().is_some(),
        whisper_model: chosen || !ctx.app.library.whisper_models().is_empty(),
        deepgram_key: ctx.app.platform.secrets.get(KeyKind::Deepgram).is_some(),
    }
}

/// « Garder mes réglages » ou « Terminer » : l'assistant ne se représente plus, mais seulement si la transcription est utilisable
/// (moteur et modèle Whisper installés, ou moteur en ligne avec sa clé) ; sinon on dit ce qui manque.
fn assistant_done(ctx: &Context) -> Result<(), String> {
    let _guard = ctx.app.config.lock_edit();
    let mut settings = ctx.app.config.settings();
    if let Some(missing) = assistant::unfinished(&settings, assistant_installed(ctx)) {
        return Err(missing.into());
    }
    settings.setup_done = true;
    ctx.app.config.save_settings(&settings).map_err(|e| e.to_string())
}

/// Le mode choisi dans la page : un mode livré (« formal ») ou l'identifiant d'un mode personnel, écrit dans le fichier de réglages, que
/// l'icône relit. `who` : l'utilisateur que la page croit actif (409 si ce n'est plus lui : le mode ne s'applique pas à l'autre).
pub(crate) fn pick_mode(config: &FileConfig, who: Option<Option<&str>>, choice: &str) -> Result<Value, Failure> {
    let _guard = guard(config, who)?;
    let mut settings = config.settings();
    if !settings.pick_mode(choice) {
        return Err(Failure::Refused("mode inconnu".into()));
    }
    config.save_settings(&settings).map_err(|e| Failure::Failed(e.to_string()))?;
    Ok(data::modes(&settings))
}

fn dictionary_view(dictionary: &UserDictionary, config: &FileConfig) -> Value {
    // Signal des entrées qui contredisent un comportement programmé (C1, tâche 5) : calculé pour la langue dictée, jamais appliqué.
    let active = scriibe_core::spoken_signs::Active::of(config.settings().language);
    json!({
        "words": dictionary.words,
        "corrections": dictionary.corrections.iter().map(|c| json!({"heard": c.heard, "written": c.written})).collect::<Vec<_>>(),
        "conflicts": scriibe_core::dictionary::conflicts(dictionary, active),
    })
}

/// Enregistre le dictionnaire tel que la page l'envoie : mots et corrections nettoyés (espaces, lignes vides, doublons de mots, et de
/// corrections de même « entendu » : la première reste).
fn clean_dictionary(input: &Value) -> UserDictionary {
    let mut words: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for word in input["words"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let word = word.trim();
        if !word.is_empty() && seen.insert(word_key(word)) {
            words.push(word.to_string());
        }
    }
    let corrections = input["corrections"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let (heard, written) = (c["heard"].as_str()?.trim(), c["written"].as_str()?.trim());
            (!heard.is_empty() && !written.is_empty()).then(|| Correction { heard: heard.to_string(), written: written.to_string() })
        })
        .collect();
    UserDictionary { words, corrections: dedup_corrections(corrections) }
}

fn save_dictionary(ctx: &Context, input: &Value) -> Result<Value, Failure> {
    write_dictionary(&ctx.app.config, input)
}

fn write_dictionary(config: &FileConfig, input: &Value) -> Result<Value, Failure> {
    let dictionary = clean_dictionary(input);
    // Le bloc entier part chez l'utilisateur que la page croit actif : s'il a changé, rien n'est écrit (409).
    let _guard = guard(config, given(input))?;
    config.save_dictionary(&dictionary).map_err(|e| {
        // Fichier refusé : le message dit déjà tout (et il est traduit) ; une autre erreur garde son enveloppe.
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            Failure::Refused(e.to_string())
        } else {
            Failure::Refused(format!("impossible d'écrire le dictionnaire ({e})"))
        }
    })?;
    Ok(dictionary_view(&dictionary, config))
}

fn history_choice(input: &Value) -> (bool, bool, Option<i64>) {
    (input["keep_text"].as_bool().unwrap_or(true), input["keep_command_text"].as_bool().unwrap_or(false), input["keep_days"].as_i64())
}

/// Applique « garder le texte » et la durée de conservation : les réglages sont enregistrés, puis l'historique est purgé ou effacé
/// (définitif, l'aperçu a été montré).
fn apply_history_change(ctx: &Context, keep_text: bool, keep_command_text: bool, keep_days: Option<i64>) -> Result<(), String> {
    // Les réglages d'abord : une commande qui se termine entre les deux lit déjà la nouvelle case, et un refus d'écriture n'efface rien.
    let mut settings = ctx.app.config.settings();
    settings.keep_dictation_text = keep_text;
    settings.keep_command_text = keep_command_text;
    settings.history_keep_days = keep_days.map(scriibe_core::retention::clamped);
    ctx.app.config.save_settings(&settings).map_err(|e| e.to_string())?;
    ctx.history.update(|store, calendar, now| store.apply_history_change(calendar, now, keep_text, keep_command_text, keep_days));
    Ok(())
}

fn record_start(ctx: &Context) -> Result<String, String> {
    if ctx.app.controller.is_recording() || ctx.app.controller.is_busy() {
        return Err("une dictée est en cours avec la touche".into());
    }
    let info = ctx.app.platform.recorder.start(&ctx.app.config.settings().microphone_uid)?;
    *lock(&ctx.recording_since) = Some(Instant::now());
    Ok(info.description)
}

fn record_stop(ctx: &Context) -> Value {
    *lock(&ctx.recording_since) = None;
    let recording = ctx.app.platform.recorder.stop();
    let summary = json!({"ok": true, "duration": recording.duration, "level": recording.level, "verdict": verdict(recording.level), "gain": recording.gain,
        "profile": profile_json(&recording)});
    *lock(&ctx.last) = Some(recording);
    summary
}

/// Passe la dernière prise par la vraie chaîne, sans coller ni toucher à l'historique.
fn transcribe(ctx: &Context, input: &Value) -> Result<Value, String> {
    let recording = lock(&ctx.last).clone().ok_or("aucune prise : enregistre d'abord")?;
    if ctx.app.controller.is_recording() || ctx.app.controller.is_busy() {
        return Err("une dictée est en cours avec la touche".into());
    }
    let translate = input["translate"].as_bool().unwrap_or(false);
    ctx.sinks.begin();
    // Le banc essaie aussi la phrase dite sous la touche de commande (`command`) : les sorties y sont neutralisées comme pour une dictée
    // (`SwitchPaster`) et le message de la pastille est repris dans le résultat.
    let intent = if input["command"].as_bool().unwrap_or(false) {
        scriibe_pipeline::Intent::Command
    } else {
        scriibe_pipeline::Intent::dictation_or_translation(translate, &ctx.app.config.settings())
    };
    ctx.app.controller.process_recording(recording.clone(), intent, "banc d'essai");
    let captured = ctx.sinks.finish();
    let phrase = input["phrase"].as_u64().and_then(|i| bench::phrases_for(ctx.app.config.settings().language).get(i as usize));
    let pasted = captured.pasted.clone().unwrap_or_default();
    let checks: Vec<Value> = phrase
        .map(|p| p.checks.iter().map(|c| json!({"label": c.label(), "passed": !pasted.is_empty() && c.passes(&pasted)})).collect())
        .unwrap_or_default();
    let timing = captured.dictation.as_ref().and_then(|d| d.timing.as_ref()).and_then(|t| serde_json::to_value(t).ok());
    // Banc : ce que l'option « Sauter si déjà propre » aurait décidé, et ce qui serait collé sans modèle. Une phrase sautée est
    // aussi demandée au modèle (`api/bench/model`), sans rien coller, pour voir ce qu'il aurait écrit.
    let judgement = phrase
        .and(captured.dictation.as_ref())
        .map(|d| bench_view::judge(&ctx.app.config.settings(), &ctx.app.config.dictionary(), &d.raw_text, translate));
    let skipped = captured.dictation.as_ref().and_then(|d| d.timing.as_ref()).is_some_and(|t| t.outcome == Cleanup::Skipped);
    Ok(json!({
        "would_skip": judgement.as_ref().is_some_and(|j| j.would_skip),
        "without_model": judgement.as_ref().map(|j| j.without_model.clone()).unwrap_or_default(),
        "cleanup_input": judgement.as_ref().map(|j| j.cleanup_input.clone()),
        "compare": judgement.is_some() && skipped,
        "ok": captured.pasted.is_some(),
        "raw": captured.dictation.as_ref().map(|d| d.raw_text.clone()),
        "text": captured.pasted,
        "timing": timing,
        "messages": captured.messages,
        "checks": checks,
        "duration": recording.duration,
        "level": recording.level,
        "gain": recording.gain,
        "verdict": verdict(recording.level),
        "profile": profile_json(&recording),
        "setup": current_setup(ctx),
    }))
}

/// Ce que le modèle aurait écrit pour une phrase du banc collée sans lui (mêmes réglages, mêmes corrections, même typographie).
fn bench_model(ctx: &Context, input: &Value) -> Value {
    let settings = ctx.app.config.settings();
    let dictionary = ctx.app.config.dictionary();
    let text = input["text"].as_str().unwrap_or("");
    let start = Instant::now();
    match ctx.app.cleaner.cleanup(text, &settings, &dictionary.words) {
        Ok(cleaned) => {
            let mut out = scriibe_core::dictionary::apply(&dictionary, &cleaned, settings.list_bullet, settings.lists_on()).text;
            out = scriibe_core::typography::apply_for(settings.language, &out);
            json!({"text": out, "seconds": start.elapsed().as_secs_f64()})
        }
        Err(e) => json!({"error": bench_view::model_error(e.message == scriibe_core::cleaner::REWRITE_REJECTED, &e.to_string())}),
    }
}

/// Les modèles que Scriibe utilise vraiment : celui des réglages, ou à défaut le premier trouvé (Whisper, mise au propre).
fn effective_models(ctx: &Context, settings: &AppSettings) -> (String, String) {
    let whisper = if settings.whisper_model_path.is_empty() {
        ctx.app.library.whisper_models().into_iter().next().unwrap_or_default()
    } else {
        settings.whisper_model_path.clone()
    };
    let llama_model = if settings.llama_cpp_model.is_empty() {
        ctx.app.library.llama_models().into_iter().next().unwrap_or_default()
    } else {
        settings.llama_cpp_model.clone()
    };
    (whisper, llama_model)
}

/// Les modèles du dossier de l'appli, avec ce qui sert en ce moment.
fn models_state(ctx: &Context) -> Value {
    let settings = ctx.app.config.settings();
    let (whisper, llama_model) = effective_models(ctx, &settings);
    let folder = models_folder(ctx.app.config.folder());
    let same = |a: &std::path::Path, b: &str| a.to_string_lossy().eq_ignore_ascii_case(b);
    let list: Vec<Value> = hub::installed(&RealFs, &folder, |p| std::fs::metadata(p).map_or(0, |m| m.len()))
        .into_iter()
        .map(|m| {
            let used = (m.kind == "whisper" && same(&m.path, &whisper)) || (m.kind == "llama" && same(&m.path, &llama_model));
            json!({"name": m.name, "path": m.path.display().to_string(), "size": m.size, "kind": m.kind, "used": used})
        })
        .collect();
    json!({"folder": folder.display().to_string(), "models": list, "extra": extra_folder_state(ctx, &whisper, &llama_model)})
}

/// Le dossier choisi (`extraModelsFolder`) : son état (code, la page écrit le message), ses modèles (lecture seule : jamais de bouton
/// Supprimer) et le nombre de fichiers d'autres formats passés.
fn extra_folder_state(ctx: &Context, whisper: &str, llama_model: &str) -> Value {
    let scan = ctx.app.library.extra();
    let same = |a: &std::path::Path, b: &str| a.to_string_lossy().eq_ignore_ascii_case(b);
    let models: Vec<Value> = scan
        .models
        .iter()
        .map(|f| {
            let kind = if f.whisper { "whisper" } else { "llama" };
            let used = same(&f.path, if f.whisper { whisper } else { llama_model });
            let name = f.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let fit = if f.whisper { scriibe_engines::library::whisper_fit(f) } else { scriibe_engines::library::llama_fit(f) };
            json!({"name": name, "path": f.path.display().to_string(), "size": f.size, "kind": kind, "used": used,
                   "dataless": f.dataless, "split": f.split, "fit": fit.code(), "readOnly": true})
        })
        .collect();
    json!({
        "path": ctx.app.library.chosen_folder().map(|p| p.display().to_string()).unwrap_or_default(),
        "status": scan.status.code(),
        "ignored": scan.ignored,
        "models": models,
    })
}

/// Cherche sur Hugging Face : un dépôt (adresse ou « propriétaire/nom ») donne ses fichiers, des mots donnent des dépôts.
fn hub_look(input: &Value) -> Result<Value, String> {
    let kind = hub::Kind::parse(input["kind"].as_str().unwrap_or("llama")).ok_or("genre de modèle inconnu")?;
    let sort = input["sort"].as_str().unwrap_or("popular");
    let text = input["query"].as_str().unwrap_or("").trim();
    if text.is_empty() {
        return Err("tape un nom de dépôt (propriétaire/nom), une adresse Hugging Face ou des mots à chercher".into());
    }
    match hub::parse_query(text) {
        hub::Query::Repo { repo, file } => {
            let files: Vec<Value> = downloads::hub_list(&repo, kind)?
                .into_iter()
                .filter(|f| file.as_ref().is_none_or(|wanted| &f.name == wanted))
                .map(|f| {
                    json!({"name": f.name, "size": f.size, "note": f.note, "downloadable": f.downloadable, "id": hub::download_id(&repo, &f.name)})
                })
                .collect();
            Ok(json!({"mode": "files", "repo": repo, "kind": kind.as_str(), "files": files}))
        }
        hub::Query::Search(words) => {
            let repos: Vec<Value> = downloads::hub_search(&words, kind, sort)?
                .into_iter()
                .map(|r| json!({"repo": r.repo, "downloads": r.downloads, "likes": r.likes}))
                .collect();
            Ok(json!({"mode": "search", "repos": repos}))
        }
    }
}

/// Les réglages d'un passage du banc, d'après les réglages d'aujourd'hui et ce que Scriibe utilise vraiment (modèles trouvés).
fn current_setup(ctx: &Context) -> BenchSetup {
    let settings = ctx.app.config.settings();
    let (whisper, llama_model) = effective_models(ctx, &settings);
    let microphone = ctx
        .app
        .platform
        .recorder
        .microphones()
        .iter()
        .find(|m| m.uid == settings.microphone_uid)
        .map(|m| m.name.clone())
        .unwrap_or_default();
    bench_view::setup_for(&settings, &build_id(), &whisper, &llama_model, &microphone)
}

fn progress_json(progress: Option<&Progress>) -> Value {
    match progress {
        Some(Progress::Running { done, total }) => json!({"state": "running", "done": done, "total": total}),
        Some(Progress::Queued) => json!({"state": "queued"}),
        Some(Progress::Done) => json!({"state": "done"}),
        Some(Progress::Failed(e)) => json!({"state": "failed", "error": e}),
        None => json!({"state": "idle"}),
    }
}

/// Le suivi de « Tout installer », par élément du catalogue (`queued`, `running`, `done`, `failed`, `idle`) : local, sans requête. La page
/// connaît la liste (sa route `plan`) et lit ici l'état de chacun ; `busy` dit qu'une installation est encore en cours.
fn first_launch_state(ctx: &Context) -> Value {
    let progress = ctx.downloads.progress();
    let items: serde_json::Map<String, Value> = downloads::ITEMS
        .iter()
        .filter(|item| downloads::offered(item.id))
        .map(|item| (item.id.to_string(), progress_json(progress.get(item.id))))
        .collect();
    let busy = downloads::ITEMS.iter().any(|i| matches!(progress.get(i.id), Some(Progress::Running { .. } | Progress::Queued)));
    json!({"items": items, "busy": busy})
}

fn downloads_state(ctx: &Context) -> Value {
    let progress = ctx.downloads.progress();
    let items: Vec<Value> = downloads::ITEMS
        .iter()
        .filter(|item| downloads::offered(item.id) && !downloads::ASSISTANT_ONLY.contains(&item.id))
        // La variante CUDA de whisper.cpp (bêta) n'est proposée qu'avec une carte NVIDIA détectée.
        .filter(|item| item.id != "whisper-cuda" || engines_step::nvidia_gpu())
        .map(|item| {
            json!({"id": item.id, "label": item.label, "detail": item.detail, "kind": item.kind, "progress": progress_json(progress.get(item.id))})
        })
        .collect();
    // Les téléchargements choisis sur Hugging Face (`hf:<dépôt>/<fichier>`) : la page les retrouve par leur identifiant.
    let chosen: serde_json::Map<String, Value> =
        progress.iter().filter(|(id, _)| id.starts_with("hf:")).map(|(id, p)| (id.clone(), progress_json(Some(p)))).collect();
    // Les installations d'une version du catalogue (`programme@version`, `programme@version#a-cote`) : la page les retrouve par leur identifiant.
    let versions: serde_json::Map<String, Value> =
        progress.iter().filter(|(id, _)| id.contains('@')).map(|(id, p)| (id.clone(), progress_json(Some(p)))).collect();
    json!({"items": items, "chosen": chosen, "versions": versions})
}

/// Le message d'une mise à jour qui n'a pas abouti (retour automatique, retour impossible, mise à jour interrompue) : un code, que la page
/// écrit dans sa langue, et les deux versions.
fn update_notice(ctx: &Context) -> Value {
    use scriibe_platform::pending_update::{notice, Reason};
    let Some(n) = notice(ctx.app.config.folder(), update::current_version()) else { return Value::Null };
    let kind = match n.reason {
        Reason::Returned => "returned",
        Reason::AlreadyReturned => "already-returned",
        Reason::ReturnFailed => "return-failed",
        Reason::Interrupted | Reason::Other => "interrupted",
    };
    json!({"kind": kind, "from": n.from, "to": n.to})
}

fn update_state(ctx: &Context) -> Value {
    let state = match ctx.updater.state() {
        update::State::Idle => json!({"state": "idle"}),
        update::State::Running { done, total } => json!({"state": "running", "done": done, "total": total}),
        update::State::Installed => json!({"state": "installed"}),
        update::State::Reverting => json!({"state": "reverting"}),
        update::State::Failed(e) => json!({"state": "failed", "error": e}),
    };
    json!({
        "windows": cfg!(windows),
        "mac": cfg!(target_os = "macos"),
        "installs": update::can_install(),
        "current": update::current_version(),
        "commit": update::current_commit().map(|s| s[..s.len().min(7)].to_string()),
        "repo": update::REPO,
        "progress": state,
        "notice": update_notice(ctx),
        // La version gardée de côté, si on peut y revenir (bouton « Revenir à la version précédente »).
        "program": update::program_path().ok().map(|p| p.display().to_string()),
        "previous": if update::can_install() { update::previous_version(ctx.app.config.folder()).map(|p| p.version) } else { None },
    })
}

/// Enregistre une clé ou un jeton dans le coffre du système (elle n'est ni affichée, ni journalisée, ni renvoyée à la page).
fn save_key(ctx: &Context, kind: KeyKind, value: &str) -> Result<(), String> {
    // Un collage ramène souvent un retour à la ligne ou une espace : une clé n'en contient jamais.
    let store = scriibe_platform::save_secret(kind, value.trim())?;
    ctx.app.log.write(&format!("clés: {} enregistrée dans le {store}", scriibe_platform::secrets::account_name(kind)));
    Ok(())
}

/// Cherche la dernière version publiée, sans rien télécharger : la page montre ce qui sera installé, puis demande confirmation. Sous Linux,
/// Scriibe dit seulement s'il existe une version plus récente ; sous Windows et sur Mac il peut l'installer si la Release contient son zip.
fn check_update(ctx: &Context) -> Result<Value, String> {
    let latest = update::latest()?;
    let newer = latest.is_newer();
    update::set_available(newer.then(|| latest.available()));
    Ok(found_json(ctx, latest, newer))
}

/// « Réinstaller cette version » : la Release de la version installée, lue par son étiquette ; l'installation passe par la même route.
fn check_reinstall(ctx: &Context) -> Result<Value, String> {
    let latest = update::installed()?;
    Ok(found_json(ctx, latest, false))
}

/// La liste des versions qu'on peut choisir (Releases au manifeste valide pour ce système, depuis 0.14.0). Rien n'est retenu : le choix
/// d'une version passe par `check_chosen`, qui la relit et la revérifie.
fn list_versions() -> Result<Value, String> {
    let list = update::versions()?;
    let versions: Vec<Value> = list.versions.iter().map(version_entry).collect();
    // Les Releases que le réseau n'a pas laissé lire (M6 du lot 2) : la page le dit, au lieu de « aucune version vérifiable ».
    Ok(json!({"ok": true, "installed": update::current_version(), "versions": versions, "unreadable": list.unreadable,
        "source": format!("github.com/{}", update::REPO)}))
}

fn version_entry(latest: &update::Latest) -> Value {
    let action = match latest.purpose {
        manifest::Purpose::Update => "update",
        manifest::Purpose::Reinstall => "reinstall",
        manifest::Purpose::GoBack => "go-back",
    };
    json!({"version": latest.version, "title": latest.title, "date": latest.date, "size": latest.size, "action": action,
        "releaseUrl": latest.release_url})
}

/// Une version choisie dans la liste : relue, revérifiée, retenue pour `api/update/install` (qui demande la confirmation).
fn check_chosen(ctx: &Context, version: &str) -> Result<Value, String> {
    let latest = update::chosen(version)?;
    let newer = latest.purpose == manifest::Purpose::Update;
    Ok(found_json(ctx, latest, newer))
}

fn found_json(ctx: &Context, latest: update::Latest, newer: bool) -> Value {
    let (verified, problem, signer_changed) = match &latest.verification {
        update::Verification::Verified { signer_changed, .. } => (true, None, *signer_changed),
        update::Verification::Unverifiable(why) => (false, Some(why.clone()), false),
        update::Verification::Manual => (false, None, false),
    };
    if newer && !verified {
        ctx.app.log.write(&format!(
            "mise à jour: version {} pas installable ({})",
            latest.version,
            problem.as_deref().unwrap_or("mise à jour à la main")
        ));
    }
    let found = json!({
        "ok": true,
        "up_to_date": !newer,
        // Cette version (ou une plus récente) a été refusée au démarrage : la page propose de la « réessayer ».
        "refused": newer && scriibe_platform::pending_update::was_refused(ctx.app.config.folder(), &latest.version),
        "reinstall": latest.purpose == manifest::Purpose::Reinstall,
        // Version plus ancienne que l'installée, choisie dans la liste : « Revenir à » (seule action qui descend).
        "goBack": latest.purpose == manifest::Purpose::GoBack,
        // Retour : les réglages actuels ou ceux de l'instantané pris en quittant cette version (D4).
        "settings": update::return_settings(ctx.app.config.folder(), &latest).map(|o| update::settings_json(&o)),
        "update": latest.purpose == manifest::Purpose::Update,
        "installable": update::can_install() && verified && !latest.download_url.is_empty(),
        // Release sans manifeste valide : signalée, jamais installée ; format plus récent : mise à jour à la main.
        "unverifiable": problem,
        "manual": matches!(latest.verification, update::Verification::Manual),
        "release_url": latest.release_url,
        "signer_changed": signer_changed,
        "version": latest.version,
        "title": latest.title,
        "date": latest.date,
        "size": latest.size,
        "source": format!("github.com/{}", update::REPO),
    });
    *lock(&ctx.found) = Some(latest);
    found
}

/// `settings` : pour « Revenir à » seulement, « keep » ou « snapshot » (rien : le choix proposé par défaut, voir `update::return_settings`).
fn install_update(ctx: &Context, version: &str, settings: Option<&str>) -> Result<(), String> {
    let mut latest = update::confirmed(&ctx.found, version)?;
    if let Some(options) = update::return_settings(ctx.app.config.folder(), &latest) {
        latest.restore_snapshot = update::choose_restore(&options, settings)?;
    }
    let app = ctx.app.clone();
    ctx.updater.start(latest, ctx.app.log.clone() as Arc<dyn Log>, move |relaunch| restart(&app, relaunch))
}

/// Arrête les moteurs, relance le programme (la fenêtre se rouvre) puis s'arrête.
/// L'état de « Lancer Scriibe à l'ouverture de session », relu dans le système (rien n'est gardé dans les réglages).
fn autostart_view() -> Value {
    let s = scriibe_platform::autostart::status();
    json!({"ok": true, "supported": s.supported, "reason": s.reason, "enabled": s.enabled, "disabledBySystem": s.disabled_by_system})
}

fn restart(app: &App, relaunch: update::Relaunch) {
    app.whisper.stop();
    app.llama.stop();
    // Mise à jour : l'ancienne version, lancée depuis son fichier mis de côté, lance la nouvelle et la surveille ; elle la remplace par
    // l'ancienne si elle ne démarre pas. Elle attend d'abord la fin de ce processus. Mac : le veilleur
    // n'est pas lancé depuis le Terminal, et c'est lui qui rouvre l'application par `open`.
    if let update::Relaunch::Revert { launch } = &relaunch {
        match update::launch_reverted(launch, std::process::id()) {
            Ok(()) => app.log.write("retour: version précédente relancée"),
            Err(e) => app.log.write(&format!("retour: relance impossible ({e}) : ouvre Scriibe à la main")),
        }
        std::process::exit(0);
    }
    if let update::Relaunch::Watched { watcher } = &relaunch {
        let mut command = std::process::Command::new(watcher);
        command
            .args([crate::commands::WATCH, "--attendre", &std::process::id().to_string()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // Pas de fenêtre de console pour le veilleur.
            command.creation_flags(0x0800_0000);
        }
        match command.spawn() {
            Ok(_) => {
                app.log.write("mise à jour: veilleur lancé, il surveille la nouvelle version");
                std::process::exit(0);
            }
            Err(e) => app.log.write(&format!("mise à jour: veilleur impossible ({e}) : relance directe, sans surveillance")),
        }
    }
    // Mac : l'application se rouvre par `open`, comme un double-clic, pour que macOS lui rattache ses autorisations (micro, touche) ; un
    // programme lancé par un autre n'en a aucune. L'aide attend la fin de ce processus : `open` réactiverait sinon l'ancienne instance.
    if let Some(bundle) = update::app_bundle().filter(|_| cfg!(target_os = "macos")) {
        let script = update::MAC_RELAUNCH;
        let pid = std::process::id().to_string();
        match std::process::Command::new("/bin/sh").args(["-c", script, "sh", &pid]).arg(&bundle).spawn() {
            Ok(_) => app.log.write("mise à jour: nouvelle version lancée"),
            Err(e) => app.log.write(&format!("mise à jour: relance impossible ({e}) : ouvre Scriibe à la main")),
        }
        std::process::exit(0);
    }
    let mut args: Vec<String> = std::env::args().skip(1).filter(|a| a != crate::commands::RESTARTED).collect();
    args.push(crate::commands::RESTARTED.into());
    // `program_path` : sous Linux, le programme qui tourne porte maintenant le nom de l'ancien (`scriibe.old`).
    match update::program_path().and_then(|exe| std::process::Command::new(exe).args(args).spawn()) {
        Ok(_) => app.log.write("mise à jour: nouvelle version lancée"),
        Err(e) => app.log.write(&format!("mise à jour: relance impossible ({e}) : relance Scriibe à la main")),
    }
    std::process::exit(0);
}

/// Le journal d'un moteur : sa taille, les lignes qui disent sur quoi il tourne (carte graphique, couches déchargées) et les dernières
/// lignes, pour voir ce qu'il contient quand rien ne correspond.
fn engine_hints(path: &std::path::Path) -> Value {
    let Ok(bytes) = std::fs::read(path) else { return json!({"bytes": 0, "hints": [], "head": [], "tail": []}) };
    let tail_bytes = &bytes[bytes.len().saturating_sub(300_000)..];
    let text = String::from_utf8_lossy(tail_bytes);
    let short = |l: &str| -> String { l.trim().chars().take(180).collect() };
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let hints: Vec<String> = lines
        .iter()
        .filter(|l| {
            let l = l.to_lowercase();
            l.contains("vulkan") || l.contains("offload") || l.contains("device") || l.contains("gpu") || l.contains("backend")
        })
        .map(|l| short(l))
        .collect();
    json!({
        "bytes": bytes.len(),
        "hints": hints[hints.len().saturating_sub(8)..],
        "head": lines.iter().take(14).map(|l| short(l)).collect::<Vec<_>>(),
        "tail": lines[lines.len().saturating_sub(4)..].iter().map(|l| short(l)).collect::<Vec<_>>(),
    })
}

/// Le programme à lancer hors du serveur, avec le même contrôle qu'avant un démarrage : un moteur géré refusé n'est jamais exécuté.
fn checked_binary(launcher: &LlamaLauncher) -> Result<std::path::PathBuf, String> {
    use scriibe_engines::server::Launcher as _;
    let binary = launcher.binary().ok_or_else(|| "llama-server introuvable".to_string())?;
    launcher.verify_binary(&binary)?;
    Ok(binary)
}

/// Ce que `llama-server --list-devices` dit des cartes graphiques qu'il sait utiliser (quelques lignes, 20 s au plus).
fn llama_devices(ctx: &Context) -> Vec<String> {
    let path_var = std::env::var_os("PATH");
    let system_first = ctx.app.config.settings().use_system_engines;
    let launcher = LlamaLauncher::searched(Arc::new(RealFs), llama::PORT, None, path_var.as_deref(), system_first);
    let binary = match checked_binary(&launcher) {
        Ok(binary) => binary,
        Err(message) => return vec![message],
    };
    let mut command = std::process::Command::new(&binary);
    command
        .arg("--list-devices")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    match command.spawn() {
        Ok(child) => {
            std::thread::spawn(move || {
                let _ = sender.send(child.wait_with_output());
            });
        }
        Err(e) => return vec![format!("llama-server ne démarre pas ({e})")],
    }
    match receiver.recv_timeout(std::time::Duration::from_secs(20)) {
        Ok(Ok(output)) => {
            let text = format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            let lines: Vec<String> =
                text.lines().map(|l| l.trim().chars().take(180).collect::<String>()).filter(|l| !l.is_empty()).collect();
            ctx.app.log.write(&format!("llama-server --list-devices: {} lignes", lines.len()));
            lines.into_iter().take(14).collect()
        }
        Ok(Err(e)) => vec![format!("lecture impossible ({e})")],
        Err(_) => vec!["pas de réponse en 20 s".into()],
    }
}

/// Sous Wayland (GNOME), la touche de dictée est le raccourci que GNOME a fait choisir (« Ctrl + ← ») ; aucun ailleurs.
fn gnome_shortcut() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        scriibe_platform::linux::wayland_trigger()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Sous Wayland (GNOME), le raccourci de commande accepté par GNOME ; aucun ailleurs.
fn gnome_command_shortcut() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        scriibe_platform::linux::wayland_command_trigger()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Sous Wayland (GNOME), le raccourci de traduction accepté par GNOME ; aucun ailleurs.
fn gnome_translate_shortcut() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        scriibe_platform::linux::wayland_translate_trigger()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Les commandes vocales pour la carte des réglages : identifiant, phrases par défaut et phrases en vigueur, en français et en anglais.
fn commands_view(settings: &scriibe_core::settings::AppSettings) -> Value {
    use scriibe_core::commands::{builtin, effective_phrases, Lang};
    // Les commandes livrées, puis les quatre sites de recherche (sous la touche de commande) ; ceux de la personne sont dans ses réglages.
    // Pour chaque langue des packs : `<code>_default` (phrases par défaut) et `<code>` (en vigueur), `fr`, `en` et `es` pour la page d'aujourd'hui.
    let commands: Vec<Value> = builtin()
        .iter()
        .chain(scriibe_core::web_search::builtin_defs().iter())
        .chain(scriibe_core::mail::defs().iter())
        .chain(scriibe_core::rewrite::defs().iter())
        .map(|def| {
            let mut entry = serde_json::Map::new();
            entry.insert("id".into(), json!(def.id));
            for lang in Lang::all() {
                entry.insert(format!("{}_default", lang.code()), json!(def.phrases_in(lang)));
                entry.insert(lang.code().into(), json!(effective_phrases(def, &settings.voice_commands, lang)));
            }
            Value::Object(entry)
        })
        .collect();
    // « Mes applications » (C11, tâche 2) : les mots d'ouverture (par défaut et en vigueur), les phrases calculées de chaque application et
    // les doublons écartés avec ce qui les détient. Ces textes ne vont qu'à la page de cet ordinateur, jamais au journal.
    let computed = scriibe_core::voice_app::calculated(settings);
    let calculated: serde_json::Map<String, Value> =
        settings.voice_apps.iter().zip(&computed.phrases).map(|(a, phrases)| (a.id.clone(), json!(phrases))).collect();
    let apps = json!({
        "openers_default": scriibe_core::voice_app::default_openers(),
        "openers": scriibe_core::voice_app::openers(settings),
        "calculated": calculated,
        "conflicts": computed.conflicts,
        "shadowing": computed.shadowing,
    });
    json!({"enabled": settings.voice_commands_enabled, "disabled": settings.disabled_commands, "commands": commands, "apps": apps})
}

/// Contrôle d'une phrase que la personne veut donner à une commande : au moins deux mots, pas déjà prise par une autre commande.
fn validate_command_phrase(settings: &scriibe_core::settings::AppSettings, input: &Value) -> Value {
    use scriibe_core::commands::{all_defs, validate_phrase, Lang, PhraseError, CUSTOM_PREFIX};
    // La langue du catalogue : celle de l'interface si elle a un pack, sinon le français (comme avant pour toute autre valeur).
    let lang = input["lang"].as_str().and_then(Lang::from_code).unwrap_or(Lang::FR);
    let phrase = input["phrase"].as_str().unwrap_or("");
    let id = input["id"].as_str().unwrap_or("");
    let defs = all_defs(settings);
    // Une phrase de commande de la personne vaut pour les deux langues de dictée : elle ne doit être prise dans aucune des deux.
    // Idem pour un site de recherche de la personne (ses phrases valent pour les deux langues), créé ou en projet.
    // Idem pour un extrait vocal (ses phrases valent pour les deux langues), créé ou en projet.
    let own = id.starts_with(CUSTOM_PREFIX)
        || id == scriibe_core::web_search::NEW
        || id == scriibe_core::snippet::NEW
        || id == scriibe_core::voice_app::NEW
        || settings.voice_apps.iter().any(|a| a.id == id)
        || settings.web_searches.iter().any(|w| w.id == id)
        || settings.snippets.iter().any(|s| s.id == id);
    let result = if own {
        Lang::all()
            .into_iter()
            .try_for_each(|lang| validate_phrase(phrase, id, lang, &defs, &settings.voice_commands).map(|_| ()))
            .and_then(|()| validate_phrase(phrase, id, Lang::FR, &defs, &settings.voice_commands))
    } else {
        validate_phrase(phrase, id, lang, &defs, &settings.voice_commands)
    };
    match result {
        Ok(clean) => json!({"ok": true, "phrase": clean}),
        Err(PhraseError::TooShort) => json!({"ok": false, "error": "too_short"}),
        Err(PhraseError::Taken(other)) => json!({"ok": false, "error": "taken", "other": other}),
        Err(PhraseError::UnknownCommand) => json!({"ok": false, "error": "unknown"}),
    }
}

#[cfg(test)]
mod tests {
    /// `api/status` liste les moteurs de transcription : disponibilité, raison (jamais une clé), modèles, moteur choisi.
    #[test]
    fn status_lists_the_speech_engines_with_their_availability_and_reason() {
        let have = |whisper_binary, whisper_model, deepgram_key| assistant::Installed { whisper_binary, whisper_model, deepgram_key };
        let models = vec!["ggml-base.bin".to_string()];
        let settings = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
        let list = speech_engines_view(&settings, &models, have(true, true, false));
        assert_eq!(list.iter().map(|e| e["id"].as_str().unwrap()).collect::<Vec<_>>(), ["whisper", "deepgram"]);
        assert_eq!(list[0]["available"], true);
        assert_eq!(list[0]["reason"], Value::Null);
        assert_eq!(list[0]["chosen"], true);
        assert_eq!(
            (list[0]["local"].as_bool(), list[1]["local"].as_bool()),
            (Some(true), Some(false)),
            "la voix part chez Deepgram seulement"
        );
        assert_eq!(list[0]["models"], json!(["ggml-base.bin"]));
        assert_eq!(list[1]["available"], false, "Deepgram sans clé");
        assert_eq!(list[1]["chosen"], false);
        assert!(list[1]["reason"].as_str().unwrap().contains("clé"));
        assert_eq!(list[1]["models"], json!(["nova-3"]));
        // Une clé enregistrée rend Deepgram disponible ; la réponse ne dit rien de la clé.
        let with_key = speech_engines_view(&settings, &models, have(true, true, true));
        assert_eq!(with_key[1]["available"], true);
        assert!(!with_key.iter().any(|e| e.to_string().to_lowercase().contains("secret")));
        // Whisper sans programme ni modèle : la raison nomme ce qui manque, avec le jeton de page.
        let nothing = speech_engines_view(&settings, &[], have(false, false, false));
        assert_eq!(nothing[0]["available"], false);
        assert!(nothing[0]["reason"].as_str().unwrap().contains("{page:engines}"));
        // Hors ligne strict : Deepgram refusé même avec sa clé.
        let strict = AppSettings { strict_offline: true, ..settings };
        let refused = speech_engines_view(&strict, &models, have(true, true, true));
        assert_eq!(refused[1]["available"], false);
        assert_eq!(refused[1]["reason"], json!(scriibe_core::offline::DEEPGRAM));
        assert_eq!(refused[0]["available"], true);
    }

    #[test]
    fn a_managed_engine_without_its_mark_is_never_run_to_list_the_cards() {
        use scriibe_engines::managed::{Binary, Origin};
        let folder = std::env::temp_dir().join(format!("scriibe-devices-{}", std::process::id())).join("b12864-cpu");
        std::fs::create_dir_all(&folder).unwrap();
        let program = folder.join("llama-server");
        std::fs::write(&program, "contenu").unwrap();
        let binary = Binary::new(Some((program.clone(), Origin::Managed)));
        let launcher = LlamaLauncher::with_binary(Arc::new(RealFs), llama::PORT, None, binary);
        let message = checked_binary(&launcher).unwrap_err();
        assert!(message.contains("b12864"), "{message}");
        let system = Binary::new(Some((program.clone(), Origin::System)));
        assert_eq!(checked_binary(&LlamaLauncher::with_binary(Arc::new(RealFs), llama::PORT, None, system)), Ok(program));
        let _ = std::fs::remove_dir_all(folder.parent().unwrap());
    }

    use super::*;
    use scriibe_engines::engine_update::FirstStart;
    use scriibe_engines::runtime::MemoryLog;
    use std::cell::Cell;

    fn strict() -> AppSettings {
        AppSettings { strict_offline: true, check_updates: true, ..AppSettings::default() }
    }

    fn checking() -> AppSettings {
        AppSettings { check_updates: true, ..AppSettings::default() }
    }

    /// D2, ligne 11 de l'inventaire : option cochée, la vérification automatique ne part jamais (faux réseau : aucun appel), même réglage
    /// « vérifier les mises à jour » actif et même après six heures simulées ; elle ne note rien non plus.
    #[test]
    fn strict_offline_automatic_update_check_sends_nothing() {
        let calls = Cell::new(0);
        let fake = || {
            calls.set(calls.get() + 1);
            Err::<update::Latest, String>("faux réseau".into())
        };
        let log = MemoryLog::default();
        let mut last = None;
        for _ in 0..3 {
            update_check_tick(&strict(), std::path::Path::new("."), &log, &mut last, &fake);
        }
        last = Some(Instant::now() - UPDATE_CHECK_EVERY - Duration::from_secs(1));
        update_check_tick(&strict(), std::path::Path::new("."), &log, &mut last, &fake);
        assert_eq!(calls.get(), 0, "aucune requête vers GitHub");
        assert!(log.lines().is_empty(), "rien n'est tenté, rien n'est noté");
        assert!(!auto_check_due(&strict(), None));
    }

    /// Option décochée : le comportement d'avant (une vérification au premier tour, puis une par six heures ; réglage `check_updates` respecté).
    #[test]
    fn unchecked_strict_offline_leaves_the_automatic_update_check_as_before() {
        let calls = Cell::new(0);
        let fake = || {
            calls.set(calls.get() + 1);
            Err::<update::Latest, String>("faux réseau".into())
        };
        let log = MemoryLog::default();
        let mut last = None;
        update_check_tick(&checking(), std::path::Path::new("."), &log, &mut last, &fake);
        update_check_tick(&checking(), std::path::Path::new("."), &log, &mut last, &fake);
        assert_eq!(calls.get(), 1, "une vérification, pas deux de suite");
        assert_eq!(log.lines(), vec!["mise à jour: vérification impossible (faux réseau)".to_string()]);
        last = Some(Instant::now() - UPDATE_CHECK_EVERY - Duration::from_secs(1));
        update_check_tick(&checking(), std::path::Path::new("."), &log, &mut last, &fake);
        assert_eq!(calls.get(), 2, "six heures plus tard");
        let off = AppSettings::default();
        let mut never = None;
        update_check_tick(&off, std::path::Path::new("."), &log, &mut never, &fake);
        assert_eq!(calls.get(), 2, "réglage « vérifier » décoché : rien");
    }

    /// D3, ligne 12 : option cochée, la mise en service des moteurs au premier démarrage ne télécharge rien (la fonction qui télécharge n'est pas
    /// appelée, son état « dû » reste donc intact) et le fil continue ; décochée, chaque issue se comporte comme avant.
    #[test]
    fn strict_offline_first_start_of_the_engines_downloads_nothing_and_stays_due() {
        let calls = Cell::new(0);
        let counter = &calls;
        let run = |outcome: FirstStart| {
            move || {
                counter.set(counter.get() + 1);
                outcome
            }
        };
        assert_eq!(first_start_tick(&strict(), run(FirstStart::Done(Vec::new()))), FirstStartTick::Again);
        assert_eq!(first_start_tick(&strict(), run(FirstStart::NotDue)), FirstStartTick::Again);
        assert_eq!(calls.get(), 0, "ni téléchargement, ni lecture du manifeste");
        let off = AppSettings::default();
        assert_eq!(first_start_tick(&off, run(FirstStart::Busy)), FirstStartTick::Again);
        assert_eq!(first_start_tick(&off, run(FirstStart::NotDue)), FirstStartTick::Stop);
        assert_eq!(first_start_tick(&off, run(FirstStart::Offline("x".into()))), FirstStartTick::Stop);
        assert_eq!(first_start_tick(&off, run(FirstStart::Failed("x".into()))), FirstStartTick::Stop);
        assert_eq!(first_start_tick(&off, run(FirstStart::Done(Vec::new()))), FirstStartTick::Stop);
        assert_eq!(calls.get(), 5);
    }

    /// Relecture (tâche 6) : adresse non locale en hors ligne strict, la page montre le refus et non « ne répond pas » ; locale ou option décochée : inchangé.
    #[test]
    fn strict_offline_remote_address_shows_the_refusal_not_a_silent_server() {
        let remote = AppSettings {
            strict_offline: true,
            lm_studio_url: "http://192.168.1.20:1234".into(),
            ollama_url: "http://exemple.org".into(),
            ..AppSettings::default()
        };
        assert_eq!(local_models_failure(&remote, CleanupEngine::LmStudio), scriibe_core::offline::LM_STUDIO_ADDRESS);
        assert_eq!(local_models_failure(&remote, CleanupEngine::Ollama), scriibe_core::offline::OLLAMA_ADDRESS);
        let local = AppSettings { strict_offline: true, lm_studio_url: "http://localhost:1234".into(), ..AppSettings::default() };
        assert!(local_models_failure(&local, CleanupEngine::LmStudio).starts_with("LM Studio ne répond pas"));
        let off = AppSettings { lm_studio_url: "http://192.168.1.20:1234".into(), ..AppSettings::default() };
        assert!(local_models_failure(&off, CleanupEngine::LmStudio).starts_with("LM Studio ne répond pas"));
    }

    /// R4 : la carte « État de l'installation » montre le moteur et le modèle en service, plus « et N autres », jamais la liste entière.
    #[test]
    fn the_install_card_shows_what_is_in_service_not_the_whole_catalog() {
        let models: Vec<String> = ["/m/a.gguf", "/m/b.gguf", "/m/c.gguf"].iter().map(|s| s.to_string()).collect();
        assert_eq!(in_service("", &models), ("/m/a.gguf".to_string(), 2), "sans choix : le premier trouvé");
        assert_eq!(in_service("/m/B.gguf", &models), ("/m/B.gguf".to_string(), 2), "choisi (casse ignorée), 2 autres");
        assert_eq!(in_service("", &[]), (String::new(), 0));
        let mut s = AppSettings { cleanup_engine: CleanupEngine::LlamaCpp, llama_cpp_model: "/m/b.gguf".into(), ..AppSettings::default() };
        let card = cleanup_card(&s, &models, &|_| 4242);
        assert_eq!(card["engine"], "llama.cpp");
        assert_eq!((card["model"].as_str(), card["size"].as_u64(), card["others"].as_u64()), (Some("b.gguf"), Some(4242), Some(2)));
        s.cleanup_engine = CleanupEngine::LmStudio;
        s.lm_studio_model = "qwen3".into();
        let card = cleanup_card(&s, &models, &|_| panic!("aucune lecture de disque pour LM Studio"));
        assert_eq!((card["id"].as_str(), card["model"].as_str(), card["others"].as_u64()), (Some("lmStudio"), Some("qwen3"), Some(0)));
        assert!(card["size"].is_null());
        s.cleanup_engine = CleanupEngine::None;
        assert_eq!(cleanup_card(&s, &models, &|_| 0)["model"], "");
    }

    /// R5 : la page reconnaît le modèle chargé par son dépôt ou son fichier ; un autre modèle n'est jamais pris pour celui du catalogue.
    #[test]
    fn a_catalog_entry_is_recognised_as_loaded_by_repo_or_file() {
        let entry = scriibe_core::unsloth_catalog::find("qwen3.5-2b").unwrap();
        assert!(entry_is_loaded(entry, "unsloth/Qwen3.5-2B-GGUF"));
        assert!(entry_is_loaded(entry, "/home/x/.cache/qwen3.5-2b-q4_k_m.gguf"));
        assert!(!entry_is_loaded(entry, "unsloth/gemma-4-E4B-it"));
        assert!(!entry_is_loaded(entry, ""));
    }

    /// L'état de l'option est global (second rempart des fonctions réseau) : les tests qui le changent passent l'un après l'autre.
    static STRICT_LOCK: Mutex<()> = Mutex::new(());

    /// R2 (C2, tâche 2) : en hors ligne strict, **aucune** requête ne part, même sur clic. Remplace l'ancien test (D2, D3) qui figeait
    /// l'exception des téléchargements, de la recherche Hugging Face et de la mise à jour de Scriibe.
    /// Premier rempart : chaque route qui sort de l'ordinateur est classée, et la classe est refusée avant tout travail.
    #[test]
    fn strict_offline_every_outgoing_route_is_refused_before_any_work() {
        use scriibe_core::offline::{outgoing_refusal, Outgoing};
        let routes = [
            ("api/downloads/resolve", Outgoing::ModelDownload),
            ("api/downloads/start", Outgoing::ModelDownload),
            ("api/premier-lancement/plan", Outgoing::ModelDownload),
            ("api/premier-lancement/installer", Outgoing::ModelDownload),
            ("api/hub/look", Outgoing::HubSearch),
            ("api/unsloth/load", Outgoing::UnslothLoad),
            ("api/update/check", Outgoing::ScriibeUpdate),
            ("api/update/versions", Outgoing::ScriibeUpdate),
            ("api/update/version-check", Outgoing::ScriibeUpdate),
            ("api/update/reinstall-check", Outgoing::ScriibeUpdate),
            ("api/update/install", Outgoing::ScriibeUpdate),
        ];
        for (path, what) in routes {
            assert_eq!(outgoing_gesture(&Method::Post, path), Some(what), "{path}");
            assert_eq!(outgoing_gesture(&Method::Get, path), None, "{path} en GET");
            assert!(outgoing_refusal(true, what).is_some_and(|m| m.contains("{page:engines}")), "{path}");
            assert_eq!(outgoing_refusal(false, what), None, "{path} : case décochée, rien ne change");
        }
        // Les routes locales ne sont pas touchées (liste des modèles installés, état des téléchargements, retour à la version précédente).
        for path in [
            "api/models",
            "api/downloads",
            "api/premier-lancement/etat",
            "api/autorisations",
            "api/autorisations/ouvrir",
            "api/autorisations/relancer",
            "api/update",
            "api/update/revert",
            "api/models/delete",
            "api/settings",
            "api/unsloth/models",
            "api/unsloth/progress",
            "api/unsloth/ack",
        ] {
            assert_eq!(outgoing_gesture(&Method::Post, path), None, "{path}");
        }
    }

    /// Second rempart : même sans passer par la route, chaque fonction qui parle à Internet refuse (message exact, aucune connexion :
    /// une connexion tentée rendrait une erreur de réseau ou une réponse, jamais ce texte) ; un téléchargement en cours est coupé.
    #[test]
    fn strict_offline_network_functions_refuse_without_any_request() {
        use scriibe_core::offline::{outgoing_refusal, set_strict, Outgoing};
        use std::io::Read;
        let _serial = lock(&STRICT_LOCK);
        set_strict(true);
        let hub = outgoing_refusal(true, Outgoing::HubSearch).unwrap();
        let model = outgoing_refusal(true, Outgoing::ModelDownload).unwrap();
        let scriibe = outgoing_refusal(true, Outgoing::ScriibeUpdate).unwrap();
        assert_eq!(downloads::hub_list("unsloth/gemma", hub::Kind::Llama).unwrap_err(), hub);
        assert_eq!(downloads::hub_search("gemma", hub::Kind::Llama, "popular").unwrap_err(), hub);
        assert_eq!(downloads::resolve("hf:unsloth/gemma/x.gguf", std::path::Path::new(".")).unwrap_err(), model);
        assert_eq!(update::latest().unwrap_err(), scriibe);
        assert_eq!(update::installed().unwrap_err(), scriibe);
        assert_eq!(update::versions().err().unwrap(), scriibe);
        assert_eq!(update::chosen(update::current_version()).unwrap_err(), scriibe);
        assert_eq!(update::download("https://exemple.org/x.zip", 0, 0, &|_, _| {}).unwrap_err(), scriibe);
        // Un téléchargement commencé : le lecteur s'arrête au prochain morceau quand la case est cochée.
        set_strict(false);
        let mut reader = downloads::StrictReader { inner: std::io::Cursor::new(vec![1u8; 10]), what: Outgoing::ModelDownload };
        let mut buffer = [0u8; 4];
        assert_eq!(reader.read(&mut buffer).unwrap(), 4);
        set_strict(true);
        assert_eq!(reader.read(&mut buffer).unwrap_err().to_string(), model);
        set_strict(false);
    }

    /// La page contrôle la phrase d'un extrait (créé ou en projet) : un mot seul est permis, une phrase déjà prise est refusée dans les deux langues.
    #[test]
    fn the_phrase_of_a_snippet_is_checked_for_both_languages_and_one_word_is_enough() {
        let snippet = scriibe_core::snippet::Snippet {
            id: "extrait.1".into(),
            name: "Adresse".into(),
            phrases: vec!["mon adresse".into()],
            text: "12 rue des Lilas".into(),
        };
        let settings = AppSettings { snippets: scriibe_core::snippet::Snippet::cleaned(vec![snippet]), ..AppSettings::default() };
        let check =
            |id: &str, phrase: &str, lang: &str| validate_command_phrase(&settings, &json!({"id": id, "lang": lang, "phrase": phrase}));
        assert_eq!(check("extrait.nouveau", "signature", "fr")["ok"], true, "un mot seul suffit pour un extrait");
        assert_eq!(check("extrait.nouveau", "mon adresse", "en"), json!({"ok": false, "error": "taken", "other": "extrait.1"}));
        assert_eq!(check("extrait.nouveau", "mettre en gras", "fr")["other"], "format.gras");
        assert_eq!(check("extrait.1", "mon adresse", "fr")["ok"], true, "sa propre phrase");
        assert_eq!(check("extrait.9", "bonjour", "fr")["error"], "unknown");
    }

    #[test]
    fn the_phrase_of_an_app_is_checked_for_both_languages_and_the_mail_phrases_are_taken() {
        let app = scriibe_core::voice_app::VoiceApp {
            id: "appli.1".into(),
            name: "Safari".into(),
            app_id: "com.apple.Safari".into(),
            phrases: vec!["ouvre le navigateur".into()],
            names: Vec::new(),
        };
        let settings = AppSettings { voice_apps: scriibe_core::voice_app::VoiceApp::cleaned(vec![app]), ..AppSettings::default() };
        let check =
            |id: &str, phrase: &str, lang: &str| validate_command_phrase(&settings, &json!({"id": id, "lang": lang, "phrase": phrase}));
        assert_eq!(check("appli.nouveau", "navigateur", "fr")["ok"], true, "un mot seul suffit pour une application");
        assert_eq!(check("appli.nouveau", "ouvre le navigateur", "en"), json!({"ok": false, "error": "taken", "other": "appli.1"}));
        assert_eq!(check("appli.nouveau", "nouveau mail", "fr"), json!({"ok": false, "error": "taken", "other": "mail.nouveau"}));
        assert_eq!(check("mail.nouveau", "nouveau message", "fr")["ok"], true, "une autre phrase pour le mail");
        assert_eq!(check("appli.1", "ouvre le navigateur", "fr")["ok"], true, "sa propre phrase");
        assert_eq!(check("appli.9", "bonjour", "fr")["error"], "unknown");
        // La carte montre « nouveau mail » avec ses phrases.
        let view = commands_view(&settings);
        assert!(view["commands"].as_array().unwrap().iter().any(|c| c["id"] == "mail.nouveau" && c["fr"][0] == "nouveau mail"));
    }

    #[test]
    fn the_page_cannot_change_the_schema_version_of_the_settings() {
        let before = AppSettings::default();
        let after = merge_settings(&before, &json!({"schemaVersion": 99, "language": "en"})).unwrap();
        assert_eq!(after.schema_version, before.schema_version, "ignoré sans erreur : la page peut renvoyer le bloc entier");
        assert_eq!(after.language, scriibe_core::settings::DictationLanguage::EN);
    }

    /// Le dossier des modèles choisi dans l'onglet Installation (« Choisir un dossier… », « Dossier de LM Studio ») est gardé après un
    /// redémarrage ; « Aucun » (chaîne vide) aussi. Même chemin que la route `api/settings` : verrou, fusion, écriture, puis relecture du
    /// disque par une configuration neuve, comme au lancement.
    #[test]
    fn the_chosen_models_folder_is_kept_after_a_restart_and_so_is_none() {
        let (dir, config, _) = profiles_io::tests::world("extra-folder-restart");
        let chosen = dir.join("LM Studio").join("models").to_string_lossy().into_owned();
        let save = |config: &FileConfig, value: &str| {
            let (_guard, changes) = settings_guard(config, &json!({"extraModelsFolder": value})).unwrap();
            let after = merge_settings(&config.settings(), &changes).unwrap();
            config.save_settings(&after).unwrap();
        };
        // Réglage de l'ordinateur : relu sans choisir d'utilisateur.
        let reopened = || FileConfig::new(dir.clone()).settings().extra_models_folder;
        save(&config, &chosen);
        drop(config);
        assert_eq!(reopened(), chosen, "le dossier choisi est relu du disque");
        let config = FileConfig::new(dir.clone());
        save(&config, "");
        assert_eq!(reopened(), "", "« Aucun » aussi");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_page_cannot_change_the_active_user() {
        let before = AppSettings { active_profile: Some("AAAA".into()), ..AppSettings::default() };
        let after = merge_settings(&before, &json!({"activeProfile": "BBBB", "language": "en"})).unwrap();
        assert_eq!(after.active_profile.as_deref(), Some("AAAA"), "ignoré sans erreur");
        assert_eq!(after.language, scriibe_core::settings::DictationLanguage::EN);
    }

    #[test]
    fn a_change_of_the_users_settings_is_checked_against_the_active_user_but_a_computer_setting_is_not() {
        let (dir, config, _) = profiles_io::tests::world("settings-guard");
        let active = config.active_profile_id().unwrap();
        // Un réglage de l'utilisateur (langue) venu d'une page qui croit un autre utilisateur actif : refusé (409), rien n'est écrit.
        assert_eq!(settings_guard(&config, &json!({"language": "en", "profile": "AUTRE"})).err(), Some(Failure::Stale));
        assert_eq!(
            settings_guard(&config, &json!({"customModes": [], "profile": "AUTRE"})).err(),
            Some(Failure::Stale),
            "les blocs entiers aussi"
        );
        // Un réglage de l'ordinateur (thème) s'écrit quel que soit l'utilisateur ; la clé `profile` n'arrive jamais à `merge_settings`.
        let (_guard, changes) = settings_guard(&config, &json!({"theme": "dark", "profile": "AUTRE"})).unwrap();
        assert_eq!(changes, json!({"theme": "dark"}));
        drop(_guard);
        let (_guard, changes) = settings_guard(&config, &json!({"language": "en", "profile": active})).unwrap();
        assert_eq!(changes, json!({"language": "en"}));
        drop(_guard);
        assert!(settings_guard(&config, &json!({"language": "en"})).is_ok(), "sans `profile` : pas de contrôle");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_dictionary_of_a_page_that_has_the_wrong_user_in_mind_is_refused_and_nothing_is_written() {
        let (dir, config, _) = profiles_io::tests::world("dictionary-guard");
        let active = config.active_profile_id().unwrap();
        let stale = write_dictionary(&config, &json!({"words": ["intrus"], "corrections": [], "profile": "AUTRE"}));
        assert_eq!(stale, Err(Failure::Stale));
        assert!(config.dictionary().words.is_empty(), "rien n'a été écrit chez l'utilisateur actif");
        let saved = write_dictionary(&config, &json!({"words": ["Scriibe"], "corrections": [], "profile": active})).unwrap();
        assert_eq!(saved["words"], json!(["Scriibe"]));
        assert_eq!(config.dictionary().words, vec!["Scriibe"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_mode_chosen_by_a_page_that_has_the_wrong_user_in_mind_is_refused() {
        let (dir, config, _) = profiles_io::tests::world("mode-guard");
        let active = config.active_profile_id().unwrap();
        let before = config.settings().mode_choice();
        assert_eq!(pick_mode(&config, Some(Some("AUTRE")), "formal").err(), Some(Failure::Stale));
        assert_eq!(config.settings().mode_choice(), before);
        assert!(pick_mode(&config, Some(Some(&active)), "formal").is_ok());
        assert_eq!(config.settings().mode_choice(), "formal");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_greeting_names_the_user_only_when_there_are_several_and_the_first_name_is_empty() {
        let mut settings = AppSettings::default();
        // Un seul utilisateur : rien ne change (le prénom du compte de l'ordinateur sert de repli).
        assert_eq!(greeting_name(&settings, "Principal", 1), settings.greeting_name(scriibe_platform::machine::first_name()));
        assert_eq!(
            greeting_name(&settings, "Principal", 2),
            "Principal",
            "plusieurs utilisateurs, prénom vide : le nom de l'utilisateur actif"
        );
        settings.first_name = "Léa".into();
        assert_eq!(greeting_name(&settings, "Principal", 2), "Léa", "un prénom choisi l'emporte");
        settings.first_name = "   ".into();
        assert_eq!(greeting_name(&settings, "Bruno", 3), "Bruno");
        assert_eq!(
            greeting_name(&settings, "", 3),
            settings.greeting_name(scriibe_platform::machine::first_name()),
            "pas de nom connu : repli"
        );
    }

    #[test]
    fn words_that_differ_only_by_an_accented_capital_are_the_same_word() {
        let cleaned = clean_dictionary(&json!({"words": ["École", "école", "Claude  Code", "claude code"], "corrections": []}));
        assert_eq!(cleaned.words, vec!["École", "Claude  Code"]);
    }

    #[test]
    fn a_heard_phrase_sent_twice_by_the_page_is_kept_once() {
        let cleaned = clean_dictionary(&json!({
            "words": [],
            "corrections": [
                {"heard": "cloud code", "written": "Claude Code"},
                {"heard": " Cloud   Code ", "written": "autre"},
                {"heard": "cri be", "written": "Scriibe"},
            ],
        }));
        assert_eq!(
            cleaned.corrections,
            vec![
                Correction { heard: "cloud code".into(), written: "Claude Code".into() },
                Correction { heard: "cri be".into(), written: "Scriibe".into() }
            ]
        );
    }

    #[test]
    fn the_dictionary_sent_by_the_page_is_cleaned() {
        let cleaned = clean_dictionary(&json!({
            "words": ["  Scriibe ", "", "scriibe", "Tauri"],
            "corrections": [{"heard": " cri be ", "written": "Scriibe"}, {"heard": "", "written": "x"}, {"heard": "a"}],
        }));
        assert_eq!(cleaned.words, vec!["Scriibe", "Tauri"], "espaces retirés, mot vide et doublon (majuscules ignorées) écartés");
        assert_eq!(cleaned.corrections, vec![Correction { heard: "cri be".into(), written: "Scriibe".into() }]);
    }

    /// L'accord de la reformulation (chantier 6, étape 4) : la page n'envoie que `true` ou `false` ; le serveur le lie au moteur, au modèle
    /// et à l'adresse choisis **après** les autres changements ; un accord fabriqué par la page (un objet) est refusé.
    #[test]
    fn the_rewrite_consent_is_given_only_for_the_engine_shown_and_falls_when_it_changes() {
        let before = AppSettings::default();
        let given = merge_settings(&before, &json!({"rewriteConsent": true})).unwrap();
        assert_eq!(given.rewrite_consent, scriibe_core::rewrite::binding(&before));
        assert!(scriibe_core::rewrite::consent_matches(&given));
        let forged = json!({"rewriteConsent": {"engine": "lmStudio", "model": "x", "address": "http://evil.example"}});
        assert!(merge_settings(&before, &forged).is_err());
        assert!(merge_settings(&given, &json!({"rewriteConsent": "oui"})).is_err());
        assert_eq!(merge_settings(&given, &json!({"rewriteConsent": false})).unwrap().rewrite_consent, None);
        assert_eq!(merge_settings(&given, &json!({"rewriteConsent": null})).unwrap().rewrite_consent, None);
        assert_eq!(merge_settings(&given, &json!({"cleanupModel": "autre/modele"})).unwrap().rewrite_consent, None, "tombe");
        assert_eq!(merge_settings(&given, &json!({"pauseMedia": true})).unwrap().rewrite_consent, given.rewrite_consent, "gardé");
        let both = merge_settings(
            &before,
            &json!({"cleanupEngine": "lmStudio", "lmStudioURL": "http://192.168.1.20:1234", "lmStudioModel": "g", "rewriteConsent": true}),
        )
        .unwrap();
        let consent = both.rewrite_consent.unwrap();
        assert_eq!(
            (consent.address.as_str(), consent.model.as_str()),
            ("http://192.168.1.20:1234", "g"),
            "lié au moteur d'après les changements"
        );
        let llama = merge_settings(&before, &json!({"cleanupEngine": "llamaCpp", "rewriteConsent": true})).unwrap();
        assert_eq!(llama.rewrite_consent, None, "llama.cpp est toujours sur cet ordinateur : pas d'accord");
    }

    #[test]
    fn unsloth_only_accepts_this_computer_s_address_and_an_old_file_reads_without_it() {
        let before = AppSettings::default();
        let ok = merge_settings(&before, &json!({"cleanupEngine": "unsloth", "unslothUrl": "http://127.0.0.1:8888", "unslothModel": "m"}))
            .unwrap();
        assert_eq!(
            (ok.cleanup_engine, ok.unsloth_url.as_str(), ok.unsloth_model.as_str()),
            (CleanupEngine::Unsloth, "http://127.0.0.1:8888", "m")
        );
        for url in ["http://192.168.1.20:8888", "http://exemple.org", "http://localhost@exemple.org:8888"] {
            let err = merge_settings(&before, &json!({"unslothUrl": url})).unwrap_err();
            assert_eq!(err, scriibe_core::offline::UNSLOTH_ADDRESS, "{url}");
        }
        // Un fichier de Scribe (sans ces clés) se relit sans erreur, avec l'adresse par défaut.
        let old = AppSettings::from_value(&json!({"cleanupEngine": "lmStudio"})).unwrap();
        assert_eq!((old.unsloth_url.as_str(), old.unsloth_model.as_str()), ("http://localhost:8888", ""));
        // Aucun champ de clé dans les réglages écrits.
        let written = serde_json::to_string(&ok).unwrap().to_lowercase();
        assert!(!written.contains("apikey") && !written.contains("unslothkey"), "{written}");
    }

    #[test]
    fn settings_changes_are_merged_by_key_and_unknown_or_unsafe_ones_are_refused() {
        let before = AppSettings::default();
        let after = merge_settings(&before, &json!({"pauseMedia": true, "llamaIdleMinutes": 120, "language": "en"})).unwrap();
        assert!(after.pause_media);
        assert_eq!(after.llama_idle_minutes, 120);
        assert_eq!(after.language.raw(), "en");
        assert_eq!(after.cleanup_model, before.cleanup_model, "le reste ne bouge pas");
        assert!(merge_settings(&before, &json!({"inconnu": 1})).unwrap_err().contains("inconnu"));
        assert!(merge_settings(&before, &json!({"llamaDevice": "Vulkan0; calc"})).is_err());
        assert!(merge_settings(&before, &json!([1])).is_err());
        let kept = merge_settings(&before, &json!({"historyKeepDays": 30})).unwrap();
        assert_eq!(kept.history_keep_days, Some(30), "réglage facultatif absent du fichier tant qu'il n'a pas de valeur");
        // Les touches de dictée : une combinaison valide passe, une touche inconnue ou dangereuse est refusée.
        let keys = merge_settings(&before, &json!({"dictationKeys": ["left_control", "f9"], "translateKeys": ["left_shift"]})).unwrap();
        assert_eq!((keys.dictation_keys.len(), keys.translate_keys.len()), (2, 1));
        assert!(merge_settings(&before, &json!({"dictationKeys": ["a"]})).is_err());
        if cfg!(target_os = "macos") {
            // Sur Mac : Option, Commande et Fn sont proposées, pas la touche Windows ; ⌘ ne peut pas dicter et traduire à la fois.
            assert!(merge_settings(&before, &json!({"dictationKeys": ["right_option"]})).is_ok());
            assert!(merge_settings(&before, &json!({"dictationKeys": ["fn"], "translateKeys": ["left_command"]})).is_ok());
            assert!(merge_settings(&before, &json!({"dictationKeys": ["left_win"]})).is_err());
            assert!(merge_settings(&before, &json!({"dictationKeys": ["left_command", "right_command"]})).unwrap_err().contains("⌘"));
        } else {
            // Des touches de modification seules sont permises (l'écoute attend 0,3 s) ; Maj ne peut pas dicter et traduire à la fois.
            assert!(merge_settings(&before, &json!({"dictationKeys": ["left_win"]})).is_ok());
            assert!(merge_settings(&before, &json!({"dictationKeys": ["left_shift"]})).unwrap_err().contains("Maj"));
        }
        assert!(merge_settings(&before, &json!({"dictationKeys": ["a"]})).is_err(), "une lettre ne dicte pas");
        assert!(merge_settings(&before, &json!({"dictationKeys": ["f9"], "translateKeys": ["f9"]})).is_err());
    }
}
