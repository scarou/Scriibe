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
