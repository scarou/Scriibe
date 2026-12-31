//! Retour automatique d'un moteur géré : si le moteur choisi ne démarre pas **deux fois de
//! suite** après une bascule, **et que l'échec lui est propre** (programme et modèle présents, port libre), et que la version précédente
//! gardée **passe l'essai**, Scriibe y revient et le dit. Sinon il dit la vraie cause sans changer de moteur. Un seul retour par bascule ;
//! la version quittée n'est plus essayée avant la version suivante de Scriibe.
//!
//! L'état vit dans `engines/etat.json` (à côté d'`actuels.json`, que les versions 0.14 et 0.15 lisent seul) :
//! `{"llama": {"previous": "b8001-vulkan", "failures": 1, "rolledBack": null, "refused": [{"folder": "b8123-vulkan", "scriibe": "0.16.0"}]}}`.

use crate::managed::{self, Binary, Origin};
use crate::runtime::Log;
use crate::server::StartReport;
use crate::trial::TrialError;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const STATE_FILE: &str = "etat.json";

/// Le message d'un retour automatique, **avec ses valeurs** : la page le reconnaît par ce modèle (`langues/en/interface.json`, même texte) et le
/// traduit sans que Rust connaisse la langue.
pub const RETURN_NOTICE: &str = "{engine} {failed} n'a pas démarré, retour à {previous}";

/// `RETURN_NOTICE` rempli (« llama.cpp b8123 n'a pas démarré, retour à b8001 »).
pub fn return_notice(engine: &str, failed: &str, previous: &str) -> String {
    RETURN_NOTICE.replace("{engine}", engine).replace("{failed}", failed).replace("{previous}", previous)
}
/// Échecs propres au moteur, de suite, avant le retour.
pub const FAILURES_BEFORE_RETURN: u32 = 2;

/// L'état d'un moteur depuis sa dernière bascule.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EngineState {
    /// Le dossier versionné en service avant la bascule (gardé, D5).
    pub previous: Option<String>,
    /// Échecs de démarrage propres au moteur, de suite.
    pub failures: u32,
    /// Le retour déjà fait depuis la bascule : `(quitté, rétabli)`.
    pub rolled_back: Option<(String, String)>,
    /// Dossiers à ne plus essayer, avec la version de Scriibe qui les a refusés.
    pub refused: Vec<(String, String)>,
    /// Le dossier installé **à côté** sans être en service (« Installer » sans bascule) : au plus un, gardé par le nettoyage (§ 4.5).
    pub installed: Option<String>,
}

impl EngineState {
    fn from_json(value: &Value) -> Self {
        let text = |v: &Value| v.as_str().map(str::to_string);
        Self {
            previous: text(&value["previous"]),
            failures: value["failures"].as_u64().unwrap_or(0) as u32,
            rolled_back: text(&value["rolledBack"]["from"]).zip(text(&value["rolledBack"]["to"])),
            installed: text(&value["installee"]),
            refused: value["refused"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|r| text(&r["folder"]).zip(text(&r["scriibe"])))
                .collect(),
        }
    }

    fn to_json(&self) -> Value {
        json!({
            "previous": self.previous,
            "failures": self.failures,
            "rolledBack": self.rolled_back.as_ref().map(|(from, to)| json!({"from": from, "to": to})),
            "installee": self.installed,
            "refused": self.refused.iter().map(|(folder, scriibe)| json!({"folder": folder, "scriibe": scriibe})).collect::<Vec<_>>(),
        })
    }

    /// Ce dossier a-t-il été quitté par un retour sous cette version de Scriibe ?
    pub fn is_refused(&self, folder: &str, scriibe: &str) -> bool {
        self.refused.iter().any(|(f, s)| f == folder && s == scriibe)
    }
}

