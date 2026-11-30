//! L'automate du veilleur rejoué avec `FakeWorld` : le temps ne passe que quand il dort, les fichiers et les processus sont simulés.
//! Un test par cas de docs/CADRAGE_MISES_A_JOUR.md § 3 (Tests).

use super::*;
use scriibe_engines::runtime::{Clock, Log};
use scriibe_engines::testing::FakeWorld;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const NEW_PID: u32 = 4242;
const OLD_PID: u32 = 111;
const PROGRAM: &str = "/app/scriibe";
const PREVIOUS: &str = "/app/scriibe.old";

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// Ce que fait la nouvelle version, à partir de son lancement.
#[derive(Clone, Copy, Default)]
struct Script {
    /// Écrit son PID (premier signe de vie).
    alive_at: Option<Duration>,
    /// Écrit « démarrée ».
    started_at: Option<Duration>,
    /// Plante.
    dies_at: Option<Duration>,
    /// Ne s'arrête pas quand on l'arrête.
    ignores_kill: bool,
}

struct Inner {
    pending: Option<Pending>,
    /// Chemin → qui est ce fichier (« new » ou « old »).
    files: HashMap<PathBuf, &'static str>,
    launches: Vec<(PathBuf, Duration, &'static str)>,
    new_launched_at: Option<Duration>,
    new_killed: bool,
    kills: Vec<u32>,
    renames: Vec<(PathBuf, PathBuf)>,
    /// Renommages qui échouent encore (fichier tenu ouvert), par fichier d'origine.
    rename_failures: HashMap<PathBuf, u32>,
    restores: Vec<String>,
    /// Moteurs remis : (version de Scriibe, nombre de lancements à ce moment).
    engines_restored: Vec<(String, usize)>,
    old_instance_ends_at: Duration,
    launch_fails: bool,
    saved: Vec<Phase>,
}

struct Machine {
    world: Arc<FakeWorld>,
    script: Script,
    inner: Mutex<Inner>,
}

fn pending() -> Pending {
    Pending {
        phase: Phase::Attente,
        from: "0.14.0".into(),
        to: "0.14.1".into(),
        pid: None,
        date: 1,
        program: PROGRAM.into(),
        previous: PREVIOUS.into(),
        schema_change: false,
        snapshot: Some("0.14.0-vers-0.14.1-20261129-120000".into()),
        refusees: Vec::new(),
        message: None,
        reason: None,
        message_seen: false,
        quittees: Vec::new(),
        restore_staged: false,
        extra: Default::default(),
    }
}

impl Machine {
    fn new(script: Script) -> Self {
        let files = HashMap::from([(PathBuf::from(PROGRAM), "new"), (PathBuf::from(PREVIOUS), "old")]);
        Self {
            world: FakeWorld::new(),
            script,
            inner: Mutex::new(Inner {
                pending: Some(pending()),
                files,
                launches: Vec::new(),
                new_launched_at: None,
                new_killed: false,
                kills: Vec::new(),
                renames: Vec::new(),
                rename_failures: HashMap::new(),
                restores: Vec::new(),
                engines_restored: Vec::new(),
                old_instance_ends_at: Duration::ZERO,
                launch_fails: false,
                saved: Vec::new(),
            }),
        }
    }

    fn with(&self, change: impl FnOnce(&mut Inner)) {
        change(&mut self.inner.lock().unwrap());
    }

    fn now(&self) -> Duration {
        self.world.now()
    }

    /// La nouvelle version écrit dans `mise-a-jour.json` ce que son script dit, au fil du temps simulé.
    fn apply_script(&self, inner: &mut Inner) {
        let Some(launched) = inner.new_launched_at else { return };
        let since = self.now().saturating_sub(launched);
        let dead = inner.new_killed || self.script.dies_at.is_some_and(|t| since >= t);
        let Some(p) = inner.pending.as_mut().filter(|p| p.phase == Phase::Attente) else { return };
        if dead {
            return;
        }
        if p.pid.is_none() && self.script.alive_at.is_some_and(|t| since >= t) {
            p.pid = Some(NEW_PID);
        }
        if p.pid.is_some() && self.script.started_at.is_some_and(|t| since >= t) {
            p.phase = Phase::Demarree;
        }
    }

