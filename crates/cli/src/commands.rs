use crate::app::{self, build, describe_engines, models_folder, Choices};
use crate::overlay::{OverlayIndicator, OverlayModel};
use crate::web::{SwitchHistory, SwitchPaster, TeeIndicator, TestSinks};
use scriibe_core::microphone::MicLevel;
use scriibe_core::settings::CleanupEngine;
use scriibe_engines::fs::RealFs;
use scriibe_engines::llama;
use scriibe_engines::runtime::{KeyKind, Log};
use scriibe_engines::server::Launcher;
use scriibe_platform::indicator::{ConsoleIndicator, Indicator};
use scriibe_platform::instance::{self, Instance, InstanceLock};
use scriibe_platform::paste::{PasteOutcome, Paster};
use scriibe_platform::storage::{FileHistory, FileLog, HistorySink};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Le lancement de l'application, **sous le verrou d'instance** : restauration en attente, migration vers le rangement par utilisateur
/// (étape 4b), puis réglages. Rien n'a lu le dossier avant.
fn setup_locked() -> Result<(Arc<scriibe_platform::storage::FileConfig>, Arc<FileLog>), String> {
    let config = app::open_config();
    // Une mise à jour restée en attente (coupure pendant l'échange, veilleur disparu) est traitée avant tout : R11.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let pending_notes = scriibe_platform::pending_update::reconcile_at_launch(config.folder(), crate::web::app_version(), now).messages;
    // L'instantané des réglages de la version qu'on remplace existe-t-il ? Sinon on le prend ici, avant toute écriture (restauration,
    // migration).
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let snapshot_notes = scriibe_platform::snapshots::check_at_launch(config.folder(), crate::web::app_version(), &stamp);
    // Une sauvegarde à restaurer (préparée avant la relance) est appliquée avant toute lecture du dossier.
    let restored = scriibe_platform::restore::apply_pending(config.folder());
    let migration = scriibe_platform::migration::run(config.folder());
    if let Some(profile) = &migration.profile {
        config.switch_profile(Some(profile.clone()));
    }
    if config.create_settings_if_missing().map_err(|e| format!("impossible d'écrire {} ({e})", config.settings_path().display()))? {
        eprintln!("Premier lancement : réglages créés dans {}", config.settings_path().display());
    }
    app::migrate_engine_options(&config);
    let log = Arc::new(FileLog::new(config.folder(), true));
    // Le journal les recopie aussi à l'écran (`echo`).
    for message in pending_notes.iter().chain(&snapshot_notes).chain(&restored).chain(&migration.messages) {
        log.write(message);
    }
    Ok((config, log))
}

/// Les sous-commandes de diagnostic (`essai`, `verifier`) : pas de verrou d'instance, donc **jamais** de migration ni d'écriture au
/// lancement. Elles lisent l'utilisateur actif d'un dossier déjà migré, et s'arrêtent sur un message sinon.
fn setup_readonly(echo_log: bool) -> Result<(Arc<scriibe_platform::storage::FileConfig>, Arc<FileLog>), String> {
    use scriibe_platform::migration::State;
    let config = app::open_config();
    match scriibe_platform::migration::state(config.folder()) {
        State::Ready(profile) | State::Refused(Some(profile)) => config.switch_profile(Some(profile)),
        State::Refused(None) => {}
        State::NotMigrated => {
            return Err(format!(
            "les données de {} ne sont pas encore rangées par utilisateur : lance Scriibe une fois (sans sous-commande), puis recommence",
            config.folder().display()
        ))
        }
    }
    let log = Arc::new(FileLog::new(config.folder(), echo_log));
    Ok((config, log))
}

/// `essai` ne colle rien : le texte est affiché.
struct ConsolePaster;

impl Paster for ConsolePaster {
    fn paste(&self, text: &str, _: bool) -> PasteOutcome {
        println!("\n--- texte qui serait collé ---\n{text}\n------------------------------");
        PasteOutcome::Pasted
    }

    // `essai` ne colle pas un extrait : il n'en dit que la longueur (le texte est confidentiel).
    fn paste_transient(&self, text: &str) -> PasteOutcome {
        println!("\n--- extrait qui serait collé ({} signes) ---", text.chars().count());
        PasteOutcome::Pasted
    }

    // `essai` n'ouvre aucune adresse : il l'affiche à l'écran (sortie de cette sous-commande, pas le journal).
    fn open_address(&self, url: &str) -> Result<(), &'static str> {
        println!("\n--- adresse qui serait ouverte ---\n{url}\n----------------------------------");
        Ok(())
    }

    // `essai` n'ouvre aucune application : il n'en dit rien (ni le nom, ni l'identifiant).
    fn open_app(&self, _: &str) -> Result<(), &'static str> {
        println!("\n--- une application de la liste serait ouverte ---");
        Ok(())
    }
}

/// `essai` ne garde rien dans l'historique.
struct NoHistory;

impl HistorySink for NoHistory {
    fn record(&self, _: scriibe_core::history::Dictation) {}
}

/// Ajouté par la mise à jour au programme qu'elle relance : l'ancien n'a peut-être pas encore libéré le verrou d'instance.
pub const RESTARTED: &str = "--relance";

