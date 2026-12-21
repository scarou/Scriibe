//! La fenêtre de Scriibe (Windows, macOS) : Tauri 2 (WebView2, WKWebView) affiche l'interface que sert le serveur local. Fermer la fenêtre
//! ne quitte pas Scriibe (la dictée reste active, l'icône la rouvre) ; « Quitter » est dans l'interface et le menu de l'icône.
//!
//! Windows : la boucle de Tauri tourne dans son propre fil (`any_thread`) ; le fil principal garde la boucle de messages de l'icône et du
//! crochet clavier. Si WebView2 manque ou refuse de démarrer, l'appelant retombe sur le navigateur.
//!
//! macOS : Tauri (comme AppKit) exige le fil principal ; il le garde donc (`run_main`) et porte aussi l'icône de la barre des menus
//! (`mac_tray`). L'appli est « accessoire » : pas d'icône dans le Dock, comme Scribe.
//!
//! Linux : comme macOS (`run_main`, fil principal, icône par `mac_tray`, qui passe par AppIndicator). Sous Wayland, une appli ne peut ni
//! placer une fenêtre ni la garder devant : les fenêtres passent donc par XWayland (`GDK_BACKEND=x11` le temps d'ouvrir GTK), où la
//! pastille se pose et reste devant comme ailleurs.

use crate::overlay::OverlayModel;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use crate::overlay::{origin_x, BOTTOM_GAP, WINDOW_SIZE};
use scriibe_engines::runtime::Log;
use scriibe_platform::storage::FileConfig;
#[cfg(windows)]
use std::panic::AssertUnwindSafe;
#[cfg(windows)]
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard};
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use std::time::Duration;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use tauri::PhysicalPosition;
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "main";
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const OVERLAY_LABEL: &str = "overlay";
/// Marge de la pastille dans sa fenêtre normale (`.stage` de `OverlayView.svelte`).
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const STAGE_PADDING: f64 = 12.0;

static HANDLE: Mutex<Option<AppHandle>> = Mutex::new(None);

fn handle() -> MutexGuard<'static, Option<AppHandle>> {
    HANDLE.lock().unwrap_or_else(|p| p.into_inner())
}

/// Montre la fenêtre (la crée si elle a été fermée) sur cette adresse.
fn show(app: &AppHandle, url: &str) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        // Wayland : une appli ne peut ni sortir sa fenêtre de la barre des tâches ni la passer devant ; cachée puis remontrée,
        // la fenêtre revient comme une nouvelle, devant.
        #[cfg(target_os = "linux")]
        let _ = window.hide();
        let _ = window.show();
        return window.set_focus().map_err(|e| e.to_string());
    }
    let url: Url = url.parse().map_err(|e| format!("adresse illisible ({e})"))?;
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title("Scriibe")
        .inner_size(1040.0, 760.0)
        .min_inner_size(640.0, 480.0)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Montre la fenêtre déjà créée par [`start`] sur cette adresse. Faux si elle n'existe pas encore.
#[cfg(windows)]
pub fn show_url(target: &str) -> bool {
    handle().as_ref().is_some_and(|app| show(app, target).is_ok())
}

/// Ouvre la fenêtre et rend la main quand elle est affichée (20 s au plus). Les ouvertures suivantes de l'adresse locale (menu de
/// l'icône) passent par elle.
#[cfg(windows)]
pub fn start(url: String, log: Arc<dyn Log>) -> Result<(), String> {
    let (ready, waiting) = mpsc::channel::<Result<(), String>>();
    let thread_log = log.clone();
    std::thread::Builder::new()
        .name("scriibe-fenetre".into())
        .spawn(move || {
            let failed = ready.clone();
            let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| run(url, ready)));
            match outcome {
                Ok(Ok(())) => thread_log.write("fenêtre: fermée définitivement"),
                Ok(Err(e)) => {
                    let _ = failed.send(Err(e));
                }
                Err(_) => {
                    let _ = failed.send(Err("la fenêtre a planté (WebView2 absent ?)".into()));
                }
            }
        })
        .map_err(|e| e.to_string())?;
    match waiting.recv_timeout(Duration::from_secs(20)) {
        Ok(Ok(())) => {
            log.write("fenêtre: Tauri (WebView2) ouverte");
            scriibe_platform::open::set_window_opener(move |target| match handle().as_ref() {
                Some(app) => show(app, target).is_ok(),
                None => false,
            });
            Ok(())
        }
        Ok(Err(e)) => Err(e),
        Err(_) => Err("la fenêtre ne s'est pas ouverte en 20 s".into()),
    }
}

