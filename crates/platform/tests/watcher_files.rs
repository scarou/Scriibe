//! Le veilleur sur de vrais fichiers (renommages, instantané restauré par `.restauration/`) ; seuls le lancement et les processus sont simulés.

use scriibe_engines::runtime::{Clock, NoLog};
use scriibe_engines::testing::FakeWorld;
use scriibe_platform::pending_update::{self, Phase, Places};
use scriibe_platform::watcher::system::SystemPorts;
use scriibe_platform::watcher::{Outcome, Ports, Timings, Watcher};
use scriibe_platform::{restore, snapshots};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-watcher-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Les vrais fichiers ; une nouvelle version qui plante dès son lancement (son PID est écrit puis le processus n'existe plus).
struct Real {
    inner: SystemPorts,
    launched: Mutex<Vec<String>>,
}

impl Ports for Real {
    fn pending(&self) -> Option<pending_update::Pending> {
        let mut pending = self.inner.pending()?;
        if pending.phase == Phase::Attente && !self.launched.lock().unwrap().is_empty() && pending.pid.is_none() {
            pending.pid = Some(u32::MAX - 1);
            self.inner.save(&pending).unwrap();
        }
        Some(pending)
    }
    fn save(&self, pending: &pending_update::Pending) -> std::io::Result<()> {
        self.inner.save(pending)
    }
    fn alive(&self, _: u32) -> bool {
        false
    }
    fn kill(&self, _: u32) {}
    fn exists(&self, path: &Path) -> bool {
        self.inner.exists(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)
    }
    fn remove(&self, path: &Path) {
        self.inner.remove(path)
    }
    fn launch(&self, program: &Path) -> std::io::Result<()> {
        self.launched.lock().unwrap().push(std::fs::read_to_string(program).unwrap_or_default());
        Ok(())
    }
    fn stage_restore(&self, snapshot: &str) -> Result<(), String> {
        self.inner.stage_restore(snapshot)
    }
    fn log(&self, message: &str) {
        self.inner.log(message);
    }
}

#[test]
fn a_new_version_that_crashes_is_replaced_on_disk_and_the_settings_snapshot_comes_back_at_the_next_launch() {
    let dir = scratch("retour");
    let (data, apps) = (dir.join("donnees"), dir.join("apps"));
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&apps).unwrap();
    // 0.14.0 tourne, l'échange vers 0.14.1 est fait : l'instantané est pris, les deux programmes sont là.
    std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2, "soundVolume": 0.4}"#).unwrap();
    let taken = snapshots::take(&data, "0.14.0", "0.14.1", "20261201-101500").unwrap().unwrap();
    std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 3, "soundVolume": 0.9, "nouveau": true}"#).unwrap();
    let (program, previous) = (apps.join("scriibe"), apps.join("scriibe.old"));
    std::fs::write(&program, "nouvelle").unwrap();
    std::fs::write(&previous, "ancienne").unwrap();
    let places = Places { program: program.display().to_string(), previous: previous.display().to_string() };
    pending_update::begin(&data, "0.14.0", "0.14.1", places, true, Some(taken.name.clone()), 1).unwrap();

    let ports = Real { inner: SystemPorts { data: data.clone(), log: Box::new(NoLog) }, launched: Mutex::new(Vec::new()) };
    let world = FakeWorld::new();
    let timings = Timings {
        parent_wait: Duration::from_secs(1),
        first_sign_max: Duration::from_secs(300),
        startup: Duration::from_secs(90),
        stop_wait: Duration::from_secs(5),
        poll: Duration::from_millis(500),
        rename_attempts: 1,
        rename_delay: Duration::from_millis(10),
    };
    let outcome = Watcher { clock: &*world as &dyn Clock, ports: &ports, timings }.watch(None);
    assert_eq!(outcome, Outcome::Returned);

    // Fichiers : l'ancienne est en place, rien ne reste de la nouvelle ni de `.old`.
    assert_eq!(std::fs::read_to_string(&program).unwrap(), "ancienne");
    assert!(!previous.exists() && !apps.join("scriibe.retour").exists());
    assert_eq!(*ports.launched.lock().unwrap(), vec!["nouvelle".to_string(), "ancienne".to_string()]);
    // État : retournée, version refusée, plus proposée par la vérification automatique.
    let state = pending_update::read(&data).unwrap();
    assert_eq!((state.phase, state.refusees.as_slice()), (Phase::Retournee, &["0.14.1".to_string()][..]));
    assert!(pending_update::auto_check_skips(&data, "0.14.1") && !pending_update::auto_check_skips(&data, "0.14.2"));
    assert!(pending_update::notice(&data, "0.14.0").is_some(), "la page peut dire pourquoi");
    // Les réglages : restaurés au prochain lancement par `.restauration/`, l'état courant copié d'abord.
    assert!(std::fs::read_to_string(data.join("settings.json")).unwrap().contains("nouveau"), "pas encore");
    let message = restore::apply_pending(&data).expect("la restauration est programmée");
    assert!(message.contains("restauration"), "{message}");
    assert_eq!(std::fs::read_to_string(data.join("settings.json")).unwrap(), r#"{"schemaVersion": 2, "soundVolume": 0.4}"#);
    let _ = std::fs::remove_dir_all(dir);
}