    fn watch(&self, timings: Timings, parent: Option<u32>) -> Outcome {
        Watcher { clock: &*self.world, ports: self, timings }.watch(parent)
    }

    fn file(&self, path: &str) -> Option<&'static str> {
        self.inner.lock().unwrap().files.get(Path::new(path)).copied()
    }

    fn saved(&self) -> Pending {
        self.inner.lock().unwrap().pending.clone().unwrap()
    }
}

impl Ports for Machine {
    fn pending(&self) -> Option<Pending> {
        let mut inner = self.inner.lock().unwrap();
        self.apply_script(&mut inner);
        inner.pending.clone()
    }

    fn save(&self, pending: &Pending) -> std::io::Result<()> {
        let mut inner = self.inner.lock().unwrap();
        inner.saved.push(pending.phase);
        inner.pending = Some(pending.clone());
        Ok(())
    }

    fn alive(&self, pid: u32) -> bool {
        let inner = self.inner.lock().unwrap();
        match pid {
            NEW_PID => {
                let since = inner.new_launched_at.map(|t| self.now().saturating_sub(t));
                since.is_some() && !inner.new_killed && !self.script.dies_at.zip(since).is_some_and(|(die, s)| s >= die)
            }
            OLD_PID => self.now() < inner.old_instance_ends_at,
            _ => false,
        }
    }

    fn kill(&self, pid: u32) {
        let mut inner = self.inner.lock().unwrap();
        inner.kills.push(pid);
        match pid {
            NEW_PID if !self.script.ignores_kill => inner.new_killed = true,
            OLD_PID => inner.old_instance_ends_at = self.now(),
            _ => {}
        }
    }

    fn exists(&self, path: &Path) -> bool {
        self.inner.lock().unwrap().files.contains_key(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        let mut inner = self.inner.lock().unwrap();
        inner.renames.push((from.to_path_buf(), to.to_path_buf()));
        if let Some(left) = inner.rename_failures.get_mut(from).filter(|n| **n > 0) {
            *left = left.saturating_sub(1);
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "fichier utilisé par un autre processus"));
        }
        if inner.files.contains_key(to) {
            return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "existe déjà"));
        }
        let Some(content) = inner.files.remove(from) else { return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "absent")) };
        inner.files.insert(to.to_path_buf(), content);
        Ok(())
    }

    fn remove(&self, path: &Path) {
        self.inner.lock().unwrap().files.remove(path);
    }

    fn launch(&self, program: &Path) -> std::io::Result<()> {
        let mut inner = self.inner.lock().unwrap();
        if inner.launch_fails {
            return Err(std::io::Error::other("lancement refusé"));
        }
        let content = inner.files.get(program).copied().unwrap_or("rien");
        let now = self.now();
        inner.launches.push((program.to_path_buf(), now, content));
        if content == "new" && inner.new_launched_at.is_none() {
            inner.new_launched_at = Some(now);
        }
        Ok(())
    }

    fn stage_restore(&self, snapshot: &str) -> Result<(), String> {
        self.inner.lock().unwrap().restores.push(snapshot.into());
        Ok(())
    }

    fn restore_engines(&self, version: &str) {
        let mut inner = self.inner.lock().unwrap();
        let launched = inner.launches.len();
        inner.engines_restored.push((version.to_string(), launched));
    }

    fn log(&self, message: &str) {
        self.world.log.write(message);
    }
}

fn timings() -> Timings {
    Timings {
        parent_wait: secs(30),
        first_sign_max: secs(300),
        startup: secs(90),
        stop_wait: secs(30),
        poll: Duration::from_millis(500),
        rename_attempts: 6,
        rename_delay: Duration::from_millis(250),
    }
}

