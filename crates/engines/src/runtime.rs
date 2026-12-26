//! Ce dont les moteurs ont besoin du système, derrière des traits : horloge, journal, clés, processus. Les tests les remplacent
//! par des faux ; l'appli branche les vrais (`SystemClock`, `RealSpawner`) et ceux de sa plateforme (clés, journal).

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Le temps : pour dormir entre deux essais et mesurer le repos.
pub trait Clock: Send + Sync {
    /// Temps écoulé depuis un point fixe.
    fn now(&self) -> Duration;
    fn sleep(&self, duration: Duration);
}

pub struct SystemClock {
    start: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self { start: Instant::now() }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

/// Journal technique : étapes et durées, jamais le texte dicté ni les clés.
pub trait Log: Send + Sync {
    fn write(&self, message: &str);
}

pub struct NoLog;

impl Log for NoLog {
    fn write(&self, _: &str) {}
}

/// Un journal en mémoire, pour les tests.
#[derive(Default)]
pub struct MemoryLog(Mutex<Vec<String>>);

impl MemoryLog {
    pub fn lines(&self) -> Vec<String> {
        self.0.lock().map(|l| l.clone()).unwrap_or_default()
    }
}

impl Log for MemoryLog {
    fn write(&self, message: &str) {
        if let Ok(mut lines) = self.0.lock() {
            lines.push(message.to_string());
        }
    }
}

/// Les clés d'API que l'appli sait garder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Deepgram,
    OpenRouter,
    /// Unsloth Desktop (serveur local, clé créée dans Unsloth).
    Unsloth,
}

/// Où sont les clés : le gestionnaire d'identifiants du système, puis `.env` (voir `crates/platform`).
pub trait Secrets: Send + Sync {
    fn get(&self, kind: KeyKind) -> Option<String>;
}

/// Un processus lancé par l'appli.
pub trait Child: Send {
    fn is_running(&mut self) -> bool;
    /// Code de sortie, une fois le processus terminé.
    fn exit_code(&mut self) -> Option<i32>;
    /// Arrête le processus et attend sa fin.
    fn kill(&mut self);
}

/// Où va la sortie d'erreur du serveur (pour comprendre une option refusée après une mise à jour).
#[derive(Debug, Clone)]
pub struct LogTarget {
    pub path: PathBuf,
    /// Prolonge le fichier au lieu de l'écraser.
    pub append: bool,
}

/// Ce qu'a donné un programme lancé une fois (`Spawner::run`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunOutput {
    /// Code de sortie ; `None` : arrêté par un signal, ou arrêté par Scriibe au bout du délai.
    pub code: Option<i32>,
    /// Sortie normale (plafonnée à 1 Mo), puis sortie d'erreur à la suite (`--help` écrit parfois sur l'une, parfois sur l'autre).
    pub output: Vec<u8>,
    /// Le délai est passé : le programme a été arrêté.
    pub timed_out: bool,
}

/// Lancer des processus et retrouver ceux d'une session précédente.
pub trait Spawner: Send + Sync {
    fn spawn(&self, program: &Path, args: &[String], stderr: Option<&LogTarget>) -> io::Result<Box<dyn Child>>;
    /// Lance le programme une fois, écrit `input` sur son entrée standard (puis la ferme), lit ses sorties ; au-delà de `timeout`, il est
    /// arrêté (`timed_out`). Sert à l'essai d'un moteur avant bascule (`--help`, programme `PerCall` ou `Helper`).
    fn run(&self, program: &Path, args: &[String], input: &[u8], timeout: Duration) -> io::Result<RunOutput>;
    /// Ce port local est-il libre ? (Un démarrage raté sur un port occupé n'est pas la faute du moteur.) Un essai de liaison, à un instant :
    /// il ne dit pas qui tient le port (un autre programme ou un serveur en cours d'arrêt). Un port en `TIME-WAIT` ne le met pas en défaut
    /// sous Unix (la bibliothèque standard pose `SO_REUSEADDR`), seule une socket qui écoute encore.
    fn port_free(&self, port: u16) -> bool;
    /// Arrête tout processus dont la ligne de commande contient tous ces morceaux : un serveur resté d'un arrêt brutal de l'appli
    /// garderait son modèle en mémoire et son port.
    fn kill_matching(&self, needles: &[String]);
    /// La mémoire (octets) occupée par les processus dont la ligne de commande contient tous ces morceaux ; `None` : inconnue.
    fn memory_matching(&self, _needles: &[String]) -> Option<u64> {
        None
    }
}