#[cfg(windows)]
fn run(url: String, ready: mpsc::Sender<Result<(), String>>) -> Result<(), String> {
    let app = tauri::Builder::default()
        .any_thread()
        .setup(move |app| {
            show(app.handle(), &url)?;
            *handle() = Some(app.handle().clone());
            let _ = ready.send(Ok(()));
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|e| e.to_string())?;
    app.run(|_, event| {
        // Fermer la dernière fenêtre ne quitte pas Scriibe.
        if let RunEvent::ExitRequested { api, code: None, .. } = event {
            api.prevent_exit();
        }
    });
    Ok(())
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
/// La fenêtre de la pastille : sans cadre, transparente, toujours devant, jamais activée (le texte doit se coller dans l'appli qui a le focus)
/// et insensible à la souris. Elle charge la même interface avec « #overlay ».
fn build_overlay(app: &AppHandle, url: &str) -> Result<tauri::WebviewWindow, String> {
    let url: Url = format!("{url}#overlay").parse().map_err(|e| format!("adresse illisible ({e})"))?;
    let window = WebviewWindowBuilder::new(app, OVERLAY_LABEL, WebviewUrl::External(url))
        .title("Scriibe — indicateur")
        .inner_size(WINDOW_SIZE.0, WINDOW_SIZE.1)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;
    // Linux : impossible avant le premier affichage (GTK n'a pas encore de fenêtre, tao s'arrête net) ; fait par `reveal`.
    #[cfg(not(target_os = "linux"))]
    let _ = window.set_ignore_cursor_events(true);
    Ok(window)
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
/// Pose la fenêtre en bas de la zone de travail de l'écran où se trouve la souris, selon la position choisie.
/// `shape` : la capsule d'erreur mesurée (px logiques) : la fenêtre s'y réduit, au même endroit à l'écran qu'une pastille ordinaire (12 px
/// de marge autour d'elle dans la fenêtre normale) ; sans elle, la fenêtre normale.
fn place_overlay(
    app: &AppHandle,
    window: &tauri::WebviewWindow,
    position: scriibe_core::settings::CapturePosition,
    shape: Option<(f64, f64)>,
) {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let area = monitor.map(|m| {
        let (a, scale) = (m.work_area(), m.scale_factor());
        WorkArea {
            x: f64::from(a.position.x),
            y: f64::from(a.position.y),
            width: f64::from(a.size.width),
            height: f64::from(a.size.height),
            scale,
        }
    });
    let placement = overlay_placement(area, position, shape);
    // La position d'abord : la fenêtre passe sur le nouvel écran avant d'être dimensionnée, avec ses définitions et non celles de l'ancien
    // (deux écrans de définitions différentes). Sans écran trouvé, la taille normale est remise : la fenêtre ne reste pas réduite.
    if let Some((x, y)) = placement.position {
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
    let _ = window.set_size(tauri::LogicalSize::new(placement.size.0, placement.size.1));
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
/// Zone de travail d'un écran (px physiques) et son échelle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct WorkArea {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    scale: f64,
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
/// Taille (logique) et position (physique) de la fenêtre ; `position` est `None` quand aucun écran n'est trouvé (la taille est alors la normale).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    size: (f64, f64),
    position: Option<(i32, i32)>,
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn overlay_placement(area: Option<WorkArea>, position: scriibe_core::settings::CapturePosition, shape: Option<(f64, f64)>) -> Placement {
    let Some(WorkArea { x: area_x, y: area_y, width: area_width, height: area_height, scale }) = area else {
        return Placement { size: WINDOW_SIZE, position: None };
    };
    let (x, y) = match shape {
        None => {
            let (width, height) = (WINDOW_SIZE.0 * scale, WINDOW_SIZE.1 * scale);
            (origin_x(position, area_x, area_width, width), area_y + area_height - BOTTOM_GAP * scale - height)
        }
        Some((w, h)) => {
            let (width, height, pad) = (w * scale, h * scale, STAGE_PADDING * scale);
            (origin_x(position, area_x + pad, area_width - 2.0 * pad, width), area_y + area_height - BOTTOM_GAP * scale - pad - height)
        }
    };
    Placement { size: shape.unwrap_or(WINDOW_SIZE), position: Some((x.round() as i32, y.round() as i32)) }
}

#[cfg(all(test, any(windows, target_os = "macos", target_os = "linux")))]
mod tests {
    use super::*;
    use scriibe_core::settings::CapturePosition;

    fn area(x: f64, scale: f64) -> WorkArea {
        WorkArea { x, y: 0.0, width: 1920.0 * scale, height: 1000.0 * scale, scale }
    }

    #[test]
    fn m5_no_monitor_found_puts_the_normal_size_back_and_places_nothing() {
        for shape in [None, Some((200.0, 41.0))] {
            let p = overlay_placement(None, CapturePosition::Center, shape);
            assert_eq!(p, Placement { size: WINDOW_SIZE, position: None });
        }
    }

    #[test]
    fn m5_the_reduced_window_keeps_the_capsule_where_an_ordinary_pill_sits() {
        let a = area(0.0, 2.0);
        let normal = overlay_placement(Some(a), CapturePosition::Left, None);
        let reduced = overlay_placement(Some(a), CapturePosition::Left, Some((200.0, 41.0)));
        assert_eq!(normal.size, WINDOW_SIZE);
        assert_eq!(reduced.size, (200.0, 41.0));
        let ((nx, ny), (rx, ry)) = (normal.position.unwrap(), reduced.position.unwrap());
        let pad = (STAGE_PADDING * 2.0) as i32;
        assert_eq!(rx, nx + pad, "à gauche : décalée de la marge");
        assert_eq!(ry + (41.0 * 2.0) as i32 + pad, ny + (WINDOW_SIZE.1 * 2.0) as i32, "le bas de la capsule reste à sa place");
    }

    #[test]
    fn m5_two_screens_of_different_scales_each_give_their_own_physical_geometry() {
        let (small, large) = (area(0.0, 1.0), area(1920.0, 2.0));
        let a = overlay_placement(Some(small), CapturePosition::Left, Some((200.0, 41.0)));
        let b = overlay_placement(Some(large), CapturePosition::Left, Some((200.0, 41.0)));
        assert_eq!(a.size, b.size, "la taille est logique : la même sur les deux écrans");
        assert!(b.position.unwrap().0 >= 1920, "la position est sur l'écran de droite");
        assert_ne!(a.position.unwrap().1, b.position.unwrap().1);
    }
}

/// Montre la pastille sans l'activer : `show()` prendrait le focus quand Scriibe est au premier plan, et la fenêtre perdrait la touche tenue
/// (Windows) ou le texte ne se collerait plus dans l'appli où la personne écrit (macOS).
#[cfg(windows)]
fn reveal(_: &AppHandle, window: &tauri::WebviewWindow, _clickable: bool) {
    match window.hwnd() {
        Ok(hwnd) => scriibe_platform::windows::show_without_activating(hwnd.0 as isize),
        Err(_) => {
            let _ = window.show();
        }
    }
}

/// Linux (X11 ou XWayland) : la pastille refuse le focus (`focusable(false)`), un simple `show()` ne l'active donc pas.
#[cfg(target_os = "linux")]
fn reveal(_: &AppHandle, window: &tauri::WebviewWindow, clickable: bool) {
    let _ = window.show();
    let _ = window.set_ignore_cursor_events(!clickable);
}

#[cfg(target_os = "macos")]
fn reveal(app: &AppHandle, window: &tauri::WebviewWindow, _clickable: bool) {
    // Les fenêtres d'AppKit ne se touchent que depuis le fil principal.
    let window = window.clone();
    let _ = app.run_on_main_thread(move || match window.ns_window() {
        Ok(ns_window) => scriibe_platform::macos::order_front_without_activating(ns_window),
        Err(_) => {
            let _ = window.show();
        }
    });
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
/// Surveille l'état de la pastille : la montre et la cache avec l'état de la dictée quand le réglage « Afficher la pastille » est coché.
/// La fenêtre est créée (cachée) au premier besoin, puis réutilisée.
pub fn start_overlay(url: String, model: Arc<OverlayModel>, config: Arc<FileConfig>, log: Arc<dyn Log>) {
    let _ = std::thread::Builder::new().name("scriibe-pastille".into()).spawn(move || {
        let mut shown = false;
        let mut shown_shape: Option<(f64, f64)> = None;
        let mut failed = false;
        loop {
            std::thread::sleep(Duration::from_millis(40));
            let settings = config.settings();
            let snapshot = model.snapshot();
            // Pastille décochée : une erreur qui reste affichée ne doit pas surgir plus tard, si le réglage est recoché.
            if !settings.overlay_enabled && snapshot.failure.is_some() {
                model.dismiss();
            }
            let want = settings.overlay_enabled && snapshot.visible();
            // La fenêtre n'est cliquable que réduite à la capsule mesurée d'une erreur ou d'un message qui cite une carte.
            let shape = if want && (snapshot.failure.is_some() || snapshot.target().is_some()) { snapshot.shape } else { None };
            if failed || (want == shown && shape == shown_shape) {
                continue;
            }
            let Some(app) = handle().clone() else { continue };
            let window = match app.get_webview_window(OVERLAY_LABEL) {
                Some(window) => window,
                None if want => match build_overlay(&app, &url) {
                    Ok(window) => {
                        log.write("pastille: fenêtre créée");
                        window
                    }
                    Err(e) => {
                        log.write(&format!("pastille: impossible ({e})"));
                        failed = true;
                        continue;
                    }
                },
                None => {
                    shown = false;
                    continue;
                }
            };
            if want {
                place_overlay(&app, &window, settings.capture_position, shape);
                // Linux : `reveal` s'en charge (impossible avant le premier affichage).
                #[cfg(not(target_os = "linux"))]
                let _ = window.set_ignore_cursor_events(shape.is_none());
                reveal(&app, &window, shape.is_some());
            } else {
                let _ = window.set_ignore_cursor_events(true);
                let _ = window.hide();
            }
            shown = want;
            shown_shape = shape;
        }
    });
}

/// macOS : ouvre la fenêtre, l'icône de la barre des menus et la pastille, puis fait tourner Tauri sur le fil principal. Ne rend la main
/// qu'en cas d'échec avant le démarrage de la boucle (l'appelant retombe alors sur le navigateur) : « Quitter » arrête le programme.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub struct MainSetup {
    pub url: String,
    /// Ouvrir la fenêtre au démarrage (pas avec `--sans-navigateur`).
    pub show_window: bool,
    pub log: Arc<dyn Log>,
    pub overlay: Arc<OverlayModel>,
    pub config: Arc<FileConfig>,
    pub tray: crate::mac_tray::Shell,
    /// Appelé une fois la fenêtre et l'icône installées (le dernier jalon de « démarrée » pour le veilleur de mise à jour).
    pub started: Box<dyn FnOnce() + Send>,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn run_main(setup: MainSetup) -> Result<(), String> {
    let MainSetup { url, show_window, log, overlay, config, tray, started } = setup;
    #[cfg(target_os = "macos")]
    let reopen_url = url.clone();
    // Wayland : fenêtres par XWayland, pour que la pastille puisse se placer et rester devant. GTK lit la variable à son ouverture ;
    // elle est retirée aussitôt après, pour ne pas passer aux programmes lancés ensuite (navigateur, dossiers).
    #[cfg(target_os = "linux")]
    let x11_forced = scriibe_platform::linux::is_wayland() && std::env::var_os("GDK_BACKEND").is_none();
    #[cfg(target_os = "linux")]
    if x11_forced {
        std::env::set_var("GDK_BACKEND", "x11");
    }
    let app = tauri::Builder::default()
        .on_menu_event(|_, event| crate::mac_tray::on_menu_event(event.id().as_ref()))
        .setup(move |app| {
            // Pas d'icône dans le Dock ni de menu en haut de l'écran : l'icône de la barre des menus suffit (comme Scribe).
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            // Sans menu « Édition », ⌘C, ⌘V et ⌘A ne marchent pas dans les champs de la page.
            #[cfg(target_os = "macos")]
            app.set_menu(crate::mac_tray::app_menu(app.handle())?).map_err(|e| e.to_string())?;
            #[cfg(target_os = "linux")]
            if x11_forced {
                std::env::remove_var("GDK_BACKEND");
                log.write("fenêtre: XWayland (pour la pastille)");
            }
            *handle() = Some(app.handle().clone());
            scriibe_platform::open::set_window_opener(move |target| match handle().as_ref() {
                Some(app) => show(app, target).is_ok(),
                None => false,
            });
            if show_window {
                show(app.handle(), &url)?;
            }
            // Linux : sans AppIndicator (bureau sans zone d'icônes), la fenêtre reste ; elle se rouvre par le lanceur.
            if let Err(e) = crate::mac_tray::install(app.handle(), tray) {
                if cfg!(target_os = "macos") {
                    return Err(e.into());
                }
                log.write(&format!("icône: impossible ({e})"));
            }
            start_overlay(url.clone(), overlay, config, log.clone());
            log.write("fenêtre: Tauri prête, icône installée");
            started();
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|e| e.to_string())?;
    #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
    app.run(move |app, event| match event {
        // Fermer la dernière fenêtre ne quitte pas Scriibe.
        RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
        // Un second double-clic sur Scriibe.app, ou « Ouvrir » dans le Finder : montrer la fenêtre.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { has_visible_windows: false, .. } => {
            let _ = show(app, &reopen_url);
        }
        _ => {}
    });
    Ok(())
}
