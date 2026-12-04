//! Sonde jetable (tâche 0) : quelles routes lisent le texte sélectionné d'une autre appli sous Linux ?
//!
//! Usage : sonde autoriser | copie <secondes> | primaire <secondes> | env
//!  - autoriser : ouvre la session RemoteDesktop (fenêtre d'autorisation de GNOME) et garde le jeton.
//!  - copie : attend N s (le temps de rendre le focus à l'appli), envoie Ctrl+C (portail sous Wayland, XTest sinon), lit le presse-papiers
//!    par arboard, puis remet le presse-papiers d'origine.
//!  - primaire : attend N s puis lit la sélection primaire par arboard (rien n'est écrit).
use arboard::{Clipboard, GetExtLinux, LinuxClipboardKind, SetExtLinux};
use std::time::Duration;

const APP_ID: &str = "fr.scriibe.Sonde";

fn wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t.eq_ignore_ascii_case("wayland")) && std::env::var_os("SONDE_FORCE_X11").is_none()
}

fn token_path() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share/sonde-selection-jeton")
}

fn ensure_desktop_file() {
    let Ok(exe) = std::env::current_exe() else { return };
    let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share/applications");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join(format!("{APP_ID}.desktop")),
        format!("[Desktop Entry]\nType=Application\nName=Sonde Scriibe (essai)\nExec=\"{}\"\nTerminal=false\n", exe.display()),
    );
}

async fn send_ctrl_c_portal() -> Result<(), String> {
    use ashpd::desktop::remote_desktop::{DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions};
    use ashpd::desktop::PersistMode;
    ensure_desktop_file();
    let conn = ashpd::zbus::Connection::session().await.map_err(|e| e.to_string())?;
    if let Ok(id) = ashpd::AppID::try_from(APP_ID) {
        let _ = ashpd::register_host_app_with_connection(conn.clone(), id).await;
    }
    let proxy = RemoteDesktop::with_connection(conn).await.map_err(|e| format!("portail absent ({e})"))?;
    let session = proxy.create_session(Default::default()).await.map_err(|e| format!("session refusée ({e})"))?;
    let token = std::fs::read_to_string(token_path()).ok();
    proxy
        .select_devices(
            &session,
            SelectDevicesOptions::default()
                .set_devices(ashpd::enumflags2::BitFlags::from(DeviceType::Keyboard))
                .set_persist_mode(PersistMode::ExplicitlyRevoked)
                .set_restore_token(token.as_deref()),
        )
        .await
        .map_err(|e| format!("clavier refusé ({e})"))?;
    let started = tokio::time::timeout(Duration::from_secs(60), async {
        proxy.start(&session, None, Default::default()).await.and_then(|r| r.response())
    })
    .await
    .map_err(|_| "autorisation sans réponse".to_string())?
    .map_err(|e| format!("autorisation refusée ({e})"))?;
    if let Some(t) = started.restore_token() {
        let _ = std::fs::write(token_path(), t);
    }
    if std::env::var_os("SONDE_AUTORISER_SEULEMENT").is_some() {
        return Ok(());
    }
    // Le délai est ici, après l'autorisation : la fenêtre de GNOME ne vole pas le focus de l'appli d'essai.
    let wait: u64 = std::env::var("SONDE_ATTENTE").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    eprintln!("[sonde] portail prêt, Ctrl+C dans {wait} s");
    tokio::time::sleep(Duration::from_secs(wait)).await;
    for (keysym, state) in [(0xFFE3, KeyState::Pressed), (0x63, KeyState::Pressed), (0x63, KeyState::Released), (0xFFE3, KeyState::Released)] {
        proxy.notify_keyboard_keysym(&session, keysym, state, Default::default()).await.map_err(|e| format!("Ctrl+C refusé ({e})"))?;
    }
    eprintln!("[sonde] Ctrl+C envoyé par le portail RemoteDesktop");
    Ok(())
}

