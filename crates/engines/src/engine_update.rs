//! Les moteurs comme **étape de la mise à jour** (docs/CADRAGE_MISES_A_JOUR.md § 4.3, R15) : l'ancienne version de Scriibe télécharge,
//! vérifie par le manifeste et essaie les **seuls moteurs en service** de la nouvelle **avant** l'échange de l'application. Si l'un
//! échoue, rien n'est basculé ni échangé, le dossier d'essai est supprimé et la page dit à quelle étape. Hors ligne, rien ne commence
//! (le téléchargement des moteurs vient avant celui de l'application).
//!
//! Un moteur à la fois, après l'arrêt de celui qui tourne (R14). La bascule (`actuels.json`) se fait juste avant l'échange de
//! l'application, et s'annule si l'échange échoue : une version de Scriibe ne tourne jamais avec d'autres moteurs que les siens.

use crate::managed::{self, EngineFile, ManagedEngine};
use crate::rollback;
use crate::runtime::Log;
use crate::trial::TrialError;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// Une seule opération sur les moteurs à la fois (bouton, mise à jour, premier démarrage, retour manuel) : `clean` supprime les dossiers
/// d'essai non gardés, ce qui effacerait celui d'une autre opération en cours. Un fil qui plante ne la bloque pas.
static OPERATION: Mutex<()> = Mutex::new(());

pub fn operation_lock() -> MutexGuard<'static, ()> {
    OPERATION.lock().unwrap_or_else(|p| p.into_inner())
}

/// Un moteur prêt : essayé dans son dossier versionné, pas encore en service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub id: String,
    pub folder: String,
    /// Le dossier en service avant la bascule (gardé, pour le retour automatique).
    pub previous: Option<String>,
}

/// Décompresse un zip vérifié dans un dossier (contenu de `root` s'il est donné).
pub type ExtractFn<'a> = &'a dyn Fn(&[u8], &Path, Option<&str>) -> Result<(), String>;

/// Ce qu'il faut à `prepare` du monde extérieur.
pub struct Io<'a> {
    /// Télécharge le zip annoncé (plafonné à sa taille) ; une erreur réseau arrête tout.
    pub fetch: &'a dyn Fn(&EngineFile) -> Result<Vec<u8>, String>,
    /// Décompresse le zip vérifié dans ce dossier (contenu de `root` s'il est donné).
    pub extract: ExtractFn<'a>,
    /// Arrête le moteur en service de ce moteur (il se relance à la demande), avant l'essai. `Err` : une dictée a commencé depuis le début
    /// de l'étape (le téléchargement dure des minutes) : rien n'est arrêté, la mise à jour est refusée et se réessaie.
    pub stop_running: &'a dyn Fn(&str) -> Result<(), String>,
    /// Essaie le programme (crochet du cycle de vie, avec les modèles configurés).
    pub trial: &'a dyn Fn(&str, &Path, &EngineFile) -> Result<(), TrialError>,
    pub log: &'a dyn Log,
}

/// Taille puis SHA-256 du zip complet, avant toute décompression.
pub fn check_zip(bytes: &[u8], file: &EngineFile) -> Result<(), String> {
    if bytes.len() as u64 != file.size {
        return Err(format!("{} : taille différente du manifeste ({} octets au lieu de {})", file.name, bytes.len(), file.size));
    }
    if Sha256::digest(bytes).as_slice() != file.sha256 {
        return Err(format!("{} : empreinte SHA-256 différente du manifeste", file.name));
    }
    Ok(())
}

/// Marque, dans un dossier versionné, ce qui a été vérifié : le SHA-256 du zip du manifeste et celui du programme décompressé.
pub const VERIFIED_FILE: &str = ".scriibe-verifie.json";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Écrit la marque d'un dossier dont le contenu vient d'un zip vérifié (taille et SHA-256 du manifeste) et décompressé par Scriibe.
pub fn mark_verified(folder: &Path, program: &str, file: &EngineFile) -> Result<(), String> {
    let bytes = std::fs::read(folder.join(program)).map_err(|e| format!("{program} illisible ({e})"))?;
    let mark = serde_json::json!({"zip": hex(&file.sha256), "programme": hex(&Sha256::digest(bytes))});
    managed::write_atomic(&folder.join(VERIFIED_FILE), mark.to_string().as_bytes()).map_err(|e| format!("marque de vérification ({e})"))
}

