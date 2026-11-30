//! Le veilleur de mise à jour (docs/CADRAGE_MISES_A_JOUR.md § 3 (b), R10 à R13, R24) : seul un processus **extérieur** à la nouvelle version
//! peut constater qu'elle ne démarre pas. C'est l'ancienne version, relancée depuis son fichier mis de côté (`.old`) avec la sous-commande
//! `scriibe veiller-mise-a-jour`.
//!
//! Déroulé :
//! 1. attendre que l'ancienne instance (celle qui a demandé la mise à jour) ait fini de s'arrêter ;
//! 2. lancer la nouvelle version (Mac : `open`, pour que macOS lui rattache ses autorisations) ;
//! 3. attendre son **premier signe de vie** : elle écrit son PID dans `mise-a-jour.json` dès son entrée dans `main` ; une analyse
//!    antivirus à la première exécution ne compte donc pas ;
//! 4. depuis ce signe, 90 s pour écrire « démarrée » (après le serveur de la page, les réglages, la fenêtre, l'icône et le crochet clavier) ;
//!    si elle s'arrête avant, ou si les 90 s passent : retour ;
//! 5. retour : arrêt de la nouvelle **par son PID**, attente de sa fin, remise en place de l'ancienne (renommages réessayés avec un délai
//!    croissant : sous Windows un antivirus peut tenir le fichier), restauration de l'instantané des réglages si le schéma a changé
//!    (`.restauration/`), relance de l'ancienne avec un message. **Un seul retour automatique par version** : une version déjà refusée
//!    qui échoue de nouveau n'est pas retirée, l'utilisateur est prévenu (`scriibe revenir` reste possible).
//!
//! L'automate (`watch`) ne touche ni au système ni au temps : tout passe par `Ports` et par l'horloge de `scriibe_engines::runtime`,
//! donc les tests le rejouent avec `FakeWorld`.

use crate::pending_update::{self, Pending, Phase, Reason};
use scriibe_engines::runtime::Clock;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Les durées de l'automate.
#[derive(Debug, Clone, Copy)]
pub struct Timings {
    /// Attente de la fin de l'ancienne instance avant de lancer la nouvelle.
    pub parent_wait: Duration,
    /// Attente du premier signe de vie (le PID écrit) : large, une analyse antivirus peut durer.
    pub first_sign_max: Duration,
    /// Du premier signe de vie à « démarrée » (R10).
    pub startup: Duration,
    /// Attente de la fin de la nouvelle version après son arrêt.
    pub stop_wait: Duration,
    pub poll: Duration,
    /// Essais d'un renommage (Windows : un fichier tenu ouvert par un antivirus), le délai double à chaque essai (4 s au plus).
    pub rename_attempts: u32,
    pub rename_delay: Duration,
}

impl Timings {
    pub fn system() -> Self {
        Self {
            parent_wait: Duration::from_secs(30),
            first_sign_max: Duration::from_secs(300),
            startup: Duration::from_secs(90),
            stop_wait: Duration::from_secs(30),
            poll: Duration::from_millis(500),
            rename_attempts: if cfg!(windows) { 8 } else { 1 },
            rename_delay: Duration::from_millis(250),
        }
    }
}

/// Ce que le veilleur demande au système.
pub trait Ports {
    fn pending(&self) -> Option<Pending>;
    fn save(&self, pending: &Pending) -> std::io::Result<()>;
    /// Le processus tourne-t-il (et est-ce bien Scriibe) ?
    fn alive(&self, pid: u32) -> bool;
    fn kill(&self, pid: u32);
    fn exists(&self, path: &Path) -> bool;
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()>;
    fn remove(&self, path: &Path);
    /// Lance la version qui est à cet emplacement (Mac : `open` de `Scriibe.app`).
    fn launch(&self, program: &Path) -> std::io::Result<()>;
    /// Programme la restauration de l'instantané par `.restauration/`.
    fn stage_restore(&self, snapshot: &str) -> Result<(), String>;
    /// Remet les moteurs notés pour cette version de Scriibe (`engine_update::restore_for`, lot 3). Rien par défaut.
    fn restore_engines(&self, _version: &str) {}
    fn log(&self, message: &str);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Rien à surveiller (pas de `mise-a-jour.json` en attente).
    Nothing,
    /// La nouvelle version a démarré.
    Started,
    /// L'ancienne version est rétablie et relancée.
    Returned,
    /// La version avait déjà été retirée une fois : pas de nouveau retour automatique, l'utilisateur est prévenu.
    NotReturned,
    /// Le retour a échoué (la raison est dans l'état et dans le journal).
    Failed(String),
}