/// Lit l'état d'un moteur (fichier absent ou illisible : état vide).
pub fn read_state(engines: &Path, id: &str) -> EngineState {
    let value: Value =
        std::fs::read_to_string(engines.join(STATE_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    EngineState::from_json(&value[id])
}

/// Réécrit l'état d'un moteur, de façon atomique, en gardant celui des autres moteurs (sous le verrou des fichiers d'état).
pub fn write_state(engines: &Path, id: &str, state: &EngineState) -> std::io::Result<()> {
    let _files = managed::files_lock();
    write_state_locked(engines, id, state)
}

/// `write_state` pour qui tient déjà `managed::files_lock`.
pub fn write_state_locked(engines: &Path, id: &str, state: &EngineState) -> std::io::Result<()> {
    let path = engines.join(STATE_FILE);
    let mut all = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    all.insert(id.to_string(), state.to_json());
    std::fs::create_dir_all(engines)?;
    let mut text = serde_json::to_string_pretty(&Value::Object(all)).unwrap_or_default();
    text.push('\n');
    managed::write_atomic(&path, text.as_bytes())
}

/// Après une bascule réussie vers un nouveau dossier : l'ancien devient le précédent, le compte repart de zéro, un nouveau retour redevient
/// possible.
pub fn record_switch(engines: &Path, id: &str, previous: Option<&str>) -> std::io::Result<()> {
    let _files = managed::files_lock();
    record_switch_locked(engines, id, previous)
}

/// `record_switch` pour qui tient déjà `managed::files_lock`.
pub fn record_switch_locked(engines: &Path, id: &str, previous: Option<&str>) -> std::io::Result<()> {
    let mut state = read_state(engines, id);
    state.previous = previous.map(str::to_string);
    state.failures = 0;
    state.rolled_back = None;
    write_state_locked(engines, id, &state)
}

/// Ce qu'il faut faire après un démarrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Nothing,
    /// Un échec qui n'est pas celui du moteur : la vraie cause, pour le journal et la page.
    RealCause(&'static str),
    /// Échec propre au moteur compté, pas encore de retour.
    Counted(u32),
    /// Deuxième échec propre de suite : essayer la version précédente.
    TryReturn,
}

/// Règle du retour (pure) : un démarrage réussi remet le compte à zéro ; un échec qui n'est pas propre au moteur ne compte pas ; le retour
/// n'est tenté qu'au deuxième échec propre de suite, s'il y a une version précédente et qu'aucun retour n'a déjà eu lieu.
pub fn decide(state: &mut EngineState, report: StartReport) -> Decision {
    match report {
        StartReport::Started => {
            state.failures = 0;
            Decision::Nothing
        }
        StartReport::MissingProgram => Decision::RealCause("programme absent"),
        StartReport::MissingModel => Decision::RealCause("modèle absent"),
        StartReport::PortTaken => Decision::RealCause("port occupé au moment du démarrage"),
        StartReport::CppRuntime => Decision::RealCause("composant Visual C++ de Windows absent ou trop ancien"),
        StartReport::EngineFailed => {
            state.failures += 1;
            if state.failures >= FAILURES_BEFORE_RETURN && state.previous.is_some() && state.rolled_back.is_none() {
                Decision::TryReturn
            } else {
                Decision::Counted(state.failures)
            }
        }
    }
}

/// Essai d'un programme (le crochet du cycle de vie du moteur, avec les modèles configurés).
pub type TrialFn = Box<dyn Fn(&Path) -> Result<(), TrialError> + Send + Sync>;

/// La surveillance d'un moteur géré : branchée sur `EngineServer::set_start_hook`.
pub struct Watch {
    pub engines: PathBuf,
    pub id: &'static str,
    /// Nom dans les messages (« llama.cpp »).
    pub label: &'static str,
    pub program: &'static str,
    pub scriibe_version: String,
    pub binary: Arc<Binary>,
    pub trial: TrialFn,
    pub log: Arc<dyn Log>,
    /// Le dernier message pour la page (« llama.cpp b8123 n'a pas démarré, retour à b8001 »).
    pub notice: Mutex<Option<String>>,
    /// Un seul traitement à la fois (deux démarrages ratés presque ensemble ne font pas deux retours).
    busy: Mutex<()>,
}

impl Watch {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        engines: PathBuf,
        id: &'static str,
        label: &'static str,
        program: &'static str,
        scriibe_version: &str,
        binary: Arc<Binary>,
        trial: TrialFn,
        log: Arc<dyn Log>,
    ) -> Arc<Self> {
        Arc::new(Self {
            engines,
            id,
            label,
            program,
            scriibe_version: scriibe_version.to_string(),
            binary,
            trial,
            log,
            notice: Mutex::new(None),
            busy: Mutex::new(()),
        })
    }

    fn current(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.engines.join(crate::fs::CURRENT_ENGINES_FILE)).ok();
        managed::current_folder(text.as_deref(), self.id)
    }

    fn version_of(folder: &str) -> String {
        managed::describe_folder(folder).0
    }

    /// Ce qu'il faut faire après ce démarrage ; seul un moteur géré (dossier d'`actuels.json`) est surveillé. Bloque pendant l'essai de la
    /// version précédente : l'appelant le fait sur un fil de travail.
    pub fn report(&self, report: StartReport) {
        let _one = self.busy.lock().unwrap_or_else(|p| p.into_inner());
        if self.binary.origin() != Some(Origin::Managed) {
            return;
        }
        // Comme toute opération sur les versions : sans ce verrou, une désinstallation de la version précédente pouvait passer entre
        // l'essai et l'écriture de `actuels.json`/`etat.json` (moteur en service sur un dossier supprimé, état périmé réécrit).
        let _operation = crate::engine_update::operation_lock();
        let Some(current) = self.current() else { return };
        let mut state = read_state(&self.engines, self.id);
        let decision = decide(&mut state, report);
        match &decision {
            Decision::RealCause(cause) => {
                self.log.write(&format!("{}: démarrage raté ({cause}) : pas de retour à une version précédente", self.label));
            }
            Decision::Counted(n) => {
                self.log.write(&format!(
                    "{}: {} {} n'a pas démarré ({n} fois de suite)",
                    self.label,
                    self.label,
                    Self::version_of(&current)
                ));
            }
            _ => {}
        }
        if decision == Decision::TryReturn {
            self.try_return(&mut state, &current);
        }
        if let Err(e) = write_state(&self.engines, self.id, &state) {
            self.log.write(&format!("{}: état des moteurs non écrit ({e})", self.label));
        }
    }

    fn try_return(&self, state: &mut EngineState, current: &str) {
        // `etat.json` n'est pas une source sûre : seul un nom de dossier de Scriibe est repris (jamais un chemin absolu ou `..`).
        let Some(previous) = state.previous.clone().filter(|p| crate::engine_update::is_engine_folder(p)) else { return };
        let program = self.engines.join(self.id).join(&previous).join(self.program);
        let failed_version = Self::version_of(current);
        let previous_version = Self::version_of(&previous);
        if !program.exists() {
            self.log.write(&format!(
                "{}: {failed_version} ne démarre pas ; version précédente {previous_version} absente : pas de retour",
                self.label
            ));
            return;
        }
        // La version précédente doit passer l'essai (avec les modèles configurés depuis : elle peut ne plus les lire, § 5).
        if let Err(e) = (self.trial)(&program) {
            self.log.write(&format!(
                "{}: {failed_version} ne démarre pas ; la version précédente {previous_version} ne passe pas l'essai ({e}) : pas de retour",
                self.label
            ));
            return;
        }
        if let Err(e) = managed::write_current(&self.engines, self.id, &previous) {
            self.log.write(&format!("{}: retour à {previous_version} impossible ({e})", self.label));
            return;
        }
        self.binary.set(program, Origin::Managed);
        state.rolled_back = Some((current.to_string(), previous.clone()));
        state.failures = 0;
        if !state.is_refused(current, &self.scriibe_version) {
            state.refused.push((current.to_string(), self.scriibe_version.clone()));
        }
        let message = return_notice(self.label, &failed_version, &previous_version);
        self.log.write(&format!("{}: {message}", self.label));
        *self.notice.lock().unwrap_or_else(|p| p.into_inner()) = Some(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_engine_failures_in_a_row_ask_for_one_return() {
        let mut state = EngineState { previous: Some("b8001-cpu".into()), ..Default::default() };
        assert_eq!(decide(&mut state, StartReport::EngineFailed), Decision::Counted(1));
        assert_eq!(decide(&mut state, StartReport::EngineFailed), Decision::TryReturn);
        state.rolled_back = Some(("b8123-cpu".into(), "b8001-cpu".into()));
        state.failures = 0;
        decide(&mut state, StartReport::EngineFailed);
        assert_eq!(decide(&mut state, StartReport::EngineFailed), Decision::Counted(2), "un seul retour par bascule");
    }

    #[test]
    fn a_success_or_a_cause_that_is_not_the_engine_breaks_or_skips_the_count() {
        let mut state = EngineState { previous: Some("b8001-cpu".into()), ..Default::default() };
        decide(&mut state, StartReport::EngineFailed);
        decide(&mut state, StartReport::Started);
        assert_eq!(decide(&mut state, StartReport::EngineFailed), Decision::Counted(1), "un succès entre deux : pas « de suite »");
        assert_eq!(decide(&mut state, StartReport::MissingModel), Decision::RealCause("modèle absent"));
        assert_eq!(decide(&mut state, StartReport::PortTaken), Decision::RealCause("port occupé au moment du démarrage"));
        assert!(matches!(decide(&mut state, StartReport::CppRuntime), Decision::RealCause(_)), "l'ancienne version planterait aussi");
        assert_eq!(state.failures, 1, "ni le modèle absent ni le port pris ne comptent");
        let mut alone = EngineState::default();
        decide(&mut alone, StartReport::EngineFailed);
        assert_eq!(decide(&mut alone, StartReport::EngineFailed), Decision::Counted(2), "pas de version précédente : pas de retour");
    }

    #[test]
    fn the_state_file_keeps_each_engine() {
        let dir = std::env::temp_dir().join(format!("scriibe-etat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let llama = EngineState {
            previous: Some("b8001-vulkan".into()),
            failures: 1,
            rolled_back: Some(("b8123-vulkan".into(), "b8001-vulkan".into())),
            refused: vec![("b8123-vulkan".into(), "0.16.0".into())],
            installed: Some("b8200-vulkan".into()),
        };
        write_state(&dir, "llama", &llama).unwrap();
        record_switch(&dir, "whisper", Some("v1.9.4-cpu")).unwrap();
        assert_eq!(read_state(&dir, "llama"), llama);
        assert_eq!(read_state(&dir, "whisper").previous.as_deref(), Some("v1.9.4-cpu"));
        assert!(read_state(&dir, "llama").is_refused("b8123-vulkan", "0.16.0"));
        assert!(!read_state(&dir, "llama").is_refused("b8123-vulkan", "0.17.0"), "la version suivante de Scriibe peut le réessayer");
        let _ = std::fs::remove_dir_all(dir);
    }
}