/// Un dossier versionné est jugé bon par son **contenu**, pas par son nom : sa marque porte le SHA-256 du zip du manifeste, et le
/// programme présent a toujours le SHA-256 relevé à la décompression. Un dossier du bon nom sans marque, ou dont le programme a changé,
/// n'est pas repris (il est retéléchargé et remplacé).
pub fn is_verified(folder: &Path, program: &str, file: &EngineFile) -> bool {
    let Some(mark) =
        std::fs::read_to_string(folder.join(VERIFIED_FILE)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    else {
        return false;
    };
    let Ok(bytes) = std::fs::read(folder.join(program)) else { return false };
    mark["zip"].as_str() == Some(hex(&file.sha256).as_str()) && mark["programme"].as_str() == Some(hex(&Sha256::digest(bytes)).as_str())
}

fn current_text(engines: &Path) -> Option<String> {
    std::fs::read_to_string(engines.join(crate::fs::CURRENT_ENGINES_FILE)).ok()
}

/// Prépare un moteur de la nouvelle version : `Ok(None)` s'il n'y a rien à faire (déjà en service, ou version quittée par un retour sous
/// cette même version de Scriibe) ; `Ok(Some)` s'il a passé l'essai dans son dossier versionné ; `Err` sinon (rien n'est basculé, le
/// dossier d'essai est supprimé).
pub fn prepare(
    engines: &Path,
    engine: &ManagedEngine,
    system: &str,
    variant: &str,
    program: &str,
    target_scriibe: &str,
    io: &Io,
) -> Result<Option<Prepared>, String> {
    prepare_inner(engines, engine, system, variant, program, target_scriibe, io, true)
}

/// Un moteur installé **à la main** (bouton de la page Installation) : même téléchargement vérifié, même essai avec les modèles
/// configurés, puis, seulement s'il a passé, bascule (`actuels.json` réécrit, `record_switch`) et nettoyage des vieux dossiers. Échec :
/// rien de basculé, dossier d'essai supprimé. Un choix explicite l'emporte sur « quitté par un retour automatique » : l'essai décide.
/// `Ok(None)` : déjà en service.
pub fn install_chosen(
    engines: &Path,
    engine: &ManagedEngine,
    system: &str,
    variant: &str,
    program: &str,
    target_scriibe: &str,
    io: &Io,
) -> Result<Option<Prepared>, String> {
    let Some(ready) = prepare_inner(engines, engine, system, variant, program, target_scriibe, io, false)? else { return Ok(None) };
    switch(engines, std::slice::from_ref(&ready))?;
    io.log.write(&format!("moteurs: {} {} mis en service à la demande de l'interface", ready.id, ready.folder));
    clean(engines, io.log);
    Ok(Some(ready))
}

#[allow(clippy::too_many_arguments)]
fn prepare_inner(
    engines: &Path,
    engine: &ManagedEngine,
    system: &str,
    variant: &str,
    program: &str,
    target_scriibe: &str,
    io: &Io,
    honor_refusal: bool,
) -> Result<Option<Prepared>, String> {
    let id = engine.id.as_str();
    let file = engine.file(system, variant).ok_or_else(|| format!("{id} : pas de fichier {system} {variant} dans le manifeste"))?;
    let folder = managed::folder_name(&engine.version, variant).ok_or_else(|| format!("{id} : version illisible"))?;
    let current = managed::current_folder(current_text(engines).as_deref(), id);
    if current.as_deref() == Some(folder.as_str()) {
        return Ok(None);
    }
    if honor_refusal && rollback::read_state(engines, id).is_refused(&folder, target_scriibe) {
        io.log.write(&format!("mise à jour: {id} {folder} quitté par un retour automatique sous cette version : moteur actuel gardé"));
        return Ok(None);
    }
    let fail = |e: String| format!("{id} {} : {e}", engine.version);
    let target = managed::version_folder(engines, id, &engine.version, variant).ok_or_else(|| fail("dossier refusé".into()))?;
    let stage = engines.join(id).join(format!(".essai-{folder}"));
    // Un dossier déjà là n'est repris que si son contenu est vérifié (marque + programme inchangé), pas à son nom.
    let kept = is_verified(&target, program, file);
    // Un dossier vérifié (gardé d'avant) est essayé tel quel ; sinon téléchargé, vérifié, décompressé dans un dossier d'essai.
    let tried: PathBuf = if kept {
        target.clone()
    } else {
        let _ = std::fs::remove_dir_all(&stage);
        let bytes = (io.fetch)(file).map_err(fail)?;
        check_zip(&bytes, file).map_err(fail)?;
        std::fs::create_dir_all(&stage).map_err(|e| fail(format!("dossier d'essai ({e})")))?;
        let unpacked = (io.extract)(&bytes, &stage, file.root.as_deref())
            .and_then(|()| stage.join(program).exists().then_some(()).ok_or_else(|| format!("{program} absent du zip")))
            .and_then(|()| mark_verified(&stage, program, file));
        if let Err(e) = unpacked {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(fail(e));
        }
        stage.clone()
    };
    if let Err(e) = (io.stop_running)(id) {
        if !kept {
            let _ = std::fs::remove_dir_all(&stage);
        }
        return Err(fail(e));
    }
    io.log.write(&format!("mise à jour: essai de {id} {folder}"));
    if let Err(e) = (io.trial)(id, &tried.join(program), file) {
        io.log.write(&format!("mise à jour: {id} {folder} : {e}"));
        if !kept {
            let _ = std::fs::remove_dir_all(&stage);
        }
        return Err(fail(e.to_string()));
    }
    if !kept {
        let _ = std::fs::remove_dir_all(&target);
        managed::rename_dir_retried(&stage, &target).map_err(|e| {
            let _ = std::fs::remove_dir_all(&stage);
            fail(format!("rangement du dossier impossible ({e})"))
        })?;
    }
    io.log.write(&format!("mise à jour: {id} {folder} a passé l'essai"));
    Ok(Some(Prepared { id: id.to_string(), folder, previous: current }))
}

// --- Retour manuel d'un moteur (lot 4, tâche 4) ---

/// Les messages du retour manuel, **avec leurs valeurs** : la page les reconnaît par ces modèles (`langues/en/interface.json`, même texte).
pub const NO_PREVIOUS: &str = "{engine} : aucune version précédente gardée";
pub const BACK_REFUSED: &str = "{engine} {previous} ne passe pas l'essai ({why}) : pas de retour, {current} reste en service";
pub const BACK_CHANGED: &str = "{engine} a changé pendant l'essai : pas de retour";

/// Le dossier précédent que le retour manuel peut rétablir : celui que `etat.json` garde, différent de celui en service, au nom de dossier
/// de Scriibe, et dont le programme est encore là. `None` : pas de bouton.
pub fn previous_folder(engines: &Path, id: &str, program: &str) -> Option<String> {
    let current = managed::current_folder(current_text(engines).as_deref(), id)?;
    let previous = rollback::read_state(engines, id).previous?;
    (previous != current && is_engine_folder(&previous) && engines.join(id).join(&previous).join(program).is_file()).then_some(previous)
}

/// Ce que le retour manuel rend : le dossier quitté et le dossier rétabli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoneBack {
    pub from: String,
    pub to: String,
}