/// Le nom du fichier où la version refusée attend d'être supprimée (« .retour ») : à côté du programme, comme `.old`.
pub const RETURN_SUFFIX: &str = ".retour";

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    path.with_file_name(format!("{name}{suffix}"))
}

/// Réessaie une opération (un renommage) tant qu'elle échoue, avec un délai qui double (4 s au plus) : sous Windows, un antivirus peut
/// tenir ouvert le fichier qu'on vient d'écrire ou de lancer (R13). Partagé par l'échange (`update.rs`) et le veilleur.
pub fn rename_retry(
    clock: &dyn Clock,
    attempts: u32,
    first_delay: Duration,
    mut operation: impl FnMut() -> std::io::Result<()>,
    mut on_retry: impl FnMut(&std::io::Error, Duration),
) -> std::io::Result<()> {
    let mut delay = first_delay;
    let mut attempt = 1;
    loop {
        match operation() {
            Ok(()) => return Ok(()),
            Err(e) if attempt >= attempts => return Err(e),
            Err(e) => {
                on_retry(&e, delay);
                clock.sleep(delay);
                delay = (delay * 2).min(Duration::from_secs(4));
                attempt += 1;
            }
        }
    }
}

/// `fsync` du dossier qui contient `path` (Unix) : sans lui, un renommage peut se perdre dans une coupure de courant (R11).
pub fn fsync_parent(path: &Path) {
    #[cfg(unix)]
    if let Some(dir) = path.parent() {
        let _ = std::fs::File::open(dir).and_then(|d| d.sync_all());
    }
    #[cfg(not(unix))]
    let _ = path;
}

pub struct Watcher<'a> {
    pub clock: &'a dyn Clock,
    pub ports: &'a dyn Ports,
    pub timings: Timings,
}