/// Prend le verrou d'instance. `None` : une autre Scriibe tourne déjà sur ce dossier de données, elle a été priée de montrer sa fenêtre.
fn single_instance(folder: &std::path::Path) -> Option<InstanceLock> {
    let wait = if std::env::args().any(|a| a == RESTARTED) { Duration::from_secs(15) } else { Duration::ZERO };
    let deadline = Instant::now() + wait;
    loop {
        match instance::acquire(folder) {
            Instance::First(lock) => return Some(lock),
            Instance::Running if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(200)),
            Instance::Running => break,
        }
    }
    eprintln!("Scriibe tourne déjà : sa fenêtre est remise au premier plan.");
    instance::allow_foreground();
    match instance::running_url(folder, Duration::from_secs(5)) {
        Some(url) => {
            if let Err(e) = ureq::post(&format!("{url}api/instance/show")).timeout(Duration::from_secs(5)).send_string("{}") {
                eprintln!("L'autre Scriibe n'a pas répondu ({e}) : ferme-la depuis l'icône de la zone de notification.");
            }
        }
        None => eprintln!("L'autre Scriibe n'a pas annoncé son adresse : ferme-la depuis l'icône de la zone de notification."),
    }
    None
}

/// `scriibe revenir` : remet la version précédente (gardée par la dernière mise à jour) à la place de celle-ci, sans réseau ni interface, puis
/// la relance. Marche même si la version actuelle ne démarre pas. Scriibe doit être fermée.
pub fn revert() -> Result<(), String> {
    let folder = scriibe_platform::storage::data_folder();
    let lock =
        match instance::acquire(&folder) {
            Instance::First(lock) => lock,
            Instance::Running => return Err(
                "Scriibe tourne : ferme-la (icône de la zone de notification ou de la barre des menus), puis relance « scriibe revenir »."
                    .into(),
            ),
        };
    let log = FileLog::new(&folder, true);
    let relaunch = crate::web::revert_previous(&folder, &log)?;
    drop(lock);
    println!("La version précédente est remise en place.");
    if let crate::web::Relaunch::Revert { launch } = relaunch {
        crate::web::launch_reverted(&launch, std::process::id())
            .map_err(|e| format!("relance impossible ({e}) : ouvre Scriibe à la main"))?;
    }
    Ok(())
}

/// La sous-commande interne du veilleur de mise à jour (lancée depuis l'ancienne version mise de côté).
pub const WATCH: &str = "veiller-mise-a-jour";

/// `scriibe veiller-mise-a-jour [--attendre <pid>]` : voir `scriibe_platform::watcher`. Sortie 0 si la nouvelle version a démarré ou si
/// l'ancienne est rétablie, 1 si le retour a échoué.
pub fn watch_update(args: &[String]) -> Result<(), String> {
    use scriibe_platform::watcher::{system::SystemPorts, Outcome, Timings, Watcher};
    let parent = args.iter().position(|a| a == "--attendre").and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<u32>().ok());
    let data = scriibe_platform::storage::data_folder();
    let ports = SystemPorts { data: data.clone(), log: Box::new(FileLog::new(&data, true)) };
    let clock = scriibe_engines::runtime::SystemClock::default();
    match (Watcher { clock: &clock, ports: &ports, timings: Timings::system() }).watch(parent) {
        Outcome::Failed(message) => Err(message),
        Outcome::Nothing | Outcome::Started | Outcome::Returned | Outcome::NotReturned => Ok(()),
    }
}

/// « Démarrée » pour le veilleur : serveur, réglages, fenêtre, icône et crochet clavier sont prêts (R10). Avant le chargement des modèles.
fn announce_started(folder: &std::path::Path, log: &Arc<dyn Log>) {
    let from = scriibe_platform::pending_update::read(folder).map(|p| p.from);
    if scriibe_platform::pending_update::mark_started(folder, crate::web::app_version()) {
        log.write("mise à jour: cette version a démarré (serveur, réglages, fenêtre, icône, crochet clavier)");
        // Venue d'une version sans étape des moteurs (0.15 ou avant) : ses moteurs sont mis en service à un moment inactif (une fois).
        if let (Some(from), Some(engines)) = (from, scriibe_engines::engines_folder()) {
            if scriibe_engines::engine_update::expect_first_start(&engines, crate::web::app_version(), &from).unwrap_or(false) {
                log.write(&format!("moteurs: version venue de la {from}, sans étape des moteurs : mise en service au premier démarrage"));
            }
        }
        // Bascule réussie : les anciennes versions des moteurs partent (D5 : deux par moteur), hors du fil du démarrage.
        if let Some(engines) = scriibe_engines::engines_folder() {
            let log = log.clone();
            let _ = std::thread::Builder::new().name("scriibe-nettoyage-moteurs".into()).spawn(move || {
                scriibe_engines::engine_update::clean(&engines, log.as_ref());
            });
        }
    }
}

/// Version cassée volontaire, pour l'essai du veilleur (tâche 9) : **seulement** compilée avec la fonctionnalité `depot-essai` (jamais dans une
/// version publiée). Le mode se choisit **à la compilation** par `SCRIIBE_CASSEE` : `plante` (le programme s'arrête tout de suite, après avoir
/// écrit son PID) ou `bloque` (il reste en vie sans jamais dire « démarrée » : le veilleur l'arrête par son PID au bout de 90 s). Sans la
/// variable, rien ne change.
#[cfg(feature = "depot-essai")]
fn broken_on_purpose() {
    match option_env!("SCRIIBE_CASSEE") {
        Some("plante") => {
            eprintln!("Version cassée volontaire (essai) : arrêt immédiat.");
            std::process::exit(3);
        }
        Some("bloque") => {
            eprintln!("Version cassée volontaire (essai) : reste en vie sans démarrer.");
            loop {
                std::thread::sleep(Duration::from_secs(3600));
            }
        }
        _ => {}
    }
}