/// Ce qu'il faut au retour manuel du monde extérieur.
pub struct BackIo<'a> {
    /// Arrête le moteur en service (il se relance à la demande), avant l'essai ; `Err` : une dictée est en cours, rien n'est fait.
    pub stop_running: &'a dyn Fn(&str) -> Result<(), String>,
    /// Essaie le programme précédent (cycle de vie du moteur, **avec les modèles réellement configurés** depuis : § 5).
    pub trial: &'a dyn Fn(&Path) -> Result<(), TrialError>,
    pub log: &'a dyn Log,
}

/// Retour **manuel** d'un moteur géré à la version précédente gardée (§ 4.3, lot 4) : même essai que la bascule, sur ce programme-là ; s'il
/// ne passe pas (par exemple parce qu'il ne lit plus le modèle choisi depuis), rien ne change et le message dit pourquoi. Réussi :
/// `actuels.json` réécrit, la version quittée devient la précédente (`record_switch` : on peut y retourner), aucun dossier supprimé.
/// Le dossier précédent n'a pas besoin de la marque de vérification (`is_verified`) : il a déjà été en service et c'est l'essai qui
/// décide. Le moteur se relance à la prochaine dictée, jamais au milieu d'une.
pub fn go_back(engines: &Path, id: &str, label: &str, program: &str, io: &BackIo) -> Result<GoneBack, String> {
    let current = managed::current_folder(current_text(engines).as_deref(), id);
    let previous = previous_folder(engines, id, program).ok_or_else(|| NO_PREVIOUS.replace("{engine}", label))?;
    let current = current.ok_or_else(|| NO_PREVIOUS.replace("{engine}", label))?;
    let (version_now, version_before) = (managed::describe_folder(&current).0, managed::describe_folder(&previous).0);
    (io.stop_running)(id)?;
    io.log.write(&format!("moteurs: retour manuel de {id} {current} à {previous} : essai"));
    let program_path = engines.join(id).join(&previous).join(program);
    if let Err(e) = (io.trial)(&program_path) {
        io.log.write(&format!("moteurs: retour manuel de {id} à {previous} refusé : {e}"));
        return Err(BACK_REFUSED
            .replace("{engine}", label)
            .replace("{previous}", &version_before)
            .replace("{why}", &e.to_string())
            .replace("{current}", &version_now));
    }
    let _files = managed::files_lock();
    // Un bouton ou une mise à jour a pu changer le moteur en service pendant l'essai : rien n'est écrit sur un état périmé.
    if managed::current_folder(current_text(engines).as_deref(), id).as_deref() != Some(current.as_str()) {
        return Err(BACK_CHANGED.replace("{engine}", label));
    }
    managed::write_current_locked(engines, id, &previous).map_err(|e| format!("{label} : retour impossible ({e})"))?;
    let _ = rollback::record_switch_locked(engines, id, Some(&current));
    io.log.write(&format!("moteurs: {id} {previous} remis en service à la demande de l'interface (quitté : {current})"));
    Ok(GoneBack { from: current, to: previous })
}