impl Watcher<'_> {
    /// Surveille la mise à jour en attente. `parent` : le PID de l'instance qui a demandé la mise à jour et qui s'arrête.
    pub fn watch(&self, parent: Option<u32>) -> Outcome {
        let Some(pending) = self.ports.pending().filter(|p| p.phase == Phase::Attente) else { return Outcome::Nothing };
        let (program, from, to) = (PathBuf::from(&pending.program), pending.from.clone(), pending.to.clone());
        self.ports.log(&format!("veilleur: surveille la version {to} (retour possible vers {from})"));

        if let Some(parent) = parent {
            self.wait_for_end(parent, self.timings.parent_wait, true);
        }
        if let Err(e) = self.ports.launch(&program) {
            return self.give_back(&format!("lancement impossible ({e})"));
        }

        // Premier signe de vie : le PID de la nouvelle version.
        let waiting_since = self.clock.now();
        let (pid, alive_since) = loop {
            match self.ports.pending() {
                None => return Outcome::Nothing,
                Some(p) if p.phase == Phase::Demarree => return self.started(&to),
                Some(Pending { pid: Some(pid), phase: Phase::Attente, .. }) => break (pid, self.clock.now()),
                Some(p) if p.phase != Phase::Attente => return Outcome::Nothing,
                Some(_) => {}
            }
            if self.clock.now().saturating_sub(waiting_since) >= self.timings.first_sign_max {
                return self.give_back("aucun signe de vie");
            }
            self.clock.sleep(self.timings.poll);
        };
        self.ports.log(&format!("veilleur: la version {to} est lancée (PID {pid}), {} s pour démarrer", self.timings.startup.as_secs()));

        // « Démarrée » écrit après le serveur, les réglages, la fenêtre, l'icône et le crochet clavier.
        loop {
            match self.ports.pending() {
                None => return Outcome::Nothing,
                Some(p) if p.phase == Phase::Demarree => return self.started(&to),
                Some(p) if p.phase != Phase::Attente => return Outcome::Nothing,
                Some(_) => {}
            }
            if !self.ports.alive(pid) {
                return self.give_back("elle s'est arrêtée avant d'avoir démarré");
            }
            if self.clock.now().saturating_sub(alive_since) >= self.timings.startup {
                return self.give_back("elle n'a pas démarré à temps");
            }
            self.clock.sleep(self.timings.poll);
        }
    }

    fn started(&self, to: &str) -> Outcome {
        self.ports.log(&format!("veilleur: la version {to} a démarré"));
        Outcome::Started
    }

    /// Attend la fin d'un processus ; `kill_if_needed` l'arrête s'il dure. Rend vrai s'il est fini.
    fn wait_for_end(&self, pid: u32, within: Duration, kill_if_needed: bool) -> bool {
        let begun = self.clock.now();
        while self.ports.alive(pid) {
            if self.clock.now().saturating_sub(begun) >= within {
                if kill_if_needed {
                    self.ports.log(&format!("veilleur: le processus {pid} ne s'arrête pas, arrêt forcé"));
                    self.ports.kill(pid);
                    self.clock.sleep(self.timings.poll);
                }
                return !self.ports.alive(pid);
            }
            self.clock.sleep(self.timings.poll);
        }
        true
    }

    /// Un renommage, réessayé avec un délai croissant (R13).
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        rename_retry(
            self.clock,
            self.timings.rename_attempts,
            self.timings.rename_delay,
            || self.ports.rename(from, to),
            |e, delay| {
                self.ports.log(&format!(
                    "veilleur: {} n'a pas pu être renommé ({e}), nouvel essai dans {} ms",
                    from.display(),
                    delay.as_millis()
                ));
            },
        )
    }

    /// Le retour : arrêter la nouvelle, remettre l'ancienne, restaurer les réglages si le schéma a changé, relancer l'ancienne.
    fn give_back(&self, reason: &str) -> Outcome {
        let Some(mut pending) = self.ports.pending() else { return Outcome::Nothing };
        let (program, previous) = (PathBuf::from(&pending.program), PathBuf::from(&pending.previous));
        let (from, to) = (pending.from.clone(), pending.to.clone());
        // La nouvelle version a pu écrire « démarrée » entre la dernière lecture de la boucle et ici (échéance des 90 s) : on ne retire pas
        // une version qui vient de démarrer (relecture du lot 1, M1).
        match pending.phase {
            Phase::Attente => {}
            Phase::Demarree => return self.started(&to),
            _ => return Outcome::Nothing,
        }
        self.ports.log(&format!("veilleur: la version {to} n'a pas démarré ({reason})"));

        if pending.refusees.iter().any(|v| v == &to) {
            let message = format!(
                "la version {to} n'a de nouveau pas démarré : pas de second retour automatique. Pour revenir à la version {from}, lance « scriibe revenir »."
            );
            return self.abandon(pending, message, Reason::AlreadyReturned, Outcome::NotReturned);
        }

        if let Some(pid) = pending.pid {
            if self.ports.alive(pid) {
                self.ports.kill(pid);
            }
            if !self.wait_for_end(pid, self.timings.stop_wait, false) {
                let message = format!("la version {to} ne s'arrête pas : le retour à la version {from} n'a pas pu se faire. Ferme Scriibe, puis lance « scriibe revenir ».");
                return self.abandon(pending, message.clone(), Reason::ReturnFailed, Outcome::Failed(message));
            }
        }
        if !self.ports.exists(&previous) {
            let message = format!("la version {from} n'est plus là ({}) : le retour n'a pas pu se faire", previous.display());
            return self.abandon(pending, message.clone(), Reason::ReturnFailed, Outcome::Failed(message));
        }

        // Les deux renommages : la nouvelle de côté, l'ancienne en place. Le second échoue : la nouvelle est remise, rien n'est perdu.
        let aside = sibling(&program, RETURN_SUFFIX);
        self.ports.remove(&aside);
        let moved = self.ports.exists(&program);
        if moved {
            if let Err(e) = self.rename(&program, &aside) {
                let message =
                    format!("la version {to} ne peut pas être mise de côté ({e}) : le retour à la version {from} n'a pas pu se faire");
                return self.abandon(pending, message.clone(), Reason::ReturnFailed, Outcome::Failed(message));
            }
        }
        if let Err(e) = self.rename(&previous, &program) {
            if moved {
                let _ = self.rename(&aside, &program);
            }
            let message = format!("la version {from} ne peut pas être remise en place ({e}) : la version {to} reste installée");
            return self.abandon(pending, message.clone(), Reason::ReturnFailed, Outcome::Failed(message));
        }

        // Le schéma des réglages a changé : l'ancienne version ne lirait pas ce que la nouvelle a écrit. Ou un retour choisi avait programmé
        // la restauration d'un instantané que la version visée n'a pas eu le temps d'appliquer (ou a appliquée avant de planter) : on
        // remet l'état d'avant, `pending.snapshot`.
        if pending.schema_change || pending.restore_staged {
            if let Some(snapshot) = pending.snapshot.clone() {
                match self.ports.stage_restore(&snapshot) {
                    Ok(()) => self.ports.log(&format!("veilleur: restauration des réglages programmée ({snapshot})")),
                    Err(e) => self.ports.log(&format!(
                        "veilleur: restauration des réglages impossible ({e}) ; l'ancienne version les lira en lecture seule"
                    )),
                }
            }
        }

        // Ses moteurs aussi, avant sa relance : elle ne tourne pas avec ceux de la version quittée.
        self.ports.restore_engines(&from);

        let message = format!("la version {to} n'a pas démarré, retour à la version {from}");
        pending.phase = Phase::Retournee;
        pending.pid = None;
        pending.refusees.push(to.clone());
        pending.message = Some(message.clone());
        pending.reason = Some(Reason::Returned);
        pending.message_seen = false;
        if let Err(e) = self.ports.save(&pending) {
            self.ports.log(&format!("veilleur: {} non écrit ({e})", pending_update::FILE));
        }
        self.ports.log(&format!("veilleur: {message}"));
        if let Err(e) = self.ports.launch(&program) {
            self.ports.log(&format!("veilleur: relance de la version {from} impossible ({e}) : ouvre Scriibe à la main"));
        }
        self.ports.remove(&aside);
        Outcome::Returned
    }

    fn abandon(&self, mut pending: Pending, message: String, reason: Reason, outcome: Outcome) -> Outcome {
        self.ports.log(&format!("veilleur: {message}"));
        pending.phase = Phase::Abandonnee;
        pending.message = Some(message);
        pending.reason = Some(reason);
        pending.message_seen = false;
        // Un message de la version qui tourne : la nouvelle version est restée, c'est elle qui l'affichera (`from` : celle qui s'en va).
        if let Err(e) = self.ports.save(&pending) {
            self.ports.log(&format!("veilleur: {} non écrit ({e})", pending_update::FILE));
        }
        outcome
    }
}

