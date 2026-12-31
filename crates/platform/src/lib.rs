//! Ce que Scriibe demande au système, une interface (trait) par fonction et une implémentation par système.
//!
//! Le cœur (`scriibe-core`) ne connaît pas cette couche : il reçoit du texte et rend du texte. Les implémentations réelles sont
//! choisies à la compilation par [`system`] ; les autres systèmes ont des implémentations « pas encore prises en charge » qui
//! compilent partout et disent clairement ce qui manque. [`testing`] contient des faux pour tester le chef d'orchestre.

mod apple;
pub mod apps;
pub mod audio;
pub mod autostart;
pub mod bench_store;
mod chord;
pub mod cpp_runtime;
pub mod disk;
pub mod indicator;
pub mod installed;
pub mod installed_apps;
pub mod instance;
pub mod keys;
pub mod locale;
pub mod machine;
pub mod media;
pub mod mic_open;
pub mod migration;
pub mod motion;
pub mod open;
pub mod paste;
pub mod pending_update;
pub mod permissions;
mod portal_files;
pub mod preserve;
pub mod profiles;
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod recorder;
pub mod restore;
pub mod secret_service;
pub mod secrets;
mod selection_probe;
pub mod snapshots;
pub mod sounds;
pub mod storage;
pub mod testing;
pub mod tray_menu;
pub mod ui_state;
pub mod uninstall;
mod unsupported;
pub mod watcher;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(windows)]
pub mod windows;

use std::sync::Arc;

/// Les fonctions du système, branchées pour ce système.
pub struct Platform {
    pub keys: Arc<dyn keys::KeyListener>,
    pub recorder: Arc<dyn audio::Recorder>,
    pub paster: Arc<dyn paste::Paster>,
    pub media: Arc<dyn media::MediaControl>,
    pub apps: Arc<dyn apps::ForegroundApp>,
    pub secrets: Arc<dyn scriibe_engines::runtime::Secrets>,
    pub sounds: Arc<dyn sounds::Sounds>,
}

/// Enregistre une clé d'API dans le coffre du système (Gestionnaire d'identifiants de Windows, trousseau de macOS, trousseau du bureau sous Linux) ; rend le nom du coffre pour
/// les messages. Elle n'est ni affichée ni journalisée. Linux : le trousseau du bureau (Secret Service, par `secret-tool`) ; sans lui, rien n'est écrit et les clés se donnent par l'environnement.
pub fn save_secret(kind: scriibe_engines::runtime::KeyKind, value: &str) -> Result<&'static str, String> {
    #[cfg(windows)]
    {
        windows::set_credential(kind, value).map(|()| "Gestionnaire d'identifiants")
    }
    #[cfg(target_os = "macos")]
    {
        macos::set_credential(kind, value).map(|()| "trousseau")
    }
    #[cfg(target_os = "linux")]
    {
        secret_service::shared().store(kind, value).map(|()| "trousseau du bureau")
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = value;
        Err(format!("pas encore pris en charge ici : définis la variable d'environnement {}", secrets::env_name(kind)))
    }
}

/// Les implémentations de ce système.
pub fn system() -> Platform {
    #[cfg(windows)]
    {
        windows::platform()
    }
    #[cfg(target_os = "linux")]
    {
        linux::platform()
    }
    #[cfg(target_os = "macos")]
    {
        macos::platform()
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        unsupported::platform()
    }
}