fn assert_old_version_back(m: &Machine) {
    assert_eq!(m.file(PROGRAM), Some("old"), "l'ancienne version est à la place du programme");
    assert_eq!(m.file(PREVIOUS), None);
    assert_eq!(m.file("/app/scriibe.retour"), None, "la version refusée mise de côté est supprimée");
}

#[test]
fn started_in_time_the_watcher_does_nothing() {
    let m = Machine::new(Script { alive_at: Some(secs(2)), started_at: Some(secs(10)), ..Script::default() });
    assert_eq!(m.watch(timings(), None), Outcome::Started);
    let inner = m.inner.lock().unwrap();
    assert!(inner.kills.is_empty() && inner.renames.is_empty() && inner.restores.is_empty());
    assert_eq!(inner.launches.len(), 1, "seule la nouvelle version est lancée");
    drop(inner);
    assert_eq!(m.file(PROGRAM), Some("new"));
    assert!(m.now() < secs(15));
}

#[test]
fn a_slow_first_start_does_not_count_before_the_first_sign_of_life() {
    // Analyse antivirus à la première exécution : 200 s avant la première ligne de `main`, puis 60 s pour démarrer.
    let m = Machine::new(Script { alive_at: Some(secs(200)), started_at: Some(secs(260)), ..Script::default() });
    assert_eq!(m.watch(timings(), None), Outcome::Started);
    assert_eq!(m.file(PROGRAM), Some("new"));
}

#[test]
fn a_pid_never_written_brings_the_old_version_back_after_the_long_wait() {
    let m = Machine::new(Script::default());
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert!(m.now() >= secs(300) && m.now() < secs(310), "le délai du premier signe de vie, pas les 90 s : {:?}", m.now());
    assert_old_version_back(&m);
    let p = m.saved();
    assert_eq!(p.phase, Phase::Retournee);
    assert_eq!(p.refusees, vec!["0.14.1".to_string()], "la version refusée est notée : plus proposée par la vérification automatique");
    assert_eq!(p.message.as_deref(), Some("la version 0.14.1 n'a pas démarré, retour à la version 0.14.0"));
    assert_eq!(p.reason, Some(Reason::Returned));
    let inner = m.inner.lock().unwrap();
    assert_eq!(inner.launches.len(), 2);
    assert_eq!(inner.launches[1].2, "old", "l'ancienne version est relancée");
    assert!(inner.restores.is_empty(), "même schéma : pas de restauration des réglages");
    assert_eq!(inner.engines_restored, vec![("0.14.0".to_string(), 1)], "moteurs de l'ancienne version remis avant sa relance");
}

#[test]
fn a_version_that_crashes_right_away_is_given_back_at_once() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(Duration::from_millis(1500)), ..Script::default() });
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert!(m.now() < secs(5), "pas d'attente des 90 s : {:?}", m.now());
    assert_old_version_back(&m);
    assert!(m.inner.lock().unwrap().kills.is_empty(), "déjà arrêtée : rien à arrêter");
}

#[test]
fn a_version_started_too_late_is_stopped_by_its_pid_and_given_back() {
    let m = Machine::new(Script { alive_at: Some(secs(2)), started_at: Some(secs(100)), ..Script::default() });
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert!(m.now() >= secs(92) && m.now() < secs(100), "90 s après le premier signe de vie : {:?}", m.now());
    assert_eq!(m.inner.lock().unwrap().kills, vec![NEW_PID]);
    assert_old_version_back(&m);
}

#[test]
fn a_new_version_that_ignores_the_stop_is_not_replaced_under_its_feet() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), ignores_kill: true, ..Script::default() });
    let outcome = m.watch(timings(), None);
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(m.file(PROGRAM), Some("new"));
    assert_eq!(m.file(PREVIOUS), Some("old"), "rien n'est renommé tant que la nouvelle tourne");
    assert_eq!(m.saved().phase, Phase::Abandonnee);
}