#[cfg(test)]
mod tests;

/// Les vrais processus et fichiers du système.
pub mod system {
    use super::*;
    use scriibe_engines::runtime::Log;
    use sysinfo::{Pid, ProcessStatus, ProcessesToUpdate, System};

    pub struct SystemPorts {
        pub data: PathBuf,
        pub log: Box<dyn Log>,
    }

    impl Ports for SystemPorts {
        fn pending(&self) -> Option<Pending> {
            pending_update::read(&self.data)
        }

        fn save(&self, pending: &Pending) -> std::io::Result<()> {
            pending_update::write(&self.data, pending)
        }

        fn alive(&self, pid: u32) -> bool {
            let mut system = System::new();
            let pid = Pid::from_u32(pid);
            system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
            // Un processus fini mais pas encore « attendu » par son père reste visible (zombie) ; un PID réutilisé par un autre programme
            // n'est pas Scriibe.
            system
                .process(pid)
                .is_some_and(|p| p.status() != ProcessStatus::Zombie && p.name().to_string_lossy().to_lowercase().starts_with("scriibe"))
        }

        fn kill(&self, pid: u32) {
            let mut system = System::new();
            let pid = Pid::from_u32(pid);
            system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
            if let Some(process) = system.process(pid).filter(|p| p.name().to_string_lossy().to_lowercase().starts_with("scriibe")) {
                process.kill();
            }
        }

        fn exists(&self, path: &Path) -> bool {
            std::fs::symlink_metadata(path).is_ok()
        }

        fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
            std::fs::rename(from, to)?;
            fsync_parent(to);
            Ok(())
        }

        fn remove(&self, path: &Path) {
            if let Ok(meta) = std::fs::symlink_metadata(path) {
                let _ = if meta.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
            }
        }

        fn launch(&self, program: &Path) -> std::io::Result<()> {
            use std::process::{Command, Stdio};
            // Mac : `open`, comme un double-clic (les autorisations vont à l'application, jamais à un programme lancé par un autre).
            let mut command = if program.extension().is_some_and(|e| e == "app") {
                let mut c = Command::new("/usr/bin/open");
                c.arg("-n").arg(program);
                c
            } else {
                let mut c = Command::new(program);
                c.arg("--relance");
                c
            };
            command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|_| ())
        }

        fn stage_restore(&self, snapshot: &str) -> Result<(), String> {
            let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
            crate::snapshots::stage_restore(&self.data, snapshot, &stamp)
        }

        fn restore_engines(&self, version: &str) {
            if let Some(engines) = scriibe_engines::engines_folder() {
                scriibe_engines::engine_update::restore_for(&engines, version, self.log.as_ref());
            }
        }

        fn log(&self, message: &str) {
            self.log.write(message);
        }
    }
}