pub fn run() -> Result<(), String> {
    // Démarrage discret (entrée de lancement à l'ouverture de session) : sous Windows, pas de console noire (la fermer tuerait Scriibe).
    // Lancée par le raccourci de l'installateur (`--sans-console`) : pas de console non plus, mais la fenêtre s'ouvre.
    if std::env::args().any(|a| a == "--sans-navigateur" || a == "--sans-console") {
        scriibe_platform::autostart::detach_console();
    }
    crate::web::remove_update_leftovers();
    // Le verrou d'instance d'abord : la restauration et la migration déplacent des fichiers, une deuxième Scriibe ne doit rien lire avant.
    let folder = scriibe_platform::storage::data_folder();
    std::fs::create_dir_all(&folder).map_err(|e| format!("impossible de créer {} ({e})", folder.display()))?;
    let Some(instance_lock) = single_instance(&folder) else { return Ok(()) };
    // Premier signe de vie pour le veilleur : le PID, dès que le verrou est pris (R10). Pas avant : un second lancement de la même version
    // (double-clic pendant le démarrage) écrirait son PID puis s'arrêterait sur le verrou, et le veilleur retirerait une version saine
    // (relecture du lot 1, I1).
    let _ = scriibe_platform::pending_update::mark_alive(&folder, crate::web::app_version(), std::process::id());
    // Windows, installée par l'installateur : « Applications installées » affiche la version d'après une mise à jour.
    // Instance d'essai isolée (SCRIIBE_DATA) : le registre appartient à l'installation habituelle.
    if !scriibe_platform::storage::is_isolated() {
        scriibe_platform::installed::refresh_version(crate::web::app_version());
    }
    #[cfg(feature = "depot-essai")]
    broken_on_purpose();
    let (config, log) = setup_locked()?;
    // Un plantage (dans n'importe quel fil) est consigné avant le traitement habituel.
    let panic_log = log.clone();
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        panic_log.write(&format!("plantage: {info}"));
        previous_hook(info);
    }));
    // Les packs de langue ajoutés : ce qui a été accepté ou écarté, au journal (la carte « Langues » des Réglages le montre aussi).
    for line in crate::langues::journal_lines() {
        log.write(&line);
    }
    // Scriibe déplacée : l'entrée de démarrage, si elle existe, est réécrite pour viser le nouvel emplacement.
    if scriibe_platform::autostart::refresh() {
        log.write("démarrage: entrée réécrite (Scriibe a changé d'emplacement)");
    }
    let platform = scriibe_platform::system();
    let settings = config.settings();
    eprintln!("Scriibe — {}", describe_engines(&settings));
    eprintln!("Données : {}", config.folder().display());

    // L'adresse de la page d'essais n'est connue qu'une fois son serveur démarré ; l'icône la lit au moment du clic.
    let page_url: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    // Ce que le menu de l'icône montre et fait : connu une fois l'appli construite.
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    let menu_source: Arc<Mutex<Option<Arc<dyn scriibe_platform::tray_menu::TrayMenuSource>>>> = Arc::new(Mutex::new(None));
    #[cfg(windows)]
    let (host, real_indicator): (_, Arc<dyn Indicator>) = {
        let english = crate::langues::resolve(&settings.ui_language, &scriibe_platform::locale::system_language())
            != scriibe_core::settings::UiLang::FR;
        let tip = if english { scriibe_platform::tray_menu::WINDOWS_IDLE_TIP_EN } else { scriibe_platform::tray_menu::WINDOWS_IDLE_TIP };
        let (host, indicator) = scriibe_platform::windows::tray::TrayHost::create(
            tip,
            config.folder().to_path_buf(),
            log.path().to_path_buf(),
            page_url.clone(),
            menu_source.clone(),
        )?;
        (host, Arc::new(indicator))
    };
    // macOS : l'icône est créée par Tauri sur le fil principal, plus tard ; l'indicateur et elle se partagent `tray_state`.
    #[cfg(target_os = "macos")]
    let (tray_state, real_indicator): (_, Arc<dyn Indicator>) = {
        let english = crate::langues::resolve(&settings.ui_language, &scriibe_platform::locale::system_language())
            != scriibe_core::settings::UiLang::FR;
        let tip = if english {
            "Scriibe — hold Right Option to dictate (+ ⌘: translate)"
        } else {
            "Scriibe — maintiens Option droite pour dicter (+ ⌘ : traduire)"
        };
        let (state, indicator) = crate::mac_tray::indicator(tip);
        (state, Arc::new(indicator))
    };
    // Linux : comme macOS, l'icône (barre du haut, AppIndicator) est créée par Tauri sur le fil principal.
    #[cfg(target_os = "linux")]
    let (tray_state, real_indicator): (_, Arc<dyn Indicator>) = {
        let english = crate::langues::resolve(&settings.ui_language, &scriibe_platform::locale::system_language())
            != scriibe_core::settings::UiLang::FR;
        let tip = if english { "Scriibe — voice dictation" } else { "Scriibe — dictée vocale" };
        let (state, indicator) = crate::mac_tray::indicator(tip);
        (state, Arc::new(indicator))
    };
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let real_indicator: Arc<dyn Indicator> = Arc::new(ConsoleIndicator);

    // L'état de l'indicateur à l'écran suit l'icône : tout ce qui est montré à l'une l'est à l'autre.
    let overlay = Arc::new(OverlayModel::default());
    let real_indicator: Arc<dyn Indicator> = Arc::new(OverlayIndicator { inner: real_indicator, model: overlay.clone() });
    // Tout message de la pastille est consigné au journal.
    let real_indicator: Arc<dyn Indicator> = Arc::new(crate::overlay::LoggedIndicator { inner: real_indicator, log: log.clone() });

    let settings_source = config.clone();
    let history_folder = config.profile_folder().unwrap_or_else(|| config.folder().to_path_buf());
    let history = Arc::new(FileHistory::open(history_folder, move || settings_source.settings()));
    let sinks = TestSinks::new(platform.paster.clone(), history.clone(), real_indicator);
    let choices = Choices {
        paster: Some(Arc::new(SwitchPaster(sinks.clone()))),
        history: Some(Arc::new(SwitchHistory(sinks.clone()))),
        indicator: Arc::new(TeeIndicator(sinks.clone())),
    };
    // L'état des autorisations du système au lancement, avant de brancher la touche et le collage (accueil : « Relancer Scriibe »).
    scriibe_platform::permissions::note_launch();
    let app = Arc::new(build(config, log, platform, choices));
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    if let Ok(mut slot) = menu_source.lock() {
        *slot = Some(Arc::new(crate::tray_source::TraySource {
            config: app.config.clone(),
            history: history.clone(),
            paster: app.platform.paster.clone(),
            version: crate::web::build_id(),
            busy: {
                let app = app.clone();
                Arc::new(move || app.controller.is_recording() || app.controller.is_busy())
            },
            log: Some(app.log.clone()),
        }));
    }

    let (sink, events) = std::sync::mpsc::channel();
    let keys = app.platform.keys.start(sink);
    let keys_error = keys.as_ref().err().cloned();
    if let Some(e) = &keys_error {
        eprintln!("Touche globale indisponible : {e}");
    }
    let controller = app.controller.clone();
    let (whisper, llama) = (app.whisper.clone(), app.llama.clone());
    std::thread::Builder::new()
        .name("scriibe-evenements".into())
        .spawn(move || {
            event_loop(controller, events, move || {
                whisper.release_if_idle();
                llama.release_if_idle();
            })
        })
        .map_err(|e| e.to_string())?;

    let (_context, url) = crate::web::start(app.clone(), history, sinks, overlay.clone(), keys_error)?;
    if let Ok(mut slot) = page_url.lock() {
        *slot = Some(url.clone());
    }
    instance_lock.publish(&url);
    eprintln!("Interface : {url}");
    // macOS et Linux : Tauri prend le fil principal pour de bon (fenêtre, icône, pastille sur Mac) et ne le rend pas avant « Quitter ».
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        app.controller.preload();
        #[cfg(target_os = "macos")]
        eprintln!("Prêt : maintiens Option droite, parle, relâche. Icône dans la barre des menus (menu : ouvrir Scriibe, quitter).");
        #[cfg(target_os = "linux")]
        {
            let key = scriibe_platform::linux::wayland_trigger()
                .map_or_else(|| "Ctrl droit".to_string(), |t| format!("{t} (raccourci de GNOME)"));
            eprintln!("Prêt : maintiens {key}, parle, relâche. Icône dans la barre du haut (menu : ouvrir Scriibe, quitter).");
        }
        let quitting = app.clone();
        let setup = crate::window::MainSetup {
            url: url.clone(),
            show_window: !std::env::args().any(|a| a == "--sans-navigateur" || a == "--navigateur"),
            log: app.log.clone() as Arc<dyn Log>,
            overlay: overlay.clone(),
            config: app.config.clone(),
            started: {
                let (folder, log) = (app.config.folder().to_path_buf(), app.log.clone() as Arc<dyn Log>);
                Box::new(move || announce_started(&folder, &log))
            },
            tray: crate::mac_tray::Shell {
                state: tray_state,
                source: menu_source,
                page_url: page_url.clone(),
                data_folder: app.config.folder().to_path_buf(),
                log_file: app.log.path().to_path_buf(),
                quit: Arc::new(move || {
                    quitting.whisper.stop();
                    quitting.llama.stop();
                    std::process::exit(0);
                }),
            },
        };
        if std::env::args().any(|a| a == "--navigateur") {
            scriibe_platform::open::open(&url);
        }
        if let Err(e) = crate::window::run_main(setup) {
            // Sans la boucle de Tauri il n'y a ni fenêtre ni icône : l'interface reste atteignable dans le navigateur.
            app.log.write(&format!("fenêtre: impossible ({e}) : ouverture dans le navigateur"));
            scriibe_platform::open::open(&url);
            loop {
                std::thread::park();
            }
        }
        drop(keys);
        Ok(())
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        if !std::env::args().any(|a| a == "--sans-navigateur") {
            open_interface(&url, &app, &overlay);
        } else {
            // Démarrage discret : pas de fenêtre tout de suite, mais « Ouvrir Scriibe » (menu de l'icône) doit l'ouvrir dans sa propre
            // fenêtre, comme sur Mac et Linux, pas dans le navigateur (essai Windows C7 : le repli par `start` ne montrait rien).
            #[cfg(windows)]
            lazy_window(&url, &app, &overlay);
        }
        app.controller.preload();
        if cfg!(windows) {
            eprintln!("Prêt : maintiens Ctrl droit, parle, relâche. Icône dans la zone de notification (menu : ouvrir Scriibe, quitter).");
        } else {
            eprintln!("Prêt : maintiens Ctrl droit, parle, relâche. Pas d'icône sur ce système pour l'instant : l'interface s'ouvre dans le navigateur (adresse ci-dessus).");
        }

        // Windows : le serveur, les réglages, l'icône, le crochet et la fenêtre sont en place (la fenêtre s'ouvre à la première demande si
        // le démarrage est discret) ; Linux sans icône : l'interface est dans le navigateur.
        #[cfg(any(windows, not(any(target_os = "macos", target_os = "linux"))))]
        announce_started(app.config.folder(), &(app.log.clone() as Arc<dyn Log>));
        #[cfg(windows)]
        {
            host.run();
            app.whisper.stop();
            app.llama.stop();
            drop(keys);
            Ok(())
        }
        #[cfg(not(windows))]
        loop {
            std::thread::park();
        }
    }
}

