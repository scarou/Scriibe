//! Le chargement d'un modèle du catalogue par Unsloth Desktop (chantier C2, tâche 3) : un seul à la fois, suivi par la page.
//!
//! La requête `load` d'Unsloth ne rend la main qu'une fois le modèle téléchargé puis chargé (plusieurs minutes) : elle part dans un fil,
//! et la page lit l'avancement (`load-progress`, lecture seule, sur cet ordinateur) toutes les secondes.

use scriibe_engines::services::{UnslothPhase, UnslothProgress};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum Run {
    #[default]
    Idle,
    Running {
        id: String,
        name: String,
    },
    Done {
        id: String,
        name: String,
    },
    Failed {
        id: String,
        name: String,
        error: String,
    },
}

/// L'état du chargement demandé depuis la page.
#[derive(Default)]
pub struct UnslothLoads {
    run: Mutex<Run>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl UnslothLoads {
    /// Démarre `work` dans un fil, sauf si un chargement est déjà en cours (un seul à la fois : `require_idle` côté Unsloth, et la page ne
    /// double pas un clic). `work` rend `Ok` quand Unsloth a fini, ou le message à montrer.
    pub fn start(self: &Arc<Self>, id: &str, name: &str, work: impl FnOnce() -> Result<(), String> + Send + 'static) -> Result<(), String> {
        {
            let mut run = lock(&self.run);
            if matches!(*run, Run::Running { .. }) {
                return Err("Un chargement est déjà en cours : attends qu'il se termine (ou regarde dans Unsloth Desktop).".into());
            }
            *run = Run::Running { id: id.to_string(), name: name.to_string() };
        }
        let this = self.clone();
        let (id, name) = (id.to_string(), name.to_string());
        std::thread::Builder::new()
            .name("scriibe-unsloth-load".into())
            .spawn(move || {
                let outcome = work();
                *lock(&this.run) = match outcome {
                    Ok(()) => Run::Done { id, name },
                    Err(error) => Run::Failed { id, name, error },
                };
            })
            .map_err(|e| {
                *lock(&self.run) = Run::Idle;
                format!("démarrage impossible : {e}")
            })?;
        Ok(())
    }

    #[cfg(test)]
    fn is_running(&self) -> bool {
        matches!(*lock(&self.run), Run::Running { .. })
    }

    /// Ce que la page affiche : l'état, et pendant le chargement l'avancement lu chez Unsloth (`fetch` n'est appelé que dans ce cas).
    pub fn view(&self, fetch: impl FnOnce() -> Option<UnslothProgress>) -> Value {
        let run = lock(&self.run).clone();
        match run {
            Run::Idle => json!({"state": "idle"}),
            Run::Done { id, name } => json!({"state": "done", "id": id, "name": name}),
            Run::Failed { id, name, error } => json!({"state": "failed", "id": id, "name": name, "error": error}),
            Run::Running { id, name } => {
                let progress = fetch().unwrap_or_default();
                let phase = match progress.phase {
                    UnslothPhase::Downloading => "downloading",
                    UnslothPhase::Loading | UnslothPhase::Ready => "loading",
                    UnslothPhase::Failed(_) | UnslothPhase::Unknown => "unknown",
                };
                json!({"state": "running", "id": id, "name": name, "phase": phase, "done": progress.done, "total": progress.total})
            }
        }
    }

    /// La page a pris connaissance du résultat (réussite ou échec) : l'état revient à « au repos ».
    pub fn acknowledge(&self) {
        let mut run = lock(&self.run);
        if !matches!(*run, Run::Running { .. }) {
            *run = Run::Idle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    fn wait_until_finished(loads: &UnslothLoads) {
        for _ in 0..200 {
            if !loads.is_running() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("le fil ne se termine pas");
    }

    #[test]
    fn only_one_load_runs_at_a_time_and_the_outcome_is_kept_until_acknowledged() {
        let loads = Arc::new(UnslothLoads::default());
        let (release, wait) = mpsc::channel::<()>();
        loads
            .start("qwen3.5-2b", "Qwen3.5 2B", move || {
                wait.recv().ok();
                Ok(())
            })
            .unwrap();
        assert!(loads.is_running());
        let second = loads.start("autre", "Autre", || Ok(()));
        assert!(second.unwrap_err().contains("déjà en cours"));
        // Pendant le chargement : l'avancement lu chez Unsloth, rien d'autre.
        let view = loads.view(|| Some(UnslothProgress { phase: UnslothPhase::Downloading, done: 5, total: 10 }));
        assert_eq!(
            view,
            json!({"state": "running", "id": "qwen3.5-2b", "name": "Qwen3.5 2B", "phase": "downloading", "done": 5, "total": 10})
        );
        release.send(()).unwrap();
        wait_until_finished(&loads);
        let view = loads.view(|| panic!("aucune lecture hors chargement"));
        assert_eq!(view["state"], "done");
        loads.acknowledge();
        assert_eq!(loads.view(|| None)["state"], "idle");
    }

    #[test]
    fn a_failure_is_kept_with_its_message_and_a_new_load_may_start() {
        let loads = Arc::new(UnslothLoads::default());
        loads.start("qwen3.5-2b", "Qwen3.5 2B", || Err("Unsloth Desktop est fermé : ouvre-le, puis recommence.".into())).unwrap();
        wait_until_finished(&loads);
        let view = loads.view(|| None);
        assert_eq!(
            (view["state"].as_str(), view["error"].as_str()),
            (Some("failed"), Some("Unsloth Desktop est fermé : ouvre-le, puis recommence."))
        );
        loads.start("qwen3.5-2b", "Qwen3.5 2B", || Ok(())).unwrap();
        wait_until_finished(&loads);
        assert_eq!(loads.view(|| None)["state"], "done");
    }

    #[test]
    fn an_unreadable_progress_reads_as_in_progress() {
        let loads = Arc::new(UnslothLoads::default());
        let (release, wait) = mpsc::channel::<()>();
        loads
            .start("x", "X", move || {
                wait.recv().ok();
                Ok(())
            })
            .unwrap();
        let view = loads.view(|| None);
        assert_eq!((view["state"].as_str(), view["phase"].as_str(), view["total"].as_u64()), (Some("running"), Some("unknown"), Some(0)));
        release.send(()).unwrap();
        wait_until_finished(&loads);
    }
}