// --- Mise en service des moteurs au premier démarrage (lot 4, tâche 3) ---

/// `premier-demarrage.json` : où en est la mise en service des moteurs **au premier démarrage** d'une version venue d'une mise à jour sans
/// étape des moteurs (0.15 ou avant). `{"version": "0.16.1", "etat": "attente" | "fait" | "rate", "message": "…"}`. Une seule fois par
/// version : `fait` et `rate` ne se rejouent pas ; `attente` (réseau absent, dictée en cours) se réessaie au démarrage suivant.
pub const FIRST_START_FILE: &str = "premier-demarrage.json";

/// Le message d'un essai raté au premier démarrage, **avec sa valeur** : la page le reconnaît par ce modèle (`langues/en/interface.json`, même
/// texte).
pub const FIRST_START_NOTICE: &str =
    "Au premier démarrage, les moteurs n'ont pas pu être mis en service ({why}) : les moteurs actuels sont gardés, les boutons de programmes ci-dessous les installent à la main";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirstStartState {
    Waiting,
    Done,
    Failed(String),
}

fn read_first_start(engines: &Path) -> Option<(String, FirstStartState)> {
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(engines.join(FIRST_START_FILE)).ok()?).ok()?;
    let version = value["version"].as_str()?.to_string();
    let state = match value["etat"].as_str()? {
        "attente" => FirstStartState::Waiting,
        "fait" => FirstStartState::Done,
        "rate" => FirstStartState::Failed(value["message"].as_str().unwrap_or("raison inconnue").to_string()),
        _ => return None,
    };
    Some((version, state))
}

fn write_first_start(engines: &Path, version: &str, state: &FirstStartState) -> std::io::Result<()> {
    let _files = managed::files_lock();
    let (name, message) = match state {
        FirstStartState::Waiting => ("attente", None),
        FirstStartState::Done => ("fait", None),
        FirstStartState::Failed(why) => ("rate", Some(why.as_str())),
    };
    let mut value = serde_json::json!({"version": version, "etat": name});
    if let Some(message) = message {
        value["message"] = message.into();
    }
    std::fs::create_dir_all(engines)?;
    managed::write_atomic(&engines.join(FIRST_START_FILE), value.to_string().as_bytes())
}