/// Windows, démarrage discret : la fenêtre se crée à la première demande d'ouverture (menu de l'icône), puis se remontre aux suivantes.
#[cfg(windows)]
fn lazy_window(url: &str, app: &app::App, overlay: &Arc<OverlayModel>) {
    let (url, log, config, overlay) = (url.to_string(), app.log.clone() as Arc<dyn Log>, app.config.clone(), overlay.clone());
    let started = std::sync::atomic::AtomicBool::new(false);
    scriibe_platform::open::set_window_opener(move |target| {
        if !started.swap(true, std::sync::atomic::Ordering::SeqCst) {
            match crate::window::start(url.clone(), log.clone()) {
                Ok(()) => crate::window::start_overlay(url.clone(), overlay.clone(), config.clone(), log.clone()),
                Err(e) => {
                    log.write(&format!("fenêtre: impossible ({e})"));
                    started.store(false, std::sync::atomic::Ordering::SeqCst);
                    return false;
                }
            }
        }
        crate::window::show_url(target)
    });
}

/// Ouvre l'interface : dans la fenêtre de Scriibe (Windows) ou, si elle ne peut pas s'ouvrir ou sur demande (`--navigateur`), dans le
/// navigateur. (macOS : voir `window::run_main`.)
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn open_interface(url: &str, app: &app::App, overlay: &Arc<OverlayModel>) {
    #[cfg(windows)]
    if !std::env::args().any(|a| a == "--navigateur") {
        match crate::window::start(url.to_string(), app.log.clone() as Arc<dyn Log>) {
            Ok(()) => {
                crate::window::start_overlay(url.to_string(), overlay.clone(), app.config.clone(), app.log.clone() as Arc<dyn Log>);
                return;
            }
            Err(e) => app.log.write(&format!("fenêtre: impossible ({e}) : ouverture dans le navigateur")),
        }
    }
    let _ = (app, overlay);
    scriibe_platform::open::open(url);
}