fn send_ctrl_c_xtest() -> Result<(), String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{self, ConnectionExt as _};
    use x11rb::protocol::xtest::ConnectionExt as _;
    let (conn, screen) = x11rb::connect(None).map_err(|e| format!("X11 injoignable ({e})"))?;
    let root = conn.setup().roots[screen].root;
    let setup = conn.setup();
    let (min, max) = (setup.min_keycode, setup.max_keycode);
    let map = conn.get_keyboard_mapping(min, max - min + 1).map_err(|e| e.to_string())?.reply().map_err(|e| e.to_string())?;
    let per = map.keysyms_per_keycode as usize;
    let code = |sym: u32| -> Option<u8> { (0..=(max - min)).find(|i| map.keysyms[*i as usize * per..(*i as usize + 1) * per].contains(&sym)).map(|i| i + min) };
    let ctrl = code(0xFFE3).ok_or("Ctrl introuvable")?;
    let c = code(0x63).ok_or("C introuvable")?;
    let wait: u64 = std::env::var("SONDE_ATTENTE").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    eprintln!("[sonde] XTest prêt, Ctrl+C dans {wait} s");
    std::thread::sleep(Duration::from_secs(wait));
    for (press, k) in [(true, ctrl), (true, c), (false, c), (false, ctrl)] {
        let kind = if press { xproto::KEY_PRESS_EVENT } else { xproto::KEY_RELEASE_EVENT };
        conn.xtest_fake_input(kind, k, 0, root, 0, 0, 0).map_err(|e| e.to_string())?;
    }
    conn.flush().map_err(|e| e.to_string())?;
    let _ = conn.get_input_focus().map_err(|e| e.to_string())?.reply();
    eprintln!("[sonde] Ctrl+C envoyé par XTest");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("env");
    let wait = args.get(2).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    println!("[sonde] session={:?} wayland_display={:?} display={:?} mode={}", std::env::var("XDG_SESSION_TYPE").ok(), std::env::var("WAYLAND_DISPLAY").ok(), std::env::var("DISPLAY").ok(), if wayland() { "portail" } else { "xtest" });
    match cmd {
        "env" => {}
        "autoriser" => {
            std::env::set_var("SONDE_AUTORISER_SEULEMENT", "1");
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            println!("[sonde] autorisation : {:?}", rt.block_on(send_ctrl_c_portal()));
        }
        "copie" => {
            let mut clip = match Clipboard::new() {
                Ok(c) => c,
                Err(e) => return println!("[sonde] arboard indisponible : {e}"),
            };
            let original = clip.get_text().ok();
            println!("[sonde] presse-papiers d'origine : {:?}", original.as_deref().map(|t| t.chars().take(40).collect::<String>()));
            let sentinel = format!("SONDE-SENTINELLE-{}", std::process::id());
            let _ = clip.set_text(sentinel.clone());
            std::env::set_var("SONDE_ATTENTE", wait.to_string());
            let sent = if wayland() {
                let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
                rt.block_on(send_ctrl_c_portal())
            } else {
                send_ctrl_c_xtest()
            };
            println!("[sonde] envoi : {sent:?}");
            for ms in [150u64, 400, 1000] {
                std::thread::sleep(Duration::from_millis(ms));
                let got = clip.get_text().ok();
                let verdict = match got.as_deref() {
                    Some(t) if t == sentinel => "INCHANGÉ (la copie n'a pas eu lieu, ou pas lue)".to_string(),
                    Some(t) => format!("LU {} caractères : {:?}", t.chars().count(), t.chars().take(60).collect::<String>()),
                    None => "illisible/vide".to_string(),
                };
                println!("[sonde] après {ms} ms : {verdict}");
            }
            // Remise de l'ancien contenu (texte seulement), puis contrôle.
            match &original {
                Some(o) => drop(clip.set().text(o.clone())),
                None => drop(clip.clear()),
            }
            std::thread::sleep(Duration::from_millis(300));
            let back = clip.get_text().ok();
            println!("[sonde] remise : {}", if back == original { "OK identique" } else { "ÉCART" });
            // L'appli doit rester vivante un peu pour que le texte remis soit servi.
            std::thread::sleep(Duration::from_secs(2));
        }
        "proprio" => {
            // Qui possède PRIMARY et CLIPBOARD sur le serveur X11 courant, et quelles cibles propose-t-il.
            use x11rb::connection::Connection;
            use x11rb::protocol::xproto::ConnectionExt as _;
            let (conn, _) = x11rb::connect(None).expect("X11");
            for name in ["PRIMARY", "CLIPBOARD"] {
                let atom = conn.intern_atom(false, name.as_bytes()).unwrap().reply().unwrap().atom;
                let owner = conn.get_selection_owner(atom).unwrap().reply().unwrap().owner;
                let title = if owner == 0 { "personne".to_string() } else {
                    let r = conn.get_property(false, owner, x11rb::protocol::xproto::AtomEnum::WM_NAME, x11rb::protocol::xproto::AtomEnum::STRING, 0, 64).unwrap().reply().unwrap();
                    String::from_utf8_lossy(&r.value).to_string()
                };
                println!("[sonde] propriétaire de {name} : fenêtre {owner:#x} ({title})");
            }
        }
        "primaire" => {
            std::thread::sleep(Duration::from_secs(wait));
            let mut clip = match Clipboard::new() {
                Ok(c) => c,
                Err(e) => return println!("[sonde] arboard indisponible : {e}"),
            };
            match clip.get().clipboard(LinuxClipboardKind::Primary).text() {
                Ok(t) => println!("[sonde] primaire : LU {} caractères : {:?}", t.chars().count(), t.chars().take(60).collect::<String>()),
                Err(e) => println!("[sonde] primaire : {e}"),
            }
            let _ = clip.set().clipboard(LinuxClipboardKind::Primary); // (rien d'écrit)
        }
        autre => println!("[sonde] commande inconnue : {autre}"),
    }
}