/// Une version venue de `from` a-t-elle pu mettre les moteurs en service par sa mise à jour ? Non avant la 0.16.0 (la mise à jour n'avait
/// pas l'étape des moteurs) ; un numéro illisible est traité comme « non » (la mise en service est sans danger : un moteur déjà en service
/// n'est ni téléchargé ni touché).
pub fn lacked_engine_step(from: &str) -> bool {
    let mut parts = from.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u64>().ok());
    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
        (Some(major), Some(minor), Some(_)) => (major, minor) < (0, 16),
        _ => true,
    }
}

/// Note, au premier démarrage d'une version venue d'une mise à jour, que les moteurs en service doivent être mis en service à un moment
/// inactif. Sans effet si cette version l'a déjà fait (ou raté) : une seule fois par version.
pub fn expect_first_start(engines: &Path, scriibe: &str, from: &str) -> std::io::Result<bool> {
    if !lacked_engine_step(from) || read_first_start(engines).is_some_and(|(version, _)| version == scriibe) {
        return Ok(false);
    }
    write_first_start(engines, scriibe, &FirstStartState::Waiting)?;
    Ok(true)
}

/// La mise en service du premier démarrage de cette version reste-t-elle à faire ?
pub fn first_start_due(engines: &Path, scriibe: &str) -> bool {
    read_first_start(engines).is_some_and(|(version, state)| version == scriibe && state == FirstStartState::Waiting)
}

/// Ce que la page Installation dit d'une mise en service ratée au premier démarrage de cette version (`None` : rien à dire).
pub fn first_start_notice(engines: &Path, scriibe: &str) -> Option<String> {
    match read_first_start(engines) {
        Some((version, FirstStartState::Failed(why))) if version == scriibe => Some(FIRST_START_NOTICE.replace("{why}", &why)),
        _ => None,
    }
}

/// Un moteur en service à mettre en service : celui du manifeste, sa variante, le nom de son programme.
pub struct Wanted<'a> {
    pub engine: &'a ManagedEngine,
    pub variant: String,
    pub program: String,
}

/// Le résultat d'une mise en service au premier démarrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirstStart {
    /// Rien à faire (pas attendue, ou déjà faite / ratée pour cette version).
    NotDue,
    /// Une dictée est en cours : à réessayer plus tard, rien n'est noté.
    Busy,
    /// Réseau injoignable : rien n'est noté, nouvel essai au démarrage suivant.
    Offline(String),
    /// Un essai a échoué : moteurs actuels gardés, la raison est notée pour la page, pas de nouvel essai pour cette version.
    Failed(String),
    /// Mis en service (liste vide : ils l'étaient déjà).
    Done(Vec<Prepared>),
}

/// Télécharge, vérifie par le manifeste et essaie les moteurs en service **comme la mise à jour** (`prepare`), puis les bascule tous
/// ensemble (aucun n'est basculé si un seul échoue, comme à la mise à jour). L'appelant ne la lance qu'à un moment inactif ; `Io` refuse
/// de toute façon d'arrêter un moteur pendant une dictée.
pub fn first_start(engines: &Path, scriibe: &str, system: &str, wanted: &[Wanted], io: &Io) -> FirstStart {
    if !first_start_due(engines, scriibe) {
        return FirstStart::NotDue;
    }
    // Ce qui arrête l'étape sans que le moteur soit en cause (réseau, dictée en cours) se réessaie ; un essai raté ne se rejoue pas.
    let offline = std::cell::RefCell::new(None::<String>);
    let busy = std::cell::Cell::new(false);
    let fetch = |file: &EngineFile| (io.fetch)(file).inspect_err(|e| *offline.borrow_mut() = Some(e.clone()));
    let stop = |id: &str| (io.stop_running)(id).inspect_err(|_| busy.set(true));
    let wrapped = Io { fetch: &fetch, extract: io.extract, stop_running: &stop, trial: io.trial, log: io.log };
    let mut prepared = Vec::new();
    for w in wanted {
        match prepare(engines, w.engine, system, &w.variant, &w.program, scriibe, &wrapped) {
            Ok(Some(ready)) => prepared.push(ready),
            Ok(None) => {}
            Err(why) => {
                if busy.get() {
                    return FirstStart::Busy;
                }
                if let Some(network) = offline.borrow_mut().take() {
                    io.log.write(&format!("moteurs: mise en service au premier démarrage repoussée ({network})"));
                    return FirstStart::Offline(network);
                }
                io.log.write(&format!("moteurs: mise en service au premier démarrage refusée : {why}"));
                let _ = write_first_start(engines, scriibe, &FirstStartState::Failed(why.clone()));
                return FirstStart::Failed(why);
            }
        }
    }
    if !prepared.is_empty() {
        if let Err(why) = switch(engines, &prepared) {
            let _ = write_first_start(engines, scriibe, &FirstStartState::Failed(why.clone()));
            return FirstStart::Failed(why);
        }
        for p in &prepared {
            io.log.write(&format!("moteurs: {} {} mis en service au premier démarrage", p.id, p.folder));
        }
        clean(engines, io.log);
    }
    let _ = write_first_start(engines, scriibe, &FirstStartState::Done);
    FirstStart::Done(prepared)
}