/// Les événements du clavier, une à deux fois par seconde de quoi surveiller le micro, et toutes les 30 s de quoi libérer les moteurs.
fn event_loop(
    controller: scriibe_pipeline::Controller,
    events: std::sync::mpsc::Receiver<scriibe_platform::keys::KeyEvent>,
    mut release_idle: impl FnMut(),
) {
    let mut last_release = std::time::Instant::now();
    loop {
        match events.recv_timeout(Duration::from_millis(100)) {
            Ok(event) => controller.handle_key(event),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
        }
        controller.tick();
        if last_release.elapsed() >= Duration::from_secs(30) {
            last_release = std::time::Instant::now();
            release_idle();
        }
    }
}

pub fn microphone(seconds: f64) -> Result<(), String> {
    let platform = scriibe_platform::system();
    let microphones = platform.recorder.microphones();
    if microphones.is_empty() {
        println!("Aucun micro détecté par le système.");
    }
    for m in &microphones {
        println!("  micro : {}", m.label());
    }
    let info = platform.recorder.start("")?;
    println!("Enregistrement de {seconds:.0} s sur : {} — parle maintenant…", info.description);
    std::thread::sleep(Duration::from_secs_f64(seconds.max(0.5)));
    let recording = platform.recorder.stop();
    let verdict = match MicLevel::assess(recording.level) {
        MicLevel::Silent => "muet : rien n'est capté (mauvais micro choisi ? micro coupé ? autorisation du système ?)",
        MicLevel::Weak => "faible : rapproche-toi du micro ou monte le volume d'entrée",
        MicLevel::Ok => "correct",
    };
    println!("Durée {:.1} s — niveau {:.3} ({verdict})", recording.duration, recording.level);
    let path = scriibe_platform::storage::data_folder().join("essai-micro.wav");
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&path, &recording.wav).map_err(|e| format!("impossible d'écrire {} ({e})", path.display()))?;
    println!("Prise gardée dans {} (réécoute-la, ou lance : scriibe essai)", path.display());
    Ok(())
}

/// Banc de la mise au propre : pour chaque dictée du fichier (liste de textes JSON), les messages exacts que Scriibe enverrait au modèle
/// en mode Simple (cran Léger). Rien n'est envoyé nulle part ; le banc (`tools/banc_mise_au_propre.py`) les rejoue sur un serveur local.
pub fn cleanup_messages(args: &[String]) -> Result<(), String> {
    let texts_path = args.first().ok_or("usage : messages-mise-au-propre <dictees.json> [dictionnaire.json]")?;
    let read = |path: &str| std::fs::read_to_string(path).map_err(|e| format!("impossible de lire {path} ({e})"));
    let texts: Vec<String> =
        serde_json::from_str(&read(texts_path)?).map_err(|e| format!("{texts_path} : liste de textes attendue ({e})"))?;
    let vocabulary: Vec<String> = match args.get(1) {
        Some(path) => {
            let value: serde_json::Value = serde_json::from_str(&read(path)?).map_err(|e| format!("{path} illisible ({e})"))?;
            value["words"].as_array().map(|a| a.iter().filter_map(|w| w.as_str().map(String::from)).collect()).unwrap_or_default()
        }
        None => Vec::new(),
    };
    let profile = scriibe_core::modes::RewriteMode::Simple.profile();
    let out: Vec<Vec<serde_json::Value>> = texts
        .iter()
        .map(|t| {
            scriibe_core::cleaner::messages(t, &vocabulary, &profile)
                .iter()
                .map(|m| serde_json::json!({"role": m.role, "content": m.content}))
                .collect()
        })
        .collect();
    println!("{}", serde_json::to_string(&out).map_err(|e| e.to_string())?);
    Ok(())
}