struct RealChild(std::process::Child);

impl Child for RealChild {
    fn is_running(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }

    fn exit_code(&mut self) -> Option<i32> {
        self.0.try_wait().ok().flatten().and_then(|s| s.code())
    }

    fn kill(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for RealChild {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// Les vrais processus du système.
#[derive(Default)]
pub struct RealSpawner;

impl Spawner for RealSpawner {
    fn spawn(&self, program: &Path, args: &[String], stderr: Option<&LogTarget>) -> io::Result<Box<dyn Child>> {
        use std::process::{Command, Stdio};
        let mut command = Command::new(program);
        command.args(args).stdin(Stdio::null()).stdout(Stdio::null());
        let log = stderr.and_then(|t| {
            if let Some(dir) = t.path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            std::fs::OpenOptions::new().create(true).write(true).append(t.append).truncate(!t.append).open(&t.path).ok()
        });
        // llama.cpp écrit une partie de son journal (carte graphique trouvée, couches déchargées) sur la sortie normale : les deux
        // vont dans le même fichier.
        match log.map(|file| file.try_clone().map(|clone| (file, clone))) {
            Some(Ok((err, out))) => {
                command.stderr(Stdio::from(err)).stdout(Stdio::from(out));
            }
            Some(Err(_)) | None => {
                command.stderr(Stdio::null());
            }
        }
        // Linux : les bibliothèques (`libllama.so`, `libggml*.so`) livrées à côté du programme se trouvent même si le zip n'a pas gardé le
        // RPATH d'origine.
        #[cfg(target_os = "linux")]
        if let Some(dir) = program.parent().filter(|d| !d.as_os_str().is_empty()) {
            let mut paths = vec![dir.to_path_buf()];
            if let Some(existing) = std::env::var_os("LD_LIBRARY_PATH") {
                paths.extend(std::env::split_paths(&existing));
            }
            if let Ok(joined) = std::env::join_paths(paths) {
                command.env("LD_LIBRARY_PATH", joined);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // Pas de fenêtre de console pour un serveur lancé en arrière-plan.
            command.creation_flags(0x0800_0000);
        }
        Ok(Box::new(RealChild(command.spawn()?)))
    }

    fn run(&self, program: &Path, args: &[String], input: &[u8], timeout: Duration) -> io::Result<RunOutput> {
        use std::io::{Read, Write};
        use std::process::{Command, Stdio};
        const MAX: u64 = 1024 * 1024;
        let mut command = Command::new(program);
        command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(target_os = "linux")]
        if let Some(dir) = program.parent().filter(|d| !d.as_os_str().is_empty()) {
            let mut paths = vec![dir.to_path_buf()];
            if let Some(existing) = std::env::var_os("LD_LIBRARY_PATH") {
                paths.extend(std::env::split_paths(&existing));
            }
            if let Ok(joined) = std::env::join_paths(paths) {
                command.env("LD_LIBRARY_PATH", joined);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        let mut child = command.spawn()?;
        // Entrée et sorties sur des fils à part : un programme qui remplit sa sortie sans lire son entrée ne bloque pas Scriibe.
        let stdin = child.stdin.take();
        let data = input.to_vec();
        let writer = std::thread::spawn(move || {
            if let Some(mut stdin) = stdin {
                let _ = stdin.write_all(&data);
            }
        });
        let read = |pipe: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut out = Vec::new();
                if let Some(pipe) = pipe {
                    let _ = pipe.take(MAX).read_to_end(&mut out);
                }
                out
            })
        };
        let out = read(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
        let err = read(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
        let started = std::time::Instant::now();
        let (code, timed_out) = loop {
            if let Some(status) = child.try_wait()? {
                break (status.code(), false);
            }
            if started.elapsed() >= timeout {
                let _ = child.kill();
                let _ = child.wait();
                break (None, true);
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let _ = writer.join();
        let mut output = out.join().unwrap_or_default();
        output.extend(err.join().unwrap_or_default());
        Ok(RunOutput { code, output, timed_out })
    }

    fn port_free(&self, port: u16) -> bool {
        std::net::TcpListener::bind(("127.0.0.1", port)).is_ok()
    }

    fn memory_matching(&self, needles: &[String]) -> Option<u64> {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};
        let mut system = System::new_with_specifics(RefreshKind::nothing());
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cmd(sysinfo::UpdateKind::Always).with_memory(),
        );
        let total: u64 = system
            .processes()
            .values()
            .filter(|p| command_matches(&p.cmd().iter().map(|a| a.to_string_lossy()).collect::<Vec<_>>().join(" "), needles))
            // Linux liste aussi les fils d'un processus, avec la même mémoire : on ne la compte qu'une fois.
            .filter(|p| p.thread_kind().is_none())
            .map(|p| p.memory())
            .sum();
        (total > 0).then_some(total)
    }

    fn kill_matching(&self, needles: &[String]) {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};
        let mut system = System::new_with_specifics(RefreshKind::nothing());
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cmd(sysinfo::UpdateKind::Always),
        );
        let own = std::process::id();
        for process in system.processes().values() {
            let command_line = process.cmd().iter().map(|a| a.to_string_lossy()).collect::<Vec<_>>().join(" ");
            if process.pid().as_u32() != own && command_matches(&command_line, needles) {
                process.kill();
            }
        }
    }
}

/// Vrai si chacun des morceaux se trouve dans la ligne de commande (jamais pour une liste vide).
pub fn command_matches(command_line: &str, needles: &[String]) -> bool {
    !needles.is_empty() && needles.iter().all(|n| command_line.contains(n.as_str()))
}

#[cfg(test)]
mod command_tests {
    use super::command_matches;
    use crate::server::models_folder_needles;

    #[test]
    fn a_server_on_another_port_with_a_model_of_our_folder_is_closed_and_a_foreign_one_is_left() {
        let needles = models_folder_needles("whisper-server", "/data/scriibe/models/ggml-large.bin").unwrap();
        let ours_other_port =
            "/data/scriibe/engines/whisper-server -m /data/scriibe/models/ggml-base.bin --host 127.0.0.1 --port 8179 -l auto";
        let foreign = "/opt/bin/whisper-server -m /home/me/modeles/ggml-large.bin --host 127.0.0.1 --port 8178 -l auto";
        let lookalike_folder = "/opt/bin/whisper-server -m /data/scriibe/models2/ggml-base.bin --port 8178";
        let other_program = "/opt/bin/llama-server -m /data/scriibe/models/qwen.gguf --port 8180";
        assert!(command_matches(ours_other_port, &needles));
        assert!(!command_matches(foreign, &needles));
        assert!(!command_matches(lookalike_folder, &needles), "un dossier au nom voisin n'est pas le nôtre");
        assert!(!command_matches(other_program, &needles));
    }

    #[test]
    fn windows_paths_use_their_own_separator() {
        let needles = models_folder_needles("whisper-server", r"C:\Users\me\AppData\Scriibe\models\ggml-large.bin").unwrap();
        assert_eq!(needles[1], r"C:\Users\me\AppData\Scriibe\models\");
        assert!(command_matches(r"C:\e\whisper-server.exe -m C:\Users\me\AppData\Scriibe\models\ggml-base.bin --port 8179", &needles));
    }

    #[test]
    fn a_model_without_a_folder_sweeps_nothing() {
        assert!(models_folder_needles("whisper-server", "ggml-base.bin").is_none());
        assert!(!command_matches("whisper-server", &[]));
    }
}