/// Le contenu d'`actuels.json` et d'`etat.json` avant une bascule, pour l'annuler (`None` : pas de fichier).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undo(Option<String>, Option<String>);

impl Undo {
    /// L'état des moteurs tel qu'il est (mise à jour sans bascule : la version qui s'en va garde ces moteurs-là).
    pub fn capture(engines: &Path) -> Undo {
        Undo(current_text(engines), std::fs::read_to_string(engines.join(rollback::STATE_FILE)).ok())
    }
}

/// Bascule les moteurs prêts (juste avant l'échange de l'application) : `actuels.json` réécrit, état du retour automatique remis à zéro.
pub fn switch(engines: &Path, prepared: &[Prepared]) -> Result<Undo, String> {
    let _files = managed::files_lock();
    let before = current_text(engines);
    let state = std::fs::read_to_string(engines.join(rollback::STATE_FILE)).ok();
    for p in prepared {
        if let Err(e) = managed::write_current_locked(engines, &p.id, &p.folder) {
            undo_locked(engines, Undo(before, state));
            return Err(format!("bascule de {} impossible ({e})", p.id));
        }
    }
    for p in prepared {
        let _ = rollback::record_switch_locked(engines, &p.id, p.previous.as_deref());
    }
    Ok(Undo(before, state))
}

/// Annule une bascule (l'échange de l'application a échoué) : `actuels.json` redevient ce qu'il était.
pub fn undo(engines: &Path, undo: Undo) {
    let _files = managed::files_lock();
    undo_locked(engines, undo);
}