/// Banc de « Reformuler » (C2, tâche 4) : pour chaque texte du fichier (liste de textes JSON), les messages exacts que Scriibe enverrait au
/// modèle (`rewrite::messages` avec la consigne fixe de la langue, `fr` par défaut). Rien n'est envoyé nulle part.
pub fn rephrase_messages(args: &[String]) -> Result<(), String> {
    let path = args.first().ok_or("usage : messages-reformuler <textes.json> [langue]")?;
    let raw = std::fs::read_to_string(path).map_err(|e| format!("impossible de lire {path} ({e})"))?;
    let texts: Vec<String> = serde_json::from_str(&raw).map_err(|e| format!("{path} : liste de textes attendue ({e})"))?;
    let lang = bench_lang(args.get(1))?;
    let instruction = scriibe_core::rewrite::simple_instruction(lang);
    let out: Vec<Vec<serde_json::Value>> = texts
        .iter()
        .map(|t| {
            scriibe_core::rewrite::messages(t, instruction)
                .iter()
                .map(|m| serde_json::json!({"role": m.role, "content": m.content}))
                .collect()
        })
        .collect();
    println!("{}", serde_json::to_string(&out).map_err(|e| e.to_string())?);
    Ok(())
}

/// Banc de « Reformuler » : passe les réponses du modèle par la même chaîne que `Cleaner::rephrase_selection` (nettoyage, garde-fou de la
/// reformulation, garde-fou du registre) sur des paires `[texte, réponse du modèle]` ; écrit pour chacune `{"sortie", "verdict"}` avec
/// `accepte`, `inchange`, `ecarte : <raison>` ou `registre : <classes>`.
pub fn rephrase_check(args: &[String]) -> Result<(), String> {
    use scriibe_core::rewrite::Verdict;
    let path = args.first().ok_or("usage : controler-reformulation <paires.json> [langue]")?;
    let raw = std::fs::read_to_string(path).map_err(|e| format!("impossible de lire {path} ({e})"))?;
    let pairs: Vec<(String, String)> = serde_json::from_str(&raw).map_err(|e| format!("{path} : liste de paires attendue ({e})"))?;
    let lang = bench_lang(args.get(1))?;
    let instruction = scriibe_core::rewrite::simple_instruction(lang);
    let out: Vec<serde_json::Value> = pairs
        .iter()
        .map(|(text, answer)| {
            let cleaned = scriibe_core::rewrite::clean_output(text, answer);
            let verdict = match scriibe_core::rewrite::accepts_rewrite(text, instruction, &cleaned) {
                Verdict::Unchanged => "inchange".to_string(),
                Verdict::Rejected(why) => format!("ecarte : {why}"),
                Verdict::Accepted => match scriibe_core::register::same_register(lang, text, &cleaned) {
                    Ok(()) => "accepte".to_string(),
                    Err(change) => format!("registre : {change}"),
                },
            };
            serde_json::json!({"sortie": cleaned, "verdict": verdict})
        })
        .collect();
    println!("{}", serde_json::to_string(&out).map_err(|e| e.to_string())?);
    Ok(())
}

fn bench_lang(code: Option<&String>) -> Result<scriibe_core::commands::Lang, String> {
    match code {
        None => Ok(scriibe_core::commands::Lang::FR),
        Some(code) => scriibe_core::commands::Lang::from_code(code).ok_or_else(|| format!("langue inconnue : « {code} »")),
    }
}

