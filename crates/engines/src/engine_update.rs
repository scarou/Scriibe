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
    /// Arrête le moteur en service de ce moteur (il se relance à la demande), avant l'essai.
    pub stop_running: &'a dyn Fn(&str),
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
    let id = engine.id.as_str();
    let file = engine.file(system, variant).ok_or_else(|| format!("{id} : pas de fichier {system} {variant} dans le manifeste"))?;
    let folder = managed::folder_name(&engine.version, variant).ok_or_else(|| format!("{id} : version illisible"))?;
    let current = managed::current_folder(current_text(engines).as_deref(), id);
    if current.as_deref() == Some(folder.as_str()) {
        return Ok(None);
    }
    if rollback::read_state(engines, id).is_refused(&folder, target_scriibe) {
        io.log.write(&format!("mise à jour: {id} {folder} quitté par un retour automatique sous cette version : moteur actuel gardé"));
        return Ok(None);
    }
    let fail = |e: String| format!("{id} {} : {e}", engine.version);
    let target = managed::version_folder(engines, id, &engine.version, variant).ok_or_else(|| fail("dossier refusé".into()))?;
    let stage = engines.join(id).join(format!(".essai-{folder}"));
    let kept = target.join(program).exists();
    // Un dossier déjà là (gardé d'avant) est essayé tel quel ; sinon téléchargé, vérifié, décompressé dans un dossier d'essai.
    let tried: PathBuf = if kept {
        target.clone()
    } else {
        let _ = std::fs::remove_dir_all(&stage);
        let bytes = (io.fetch)(file).map_err(fail)?;
        check_zip(&bytes, file).map_err(fail)?;
        std::fs::create_dir_all(&stage).map_err(|e| fail(format!("dossier d'essai ({e})")))?;
        let unpacked = (io.extract)(&bytes, &stage, file.root.as_deref())
            .and_then(|()| stage.join(program).exists().then_some(()).ok_or_else(|| format!("{program} absent du zip")));
        if let Err(e) = unpacked {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(fail(e));
        }
        stage.clone()
    };
    (io.stop_running)(id);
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
        std::fs::rename(&stage, &target).map_err(|e| {
            let _ = std::fs::remove_dir_all(&stage);
            fail(format!("rangement du dossier impossible ({e})"))
        })?;
    }
    io.log.write(&format!("mise à jour: {id} {folder} a passé l'essai"));
    Ok(Some(Prepared { id: id.to_string(), folder, previous: current }))
}

/// Le contenu d'`actuels.json` et d'`etat.json` avant une bascule, pour l'annuler (`None` : pas de fichier).
pub struct Undo(Option<String>, Option<String>);

/// Bascule les moteurs prêts (juste avant l'échange de l'application) : `actuels.json` réécrit, état du retour automatique remis à zéro.
pub fn switch(engines: &Path, prepared: &[Prepared]) -> Result<Undo, String> {
    let before = current_text(engines);
    let state = std::fs::read_to_string(engines.join(rollback::STATE_FILE)).ok();
    for p in prepared {
        if let Err(e) = managed::write_current(engines, &p.id, &p.folder) {
            undo(engines, Undo(before, state));
            return Err(format!("bascule de {} impossible ({e})", p.id));
        }
    }
    for p in prepared {
        let _ = rollback::record_switch(engines, &p.id, p.previous.as_deref());
    }
    Ok(Undo(before, state))
}

/// Annule une bascule (l'échange de l'application a échoué) : `actuels.json` redevient ce qu'il était.
pub fn undo(engines: &Path, undo: Undo) {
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