#[test]
fn the_second_rename_failing_puts_the_new_version_back_and_loses_nothing() {
    // Coupure entre les deux renommages : l'ancienne ne peut pas être remise ; la nouvelle revient à sa place.
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    m.with(|i| {
        i.rename_failures.insert(PathBuf::from(PREVIOUS), u32::MAX);
    });
    let outcome = m.watch(timings(), None);
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(m.file(PROGRAM), Some("new"), "la nouvelle version est remise en place");
    assert_eq!(m.file(PREVIOUS), Some("old"), "l'ancienne n'est pas perdue");
    assert_eq!(m.file("/app/scriibe.retour"), None);
    let p = m.saved();
    assert_eq!(p.phase, Phase::Abandonnee);
    assert!(p.message.unwrap().contains("reste installée"));
    assert_eq!(p.reason, Some(Reason::ReturnFailed));
    assert!(p.refusees.is_empty(), "pas de retour fait : la version n'est pas refusée");
}

#[test]
fn a_version_left_on_purpose_still_gets_its_automatic_return_when_it_does_not_start() {
    // Relecture du lot 2, I1 : une version quittée par « revenir à » n'a pas échoué ; si on la réessaie plus tard et qu'elle ne démarre pas,
    // le filet du lot 1 joue (un retour automatique), contrairement à une version déjà retirée une fois.
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    m.with(|i| i.pending.as_mut().unwrap().quittees = vec!["0.14.1".into()]);
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert_old_version_back(&m);
    let p = m.saved();
    assert_eq!(p.reason, Some(Reason::Returned));
    assert_eq!(p.refusees, vec!["0.14.1".to_string()], "elle est refusée seulement maintenant qu'elle a échoué");
}

#[test]
fn only_one_automatic_return_per_version_then_the_user_is_told() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    m.with(|i| i.pending.as_mut().unwrap().refusees = vec!["0.14.1".into()]);
    assert_eq!(m.watch(timings(), None), Outcome::NotReturned);
    assert_eq!(m.file(PROGRAM), Some("new"), "pas de second retour");
    assert_eq!(m.file(PREVIOUS), Some("old"));
    let p = m.saved();
    assert_eq!(p.phase, Phase::Abandonnee);
    assert!(p.message.unwrap().contains("scriibe revenir"), "l'utilisateur sait comment revenir");
    assert_eq!(p.reason, Some(Reason::AlreadyReturned));
    assert_eq!(m.inner.lock().unwrap().launches.len(), 1);
    assert!(m.inner.lock().unwrap().engines_restored.is_empty(), "pas de retour : moteurs inchangés");
}

#[test]
fn a_rename_refused_because_the_file_is_held_open_is_retried_with_a_growing_delay() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    // L'antivirus tient la nouvelle version : trois refus, puis elle se laisse renommer.
    m.with(|i| {
        i.rename_failures.insert(PathBuf::from(PROGRAM), 3);
    });
    let before = m.now();
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert_old_version_back(&m);
    let renames = m.inner.lock().unwrap().renames.iter().filter(|(from, _)| from == Path::new(PROGRAM)).count();
    assert_eq!(renames, 4, "trois refus puis la réussite");
    // 0,25 + 0,5 + 1 s de délais (croissants) en plus de la surveillance.
    assert!(m.now() - before >= Duration::from_millis(3250), "{:?}", m.now());
}

#[test]
fn a_rename_that_never_works_stops_after_the_attempts_and_says_so() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    m.with(|i| {
        i.rename_failures.insert(PathBuf::from(PROGRAM), u32::MAX);
    });
    let outcome = m.watch(timings(), None);
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    let attempts = m.inner.lock().unwrap().renames.iter().filter(|(from, _)| from == Path::new(PROGRAM)).count();
    assert_eq!(attempts, 6);
    assert_eq!(m.file(PROGRAM), Some("new"));
}