/// Banc : passe le contrôle mot à mot sur des paires `[dictée, sortie du modèle]` (fichier JSON) et écrit les sorties contrôlées.
pub fn word_guard_batch(args: &[String]) -> Result<(), String> {
    let read = |path: &str| std::fs::read_to_string(path).map_err(|e| format!("impossible de lire {path} ({e})"));
    let path = args.first().ok_or("usage : controler-mot-a-mot <paires.json> [dictionnaire.json]")?;
    let pairs: Vec<(String, String)> =
        serde_json::from_str(&read(path)?).map_err(|e| format!("{path} : liste de paires attendue ({e})"))?;
    let vocabulary: Vec<String> = match args.get(1) {
        Some(p) => serde_json::from_str::<serde_json::Value>(&read(p)?).map_err(|e| e.to_string())?["words"]
            .as_array()
            .map(|a| a.iter().filter_map(|w| w.as_str().map(String::from)).collect())
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let out: Vec<String> = pairs.iter().map(|(d, o)| scriibe_core::word_guard::restore_dictated_words(d, o, &vocabulary)).collect();
    println!("{}", serde_json::to_string(&out).map_err(|e| e.to_string())?);
    Ok(())
}

pub fn trial(args: &[String]) -> Result<(), String> {
    let translate = args.iter().any(|a| a == "--traduire");
    let file: PathBuf = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .unwrap_or_else(|| scriibe_platform::storage::data_folder().join("essai-micro.wav"));
    let bytes = std::fs::read(&file).map_err(|e| format!("impossible de lire {} ({e})", file.display()))?;
    let recording = scriibe_platform::audio::read_wav(&bytes)?;
    println!("Fichier {} — {:.1} s, niveau {:.3}", file.display(), recording.duration, recording.level);
    let (config, log) = setup_readonly(true)?;
    let app = build(
        config,
        log,
        scriibe_platform::system(),
        Choices { paster: Some(Arc::new(ConsolePaster)), history: Some(Arc::new(NoHistory)), indicator: Arc::new(ConsoleIndicator) },
    );
    let settings = app.config.settings();
    println!("{}", describe_engines(&settings));
    // La première dictée charge les modèles : les temps suivants sont ceux d'un usage normal. On passe donc deux fois.
    for pass in 1..=2 {
        println!("\n=== passage {pass}{} ===", if pass == 1 { " (chargement des modèles compris)" } else { " (modèles chargés)" });
        app.controller.process_recording(
            recording.clone(),
            scriibe_pipeline::Intent::dictation_or_translation(translate, &settings),
            "fichier",
        );
    }
    app.whisper.stop();
    app.llama.stop();
    println!("\nLe détail des temps est dans {}", app.log.path().display());
    Ok(())
}

/// `scriibe desinstaller [--liste] [--garder-les-modeles]` : la liste exacte de ce qui partirait ; sans `--liste`, demande « oui » puis lance
/// l'assistant (tout se fait après la sortie de ce programme). Pas de sauvegarde ici : elle passe par la fenêtre.
pub fn uninstall(args: &[String]) -> Result<(), String> {
    use scriibe_platform::uninstall::{self, human_size, Kind};
    let list_only = args.iter().any(|a| a == "--liste");
    let keep_models = args.iter().any(|a| a == "--garder-les-modeles");
    if let Some(unknown) = args.iter().find(|a| !matches!(a.as_str(), "--liste" | "--garder-les-modeles")) {
        return Err(format!("option inconnue : « {unknown} » (usage : scriibe desinstaller [--liste] [--garder-les-modeles])"));
    }
    let folder = scriibe_platform::storage::data_folder();
    let settings = scriibe_platform::storage::FileConfig::new(folder.clone()).settings();
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let env = uninstall::Env::real(exe, keep_models);
    let external = uninstall::external_paths(&settings);
    let startup = scriibe_platform::autostart::status();
    let plan = uninstall::build_plan(&env, &external, startup.enabled || startup.disabled_by_system);
    if let Some(reason) = &plan.blocked {
        return Err(reason.clone());
    }
    println!("Ce qui part à la Corbeille ({}) :", human_size(plan.trash_size()));
    for item in plan.items.iter().filter(|i| i.kind != Kind::TempSound) {
        let what = match item.kind {
            Kind::Data => "données",
            Kind::Engines => "moteurs",
            Kind::Cache => "cache de la fenêtre",
            Kind::Launcher => "lanceur",
            Kind::Leftover => "reste de mise à jour",
            Kind::Program => "programme",
            Kind::TempSound => "",
        };
        let link = if item.link { " [lien : sa cible reste en place]" } else { "" };
        println!("  • {what} : {} ({}){link}", item.path.display(), human_size(item.size));
    }
    let sounds: Vec<_> = plan.items.iter().filter(|i| i.kind == Kind::TempSound).collect();
    if !sounds.is_empty() {
        println!(
            "  • {} son(s) temporaire(s) « scriibe-son-*.wav » du dossier temporaire ({}, effacés directement)",
            sounds.len(),
            human_size(sounds.iter().map(|i| i.size).sum())
        );
    }
    if plan.startup {
        println!("  • entrée de démarrage (retirée)");
    }
    match env.os {
        uninstall::Os::Mac => println!("Clés d'API : effacées du trousseau (deepgram, openrouter, ancien github), jamais affichées."),
        uninstall::Os::Windows => println!("Clés d'API : effacées du Gestionnaire d'identifiants (deepgram, openrouter, ancien github), jamais affichées."),
        uninstall::Os::Linux => println!("Clés d'API : effacées du trousseau du bureau (deepgram, openrouter, ancien github), jamais affichées ; retire DEEPGRAM_API_KEY et OPENROUTER_API_KEY de ton profil de shell si tu les y as mises."),
    }
    for (kind, path, _) in &plan.kept {
        println!("Reste en place : {} ({kind})", path.display());
    }
    for warning in &plan.warnings {
        println!("Attention : {warning}");
    }
    if list_only {
        println!("(--liste : rien n'a été touché.)");
        return Ok(());
    }
    if let Some(problem) = uninstall::capacity_problem(&plan) {
        return Err(problem);
    }
    if plan.items.is_empty() {
        return Err("rien à désinstaller".into());
    }
    println!(
        "\nAttention : cette commande ne propose pas de sauvegarde (elle passe par le bouton « Désinstaller Scriibe » de la fenêtre)."
    );
    let lock = match instance::acquire(&folder) {
        Instance::First(lock) => lock,
        Instance::Running => return Err("Scriibe tourne : quitte-la d'abord (icône → Quitter), puis recommence.".into()),
    };
    println!("Tape « oui » pour désinstaller (tout part à la Corbeille, récupérable tant qu'elle n'est pas vidée) :");
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
    if answer.trim() != "oui" {
        return Err("abandon : rien n'a été supprimé.".into());
    }
    let job = uninstall::Job {
        exe: env.exe.clone(),
        keep_models,
        pid: std::process::id(),
        external_models: external.to_vec(),
        startup_present: plan.startup,
    };
    scriibe_platform::storage::set_frozen(true);
    uninstall::start_helper(&job)?;
    println!("L'assistant termine après la fin de cette commande ; un message dira ce qui est parti.");
    drop(lock);
    Ok(())
}

pub fn key(kind: Option<&str>) -> Result<(), String> {
    let kind = match kind {
        Some("deepgram") => KeyKind::Deepgram,
        Some("openrouter") => KeyKind::OpenRouter,
        Some("unsloth") => KeyKind::Unsloth,
        _ => return Err("usage : scriibe cle deepgram|openrouter|unsloth (puis colle la clé et valide)".into()),
    };
    if !cfg!(any(windows, target_os = "macos", target_os = "linux")) {
        return Err(format!(
            "pas encore pris en charge ici : définis la variable d'environnement {}",
            scriibe_platform::secrets::env_name(kind)
        ));
    }
    eprintln!("Colle la clé puis valide (elle s'affiche pendant la saisie, efface la fenêtre ensuite) :");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).map_err(|e| e.to_string())?;
    let store = scriibe_platform::save_secret(kind, &line)?;
    eprintln!("Clé enregistrée dans le {store} (Scriibe/{}).", scriibe_platform::secrets::account_name(kind));
    Ok(())
}