fn undo_locked(engines: &Path, undo: Undo) {
    for (name, text) in [(crate::fs::CURRENT_ENGINES_FILE, undo.0), (rollback::STATE_FILE, undo.1)] {
        let path = engines.join(name);
        match text {
            Some(text) => {
                let _ = managed::write_atomic(&path, text.as_bytes());
            }
            None => {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

/// `avant-mise-a-jour.json` : les moteurs de la version de Scriibe qui vient d'être mise de côté (contenu d'`actuels.json` et d'`etat.json`
/// d'avant la bascule). « Revenir » et le veilleur, qui remettent cette version, remettent aussi ses moteurs : sinon elle tournerait avec
/// ceux de la version quittée (R15).
pub const BEFORE_FILE: &str = "avant-mise-a-jour.json";

/// Note les moteurs de la version `scriibe` qui s'en va (après un échange réussi, sauf réinstallation).
pub fn remember(engines: &Path, scriibe: &str, before: &Undo) -> std::io::Result<()> {
    let value = serde_json::json!({"version": scriibe, "actuels": before.0, "etat": before.1});
    std::fs::create_dir_all(engines)?;
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    managed::write_atomic(&engines.join(BEFORE_FILE), text.as_bytes())
}

fn read_before(engines: &Path) -> Option<(String, Undo)> {
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(engines.join(BEFORE_FILE)).ok()?).ok()?;
    let text = |key: &str| value[key].as_str().map(str::to_string);
    Some((text("version")?, Undo(text("actuels"), text("etat"))))
}

/// Retour de Scriibe à la version `scriibe` (« Revenir », veilleur) : remet ses moteurs s'ils ont été notés pour elle. Rend vrai s'il l'a
/// fait. Une version notée pour une autre version de Scriibe n'est pas touchée : les moteurs actuels restent (mise à jour sans bascule).
pub fn restore_for(engines: &Path, scriibe: &str, log: &dyn Log) -> bool {
    match read_before(engines) {
        Some((version, before)) if version == scriibe => {
            undo(engines, before);
            let _ = std::fs::remove_file(engines.join(BEFORE_FILE));
            log.write(&format!("retour: moteurs de la version {scriibe} remis"));
            true
        }
        _ => false,
    }
}

/// Les dossiers versionnés d'un moteur à garder (D5) : celui en service, le précédent (retour automatique) et celui de la version de
/// Scriibe mise de côté (« Revenir »). En pratique deux : la version actuelle et la précédente.
pub fn kept_folders(engines: &Path, id: &str) -> Vec<String> {
    let mut kept = Vec::new();
    let before = read_before(engines).and_then(|(_, b)| managed::current_folder(b.0.as_deref(), id));
    let candidates = [managed::current_folder(current_text(engines).as_deref(), id), rollback::read_state(engines, id).previous, before];
    for folder in candidates.into_iter().flatten() {
        if !kept.contains(&folder) {
            kept.push(folder);
        }
    }
    kept
}

/// Les variantes que Scriibe sait ranger (celles du manifeste) : un dossier d'une autre variante n'est pas de Scriibe.
const VARIANTS: [&str; 4] = ["cpu", "vulkan", "metal", "cuda"];

/// `b12859` (llama.cpp, whisper.cpp) ou `v1.9.5` : la version d'un moteur de Scriibe.
fn is_engine_version(text: &str) -> bool {
    let digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    match text.strip_prefix('b') {
        Some(build) => digits(build),
        None => text.strip_prefix('v').is_some_and(|v| v.split('.').all(digits)),
    }
}

/// Un dossier versionné **tel que Scriibe le range** (`b12859-vulkan`, `v1.9.5-cpu`) : version et variante connues, pas seulement
/// « un mot, un tiret, des minuscules » (un dossier de l'utilisateur comme `modeles-fr` n'en est pas un).
pub fn is_engine_folder(name: &str) -> bool {
    match name.rsplit_once('-') {
        Some((version, variant)) => is_engine_version(version) && VARIANTS.contains(&variant),
        None => false,
    }
}

/// Un dossier d'essai de Scriibe (`.essai-b12859-vulkan`) : le préfixe seul ne suffit pas.
fn is_trial_folder(name: &str) -> bool {
    name.strip_prefix(".essai-").is_some_and(is_engine_folder)
}

/// Nettoyage après une bascule réussie (D5, au premier démarrage de la nouvelle version) : dans chaque `engines/<id>/` **des moteurs
/// connus**, supprime les dossiers versionnés de Scriibe qui ne sont pas à garder (`kept_folders`) et ses dossiers d'essai restés
/// (`.essai-<dossier versionné>`). Ne touche ni aux fichiers (moteur rangé avant les moteurs gérés), ni à un dossier dont le nom n'est pas
/// exactement celui d'un dossier de Scriibe, ni à un moteur sans dossier en service. Rend ce qui a été supprimé.
pub fn clean(engines: &Path, log: &dyn Log) -> Vec<PathBuf> {
    let mut removed = Vec::new();
    for (id, _) in managed::KNOWN_ENGINES {
        let Ok(entries) = std::fs::read_dir(engines.join(id)) else { continue };
        // Aucun dossier en service pour ce moteur : rien n'est sûr, rien n'est supprimé.
        if managed::current_folder(current_text(engines).as_deref(), id).is_none() {
            continue;
        }
        let kept = kept_folders(engines, id);
        for entry in entries.flatten() {
            let path = entry.path();
            // Lien symbolique ou fichier : jamais suivi ni supprimé.
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if (is_trial_folder(&name) || is_engine_folder(&name)) && !kept.contains(&name) {
                match std::fs::remove_dir_all(&path) {
                    Ok(()) => removed.push(path),
                    Err(e) => log.write(&format!("nettoyage: {} non supprimé ({e})", path.display())),
                }
            }
        }
    }
    if !removed.is_empty() {
        let names: Vec<String> = removed.iter().map(|p| p.display().to_string()).collect();
        log.write(&format!("nettoyage: anciennes versions des moteurs supprimées ({})", names.join(", ")));
    }
    removed
}