#[test]
fn the_settings_snapshot_is_staged_only_when_the_schema_changed() {
    let changed = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    changed.with(|i| i.pending.as_mut().unwrap().schema_change = true);
    assert_eq!(changed.watch(timings(), None), Outcome::Returned);
    assert_eq!(changed.inner.lock().unwrap().restores, vec!["0.14.0-vers-0.14.1-20261129-120000".to_string()]);

    let same = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    assert_eq!(same.watch(timings(), None), Outcome::Returned);
    assert!(same.inner.lock().unwrap().restores.is_empty());
}

#[test]
fn a_chosen_settings_restoration_is_undone_when_the_target_version_does_not_start() {
    // Retour choisi avec « reprendre mes réglages d'alors » : la restauration programmée ne doit pas rester pour l'ancienne version, même
    // si le schéma n'a pas changé.
    let m = Machine::new(Script { alive_at: Some(secs(1)), dies_at: Some(secs(2)), ..Script::default() });
    m.with(|i| i.pending.as_mut().unwrap().restore_staged = true);
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert_eq!(m.inner.lock().unwrap().restores, vec!["0.14.0-vers-0.14.1-20261129-120000".to_string()]);
}

#[test]
fn the_new_version_is_launched_only_once_the_old_instance_has_ended() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), started_at: Some(secs(2)), ..Script::default() });
    m.with(|i| i.old_instance_ends_at = secs(5));
    assert_eq!(m.watch(timings(), Some(OLD_PID)), Outcome::Started);
    assert!(m.inner.lock().unwrap().launches[0].1 >= secs(5));
}

#[test]
fn an_old_instance_that_never_ends_is_stopped_after_the_wait() {
    let m = Machine::new(Script { alive_at: Some(secs(1)), started_at: Some(secs(2)), ..Script::default() });
    m.with(|i| i.old_instance_ends_at = secs(10_000));
    assert_eq!(m.watch(timings(), Some(OLD_PID)), Outcome::Started);
    assert_eq!(m.inner.lock().unwrap().kills, vec![OLD_PID]);
}

#[test]
fn a_new_version_that_cannot_even_be_launched_is_given_back() {
    let m = Machine::new(Script::default());
    m.with(|i| i.launch_fails = true);
    // Le lancement de l'ancienne échoue aussi (même panne) : le retour se fait quand même, les fichiers sont remis.
    assert_eq!(m.watch(timings(), None), Outcome::Returned);
    assert_old_version_back(&m);
    assert!(m.now() < secs(5));
}

#[test]
fn nothing_to_watch_without_a_waiting_update() {
    let m = Machine::new(Script::default());
    m.with(|i| i.pending = None);
    assert_eq!(m.watch(timings(), None), Outcome::Nothing);
    let m = Machine::new(Script::default());
    m.with(|i| i.pending.as_mut().unwrap().phase = Phase::Demarree);
    assert_eq!(m.watch(timings(), None), Outcome::Nothing);
    assert!(m.inner.lock().unwrap().launches.is_empty());
}

#[test]
fn a_version_that_wrote_started_just_before_the_deadline_is_not_given_back() {
    // Relecture du lot 1, M1 : `give_back` relit l'état et ne retire pas une version devenue « démarrée » entre-temps.
    let m = Machine::new(Script::default());
    m.with(|i| {
        let p = i.pending.as_mut().unwrap();
        p.pid = Some(NEW_PID);
        p.phase = Phase::Demarree;
    });
    let watcher = Watcher { clock: &*m.world, ports: &m, timings: timings() };
    assert_eq!(watcher.give_back("elle n'a pas démarré à temps"), Outcome::Started);
    assert!(m.inner.lock().unwrap().kills.is_empty(), "rien n'est arrêté");
    assert!(m.inner.lock().unwrap().renames.is_empty(), "rien n'est renommé");
}