pub fn check() -> Result<(), String> {
    let (config, log) = setup_readonly(false)?;
    let platform = scriibe_platform::system();
    let settings = config.settings();
    let fs = RealFs;
    let folder = config.folder().to_path_buf();
    let models = models_folder(&folder);
    let mark = |ok: bool| if ok { "✔" } else { "✘" };

    println!("Données        : {}", folder.display());
    println!("Réglages       : {}", config.settings_path().display());
    println!("Modèles        : {} (dépose ici les fichiers ggml-*.bin et *.gguf)", models.display());
    println!("Journal        : {}", log.path().display());
    if let Some(engines) = scriibe_engines::engines_folder() {
        println!(
            "Moteurs        : {} (sous-dossiers whisper\\ et llama\\ : le programme et ses DLL ; script : tools/windows/installer-moteurs.ps1)",
            engines.display()
        );
    }
    println!("{}\n", describe_engines(&settings));

    let path_var = std::env::var_os("PATH");
    let system_first = settings.use_system_engines;
    let whisper_launcher = scriibe_engines::whisper::WhisperLauncher::searched(
        Arc::new(RealFs),
        scriibe_engines::whisper::PORT,
        path_var.as_deref(),
        system_first,
    );
    let llama_launcher = llama::LlamaLauncher::searched(Arc::new(RealFs), llama::PORT, None, path_var.as_deref(), system_first);

    let wants_whisper = settings.transcription_engine.caps().local;
    let whisper_binary = whisper_launcher.binary();
    println!(
        "{} whisper-server : {}",
        mark(whisper_binary.is_some()),
        whisper_binary.map_or_else(
            || format!("introuvable — {}", scriibe_core::menus::resolve_fr(scriibe_engines::whisper::install_hint())),
            |p| p.display().to_string()
        )
    );
    let library = app::model_library_once(&folder, &settings.extra_models_folder);
    let extra = library.extra();
    if let Some(chosen) = library.chosen_folder() {
        let found = extra.models.len();
        let state = extra.status.message().map_or_else(|| format!("{found} modèle(s)"), str::to_string);
        println!("Dossier choisi : {} (lecture seule) — {state}", chosen.display());
    }
    let whisper_models =
        if settings.whisper_model_path.is_empty() { library.whisper_models() } else { vec![settings.whisper_model_path.clone()] };
    println!(
        "{} modèle Whisper : {}",
        mark(!whisper_models.is_empty()),
        whisper_models.first().cloned().unwrap_or_else(|| "aucun (ggml-small.bin, ggml-large-v3-turbo.bin…)".into())
    );

    let wants_llama = settings.cleanup_engine == CleanupEngine::LlamaCpp;
    let llama_binary = llama_launcher.binary();
    println!(
        "{} llama-server   : {}",
        mark(llama_binary.is_some()),
        llama_binary.map_or_else(
            || format!("introuvable — {}", scriibe_core::menus::resolve_fr(llama::install_hint())),
            |p| p.display().to_string()
        )
    );
    let llama_models = if settings.llama_cpp_model.is_empty() { library.llama_models() } else { vec![settings.llama_cpp_model.clone()] };
    println!("{} modèle GGUF    : {}", mark(!llama_models.is_empty()), llama_models.first().cloned().unwrap_or_else(|| "aucun".into()));
    if let Some(first) = llama_models.first() {
        println!(
            "    assistant MTP : {}",
            llama::assistant(&fs, first).unwrap_or_else(|| "aucun (le modèle tourne sans décodage spéculatif)".into())
        );
    }

    for (kind, name) in [(KeyKind::Deepgram, "Deepgram"), (KeyKind::OpenRouter, "OpenRouter"), (KeyKind::Unsloth, "Unsloth Desktop")] {
        let present = platform.secrets.get(kind).is_some();
        println!(
            "{} clé {name} : {}",
            mark(present),
            if present { "présente" } else { "absente (inutile si tout tourne sur cet ordinateur)" }
        );
    }

    let microphones = platform.recorder.microphones();
    println!("{} micros : {}", mark(!microphones.is_empty()), microphones.iter().map(|m| m.label()).collect::<Vec<_>>().join(" | "));

    let mut missing = Vec::new();
    if wants_whisper && (whisper_launcher.binary().is_none() || whisper_models.is_empty()) {
        missing.push("Whisper (programme ou modèle)");
    }
    if wants_llama && (llama_launcher.binary().is_none() || llama_models.is_empty()) {
        missing.push("llama.cpp (programme ou modèle)");
    }
    if missing.is_empty() {
        println!("\nTout ce que les réglages demandent est là.");
    } else {
        println!(
            "\nIl manque : {}. Les réglages sont dans le fichier ci-dessus (transcriptionEngine, cleanupEngine…).",
            missing.join(", ")
        );
    }
    log.write("verifier: exécuté");
    Ok(())
}

/// `langue verifier <dossier>` : vérifie le dossier d'un pack comme le lancement le ferait (le nom du dossier est le code de la langue) ;
/// échec (code de sortie non nul) s'il y a un point bloquant. `langue liste` : ce que le lancement verrait dans le dossier de données.
pub fn language(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("verifier") => {
            let folder =
                args.get(1).ok_or("usage : scriibe langue verifier <dossier du pack> (le nom du dossier est le code de la langue)")?;
            let report = scriibe_core::packs::check_folder(std::path::Path::new(folder));
            print!("{}", crate::langues::render_report(&report));
            if report.accepted() {
                Ok(())
            } else {
                Err("pack écarté : corrige les points bloquants puis recommence".to_string())
            }
        }
        Some("liste") => {
            print!("{}", crate::langues::render_list());
            Ok(())
        }
        _ => Err("usage : scriibe langue verifier <dossier du pack> | scriibe langue liste".to_string()),
    }
}
