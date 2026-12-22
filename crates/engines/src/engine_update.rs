//! Les moteurs comme **étape de la mise à jour** : l'ancienne version de Scriibe télécharge,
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

/// `operation_lock` sans attendre : `None` si une autre opération (installation, essai, mise à jour) tient le verrou. Pour ce qui doit
/// refuser tout de suite plutôt que d'attendre un téléchargement de plusieurs minutes (désinstaller).
pub fn try_operation_lock() -> Option<MutexGuard<'static, ()>> {
    match OPERATION.try_lock() {
        Ok(guard) => Some(guard),
        Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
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

/// Marque, dans un dossier versionné, ce qui a été vérifié : le SHA-256 du zip du manifeste, celui du programme décompressé et, depuis
/// la 0.27, la taille et le SHA-256 de **chaque fichier** du dossier (chemin relatif, `/` partout). Une ancienne marque (sans `fichiers`)
/// reste acceptée : `verify_folder` la réécrit au nouveau format au premier lancement réussi.
pub const VERIFIED_FILE: &str = ".scriibe-verifie.json";

/// Un fichier trouvé en plus dans un dossier marqué le rend suspect s'il est exécutable.
fn is_executable_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".exe", ".dll", ".dylib", ".so", ".bat", ".cmd", ".sh", ".ps1"].iter().any(|e| lower.ends_with(e)) || lower.contains(".so.")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hash_file(path: &Path) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hasher)?;
    Ok(hex(&hasher.finalize()))
}

type FileSums = std::collections::BTreeMap<String, (u64, String)>;

/// Tous les fichiers du dossier : `chemin relatif -> (taille, SHA-256)`. Un lien symbolique est noté par sa cible (jamais suivi).
fn folder_files(folder: &Path) -> Result<FileSums, String> {
    fn walk(dir: &Path, base: &Path, out: &mut FileSums) -> Result<(), String> {
        let entries = std::fs::read_dir(dir).map_err(|e| format!("{} illisible ({e})", dir.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(base).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            if rel == VERIFIED_FILE {
                continue;
            }
            let kind = entry.file_type().map_err(|e| format!("{rel} illisible ({e})"))?;
            if kind.is_symlink() {
                let target = std::fs::read_link(&path).map(|t| t.to_string_lossy().into_owned()).unwrap_or_default();
                out.insert(rel, (0, format!("lien:{target}")));
            } else if kind.is_dir() {
                walk(&path, base, out)?;
            } else {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let sum = hash_file(&path).map_err(|e| format!("{rel} illisible ({e})"))?;
                out.insert(rel, (size, sum));
            }
        }
        Ok(())
    }
    let mut out = FileSums::new();
    walk(folder, folder, &mut out)?;
    Ok(out)
}

fn files_json(files: &FileSums) -> serde_json::Value {
    serde_json::Value::Object(
        files.iter().map(|(k, (size, sum))| (k.clone(), serde_json::json!({"taille": size, "sha256": sum}))).collect(),
    )
}

/// Écrit la marque d'un dossier dont le contenu vient d'un zip vérifié (taille et SHA-256 du manifeste) et décompressé par Scriibe.
pub fn mark_verified(folder: &Path, program: &str, file: &EngineFile) -> Result<(), String> {
    let program_sum = hash_file(&folder.join(program)).map_err(|e| format!("{program} illisible ({e})"))?;
    write_mark(folder, &hex(&file.sha256), &program_sum)
}

fn write_mark(folder: &Path, zip: &str, program_sum: &str) -> Result<(), String> {
    let files = folder_files(folder)?;
    let mark = serde_json::json!({"zip": zip, "programme": program_sum, "fichiers": files_json(&files)});
    managed::write_atomic(&folder.join(VERIFIED_FILE), mark.to_string().as_bytes()).map_err(|e| format!("marque de vérification ({e})"))
}

fn read_mark(folder: &Path) -> Option<serde_json::Value> {
    std::fs::read_to_string(folder.join(VERIFIED_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok())
}

/// Le contrôle de **tous les fichiers** d'une marque au nouveau format : chaque fichier noté a toujours sa taille et sa somme, et aucun
/// fichier exécutable n'a été ajouté.
fn check_all_files(folder: &Path, mark: &serde_json::Value) -> Result<(), String> {
    let noted = mark["fichiers"].as_object().ok_or("marque sans liste de fichiers")?;
    let now = folder_files(folder)?;
    for (rel, entry) in noted {
        match now.get(rel) {
            Some((size, sum)) if Some(*size) == entry["taille"].as_u64() && Some(sum.as_str()) == entry["sha256"].as_str() => {}
            Some(_) => return Err(format!("{rel} a changé")),
            None => return Err(format!("{rel} a disparu")),
        }
    }
    for rel in now.keys() {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        if !noted.contains_key(rel) && is_executable_name(name) {
            return Err(format!("{rel} a été ajouté"));
        }
    }
    Ok(())
}

/// Un dossier versionné est jugé bon par son **contenu**, pas par son nom : sa marque porte le SHA-256 du zip du manifeste, le programme
/// présent a toujours le SHA-256 relevé à la décompression, et, avec une marque au nouveau format, tous les fichiers sont intacts. Un
/// dossier du bon nom sans marque, ou modifié, n'est pas repris (il est retéléchargé et remplacé).
pub fn is_verified(folder: &Path, program: &str, file: &EngineFile) -> bool {
    let Some(mark) = read_mark(folder) else { return false };
    let Ok(program_sum) = hash_file(&folder.join(program)) else { return false };
    mark["zip"].as_str() == Some(hex(&file.sha256).as_str())
        && mark["programme"].as_str() == Some(program_sum.as_str())
        && (mark.get("fichiers").is_none() || check_all_files(folder, &mark).is_ok())
}

/// Un dossier dont la marque porte la liste des fichiers et dont le programme et tous les fichiers sont intacts : sain, même si la
/// somme du zip du manifeste courant n'est plus celle de la marque (la CI des moteurs reconstruit les zips à chaque Release : une
/// version gardée, installée par une Release précédente, était refusée « modifiée » alors qu'elle était intacte, essai du 15/12, D5).
fn is_intact(folder: &Path, program: &str) -> bool {
    let Some(mark) = read_mark(folder) else { return false };
    if mark.get("fichiers").is_none() {
        return false;
    }
    let Ok(program_sum) = hash_file(&folder.join(program)) else { return false };
    mark["programme"].as_str() == Some(program_sum.as_str()) && check_all_files(folder, &mark).is_ok()
}

/// Le message d'un moteur modifié depuis son installation, **avec ses valeurs** : la page le reconnaît par ce modèle
/// (`langues/en/interface.json`, même texte).
pub const MODIFIED: &str =
    "{engine} {version} a été modifié depuis son installation : réinstalle-le ({carte:install-etat-de-linstallation})";

/// Le morceau fixe de `MODIFIED` : un message qui le contient (seul ou dans « Collé sans mise au propre (…) ») propose « Réinstaller ».
pub const MODIFIED_MARKER: &str = "a été modifié depuis son installation";

/// Contrôle avant le lancement d'un moteur **géré** (au démarrage du serveur, pas à chaque dictée). Un dossier **versionné** sans marque
/// (supprimée, illisible, ou installé par la 0.16.0, d'avant les marques) est **refusé** ; « Réinstaller » le répare. Seul l'ancien
/// rangement (`engines/<id>/`) n'est pas jugé ; une ancienne marque est acceptée si le programme est conforme, puis réécrite au nouveau format ; une
/// marque au nouveau format exige tous les fichiers intacts et aucun exécutable ajouté. `Err` : le message à montrer.
pub fn verify_folder(folder: &Path, program: &str, label: &str) -> Result<(), String> {
    let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let version = managed::describe_folder(&name).0;
    let modified = || MODIFIED.replace("{engine}", label).replace("{version}", &version);
    let Some(mark) = read_mark(folder) else {
        // Un dossier versionné par Scriibe a toujours sa marque (`is_verified` l'exige à l'installation) : sans marque (supprimée,
        // illisible), rien ne prouve son contenu. Seul l'ancien rangement (`engines/<id>/`, sans nom versionné) reste non jugé.
        return if is_engine_folder(&name) { Err(modified()) } else { Ok(()) };
    };
    let Ok(program_sum) = hash_file(&folder.join(program)) else { return Err(modified()) };
    if mark["programme"].as_str() != Some(program_sum.as_str()) {
        return Err(modified());
    }
    if mark.get("fichiers").is_some() {
        return check_all_files(folder, &mark).map_err(|_| modified());
    }
    if let Some(zip) = mark["zip"].as_str() {
        let _ = write_mark(folder, zip, &program_sum);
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

// --- Installer à côté, mettre en service, choix de l'utilisateur (C3, tâche 3) ---

/// Marge de la place disque (§ 4.5) : le zip (en mémoire ou en `.part`), sa décompression et un reste.
const SPACE_MARGIN: u64 = 200 * 1024 * 1024;

/// Place libre exigée avant un téléchargement : trois fois le zip + 200 Mo.
pub fn needed_space(zip_size: u64) -> u64 {
    zip_size.saturating_mul(3).saturating_add(SPACE_MARGIN)
}

/// Le message d'une place insuffisante, **avec ses valeurs** (`langues/en/interface.json`, même texte). Tailles en Mo, arrondies au-dessus
/// pour la place nécessaire et au-dessous pour la place libre : le message ne promet jamais plus que le disque n'a.
pub const NO_SPACE: &str = "Place insuffisante : {need} Mo nécessaires, {free} Mo libres";

/// Où en est une version après « Installer ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallState {
    /// C'est la version en service : rien n'est téléchargé ni touché.
    InService,
    /// Déjà installée et vérifiée : rien n'est téléchargé.
    AlreadyInstalled,
    /// Téléchargée, vérifiée et rangée à côté.
    Installed,
}

/// Installe une version **à côté** des autres, sans la mettre en service (§ 4.3) : place libre contrôlée, zip téléchargé, taille et SHA-256
/// du manifeste vérifiés **avant** toute décompression, décompression dans un dossier d'essai, marque de tous les fichiers, puis seulement
/// renommage en dossier versionné. Aucun dossier en service, précédent ou mis de côté n'est jamais touché ni remplacé : une erreur, où
/// qu'elle survienne, ne laisse que le dossier d'essai, supprimé. Réussi, la version devient « installée » (`etat.json`, une seule : la
/// précédente « installée » est supprimée par le nettoyage).
pub fn install_beside(
    engines: &Path,
    engine: &ManagedEngine,
    system: &str,
    variant: &str,
    program: &str,
    free_space: &dyn Fn(&Path) -> Option<u64>,
    io: &Io,
) -> Result<InstallState, String> {
    let id = engine.id.as_str();
    let fail = |e: String| format!("{id} {} : {e}", engine.version);
    let file = engine.file(system, variant).ok_or_else(|| format!("{id} : pas de fichier {system} {variant} dans le manifeste"))?;
    let folder = managed::folder_name(&engine.version, variant).ok_or_else(|| format!("{id} : version illisible"))?;
    let current = managed::current_folder(current_text(engines).as_deref(), id);
    if current.as_deref() == Some(folder.as_str()) {
        return Ok(InstallState::InService);
    }
    let target = managed::version_folder(engines, id, &engine.version, variant).ok_or_else(|| fail("dossier refusé".into()))?;
    let state = rollback::read_state(engines, id);
    if is_verified(&target, program, file) || is_intact(&target, program) {
        if state.previous.as_deref() != Some(folder.as_str()) {
            set_installed(engines, id, Some(&folder)).map_err(|e| fail(format!("état illisible ({e})")))?;
            clean(engines, io.log);
        }
        return Ok(InstallState::AlreadyInstalled);
    }
    // Un dossier gardé (précédent, mis de côté) dont la marque ne correspond plus (modifié) n'est jamais remplacé en silence. Un dossier
    // **sans aucune marque** (installé avant les marques : essai réel du 15/12, C3 tâche 8) n'a rien à examiner : l'installation demandée
    // (le bouton a déjà montré source, taille et destination) le remplace par le zip vérifié.
    if target.exists()
        && read_mark(&target).is_some()
        && state.installed.as_deref() != Some(folder.as_str())
        && kept_folders(engines, id).contains(&folder)
    {
        return Err(fail("le dossier gardé a été modifié : pas remplacé (réinstalle la version en service d'abord)".into()));
    }
    std::fs::create_dir_all(engines.join(id)).map_err(|e| fail(format!("dossier des moteurs ({e})")))?;
    let need = needed_space(file.size);
    if let Some(free) = free_space(&engines.join(id)) {
        if free < need {
            let message =
                NO_SPACE.replace("{need}", &need.div_ceil(1_048_576).to_string()).replace("{free}", &(free / 1_048_576).to_string());
            io.log.write(&format!("moteurs: {id} {folder} : {message}"));
            return Err(message);
        }
    }
    let stage = engines.join(id).join(format!(".essai-{folder}"));
    let _ = std::fs::remove_dir_all(&stage);
    let staged = (|| -> Result<(), String> {
        let bytes = (io.fetch)(file)?;
        check_zip(&bytes, file)?;
        std::fs::create_dir_all(&stage).map_err(|e| format!("dossier d'essai ({e})"))?;
        (io.extract)(&bytes, &stage, file.root.as_deref())?;
        if !stage.join(program).exists() {
            return Err(format!("{program} absent du zip"));
        }
        mark_verified(&stage, program, file)
    })();
    if let Err(e) = staged {
        let _ = std::fs::remove_dir_all(&stage);
        io.log.write(&format!("moteurs: installation de {id} {folder} refusée : {e}"));
        return Err(fail(e));
    }
    let _ = std::fs::remove_dir_all(&target);
    if let Err(e) = managed::rename_dir_retried(&stage, &target) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(fail(format!("rangement du dossier impossible ({e})")));
    }
    set_installed(engines, id, Some(&folder)).map_err(|e| fail(format!("état illisible ({e})")))?;
    io.log.write(&format!("moteurs: {id} {folder} installé à côté de la version en service"));
    clean(engines, io.log);
    Ok(InstallState::Installed)
}

fn set_installed(engines: &Path, id: &str, folder: Option<&str>) -> std::io::Result<()> {
    let _files = managed::files_lock();
    let mut state = rollback::read_state(engines, id);
    if state.installed.as_deref() == folder {
        return Ok(());
    }
    state.installed = folder.map(str::to_string);
    rollback::write_state_locked(engines, id, &state)
}

/// Le choix de l'utilisateur : `engines/choix.json`, `{"llama": "b12977"}`. Écrit seulement par une mise en service explicite d'une version
/// qui n'est pas la version par défaut, effacé par « Revenir à la version par défaut ». Propre à l'ordinateur, comme `actuels.json`.
pub const CHOICE_FILE: &str = "choix.json";

pub fn read_choice(engines: &Path, id: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(engines.join(CHOICE_FILE)).ok()?).ok()?;
    value[id].as_str().filter(|v| managed::is_plain_name(v)).map(str::to_string)
}

/// Note (`Some`) ou efface (`None`) le choix d'un moteur ; le fichier disparaît quand il devient vide. Atomique.
pub fn write_choice(engines: &Path, id: &str, version: Option<&str>) -> std::io::Result<()> {
    let _files = managed::files_lock();
    let path = engines.join(CHOICE_FILE);
    let mut map = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    match version {
        Some(v) => {
            map.insert(id.to_string(), v.into());
        }
        None => {
            map.remove(id);
        }
    }
    if map.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(engines)?;
    let mut text = serde_json::to_string_pretty(&serde_json::Value::Object(map)).unwrap_or_default();
    text.push('\n');
    managed::write_atomic(&path, text.as_bytes())
}

/// Où en est chaque version du catalogue sur cet ordinateur, pour la variante en service : `in-service` (ou `damaged` : en service mais refusé au lancement), `previous` (rétablissable par
/// « Revenir »), `installed` (rangée à côté, prête à être mise en service) ou `to-download`. Lecture du disque seulement.
pub fn version_states(
    engines: &Path,
    id: &str,
    variant: &str,
    program: &str,
    listed: &[managed::ListedVersion],
) -> Vec<(managed::ListedVersion, &'static str)> {
    let current = managed::current_folder(current_text(engines).as_deref(), id);
    let state = rollback::read_state(engines, id);
    listed
        .iter()
        .map(|l| {
            let folder = managed::folder_name(&l.version, variant);
            let is = |other: &Option<String>| folder.is_some() && *other == folder;
            let kind = if is(&current) {
                // En service mais refusé au lancement : la page propose « Réinstaller ».
                if folder.as_ref().is_some_and(|f| verify_folder(&engines.join(id).join(f), program, id).is_err()) {
                    "damaged"
                } else {
                    "in-service"
                }
            } else if is(&state.previous)
                && folder.as_ref().is_some_and(|f| verify_folder(&engines.join(id).join(f), program, id).is_ok())
                && engines.join(id).join(folder.as_deref().unwrap_or_default()).is_dir()
            {
                // « Précédente, gardée » seulement si le dossier est sain : un dossier d'avant les marques ne peut pas servir au retour,
                // la carte le dit « à télécharger » (essai réel du 15/12, C3 tâche 8).
                "previous"
            } else if folder.as_ref().is_some_and(|f| engines.join(id).join(f).join(VERIFIED_FILE).is_file()) {
                "installed"
            } else {
                "to-download"
            };
            (l.clone(), kind)
        })
        .collect()
}

/// Remet le choix d'accord avec la version en service, après un retour manuel (`go_back`) : la version par défaut en service efface le
/// choix, une autre version du catalogue en service devient le choix, un dossier que le manifeste ne connaît pas l'efface (la prochaine
/// mise à jour reprendra la version par défaut).
pub fn sync_choice(engines: &Path, id: &str, listed: &[managed::ListedVersion]) {
    let current = managed::current_folder(current_text(engines).as_deref(), id).map(|f| managed::describe_folder(&f).0);
    let choice = current.filter(|version| listed.iter().any(|l| &l.version == version && !l.is_default));
    let _ = write_choice(engines, id, choice.as_deref());
}

/// La version à installer pour ce moteur à la mise à jour de Scriibe (§ 4.2) : la version choisie si le nouveau manifeste la garde pour
/// ce système et cette variante, sinon la version par défaut, avec un message (et le choix, devenu sans objet, est effacé). `None` : le
/// moteur n'est pas au manifeste.
pub fn target_for_update<'a>(
    engines: &Path,
    set: &'a managed::Engines,
    id: &str,
    system: &str,
    variant: &str,
    scriibe: &str,
) -> Option<(&'a ManagedEngine, Option<String>)> {
    let default = set.get(id)?;
    let Some(choice) = read_choice(engines, id) else { return Some((default, None)) };
    if choice == default.version {
        let _ = write_choice(engines, id, None);
        return Some((default, None));
    }
    match set.version(id, &choice).filter(|e| e.file(system, variant).is_some()) {
        Some(chosen) => Some((chosen, None)),
        None => {
            let _ = write_choice(engines, id, None);
            let message = format!("{choice} n'est plus au catalogue de {scriibe} : retour à la version par défaut {}", default.label);
            Some((default, Some(message)))
        }
    }
}

/// « Mettre en service » une version **déjà installée** à côté (§ 4.3) : essai complet (`--help`, options obligatoires, démarrage avec les
/// modèles), moteur en service arrêté d'abord (jamais pendant une dictée : `stop_running` refuse), puis seulement bascule, version
/// quittée gardée comme « précédente » (retour), et choix noté (`default` : version par défaut, le choix est effacé). Échec : rien ne
/// change, la version en service est intacte. `Ok(None)` : déjà en service.
#[allow(clippy::too_many_arguments)]
pub fn put_in_service(
    engines: &Path,
    engine: &ManagedEngine,
    default: bool,
    system: &str,
    variant: &str,
    program: &str,
    target_scriibe: &str,
    io: &Io,
) -> Result<Option<Prepared>, String> {
    let id = engine.id.as_str();
    let file = engine.file(system, variant).ok_or_else(|| format!("{id} : pas de fichier {system} {variant} dans le manifeste"))?;
    let folder = managed::folder_name(&engine.version, variant).ok_or_else(|| format!("{id} : version illisible"))?;
    let choice = if default { None } else { Some(engine.version.as_str()) };
    if managed::current_folder(current_text(engines).as_deref(), id).as_deref() == Some(folder.as_str()) {
        write_choice(engines, id, choice).map_err(|e| format!("{id} : choix non noté ({e})"))?;
        return Ok(None);
    }
    let target = managed::version_folder(engines, id, &engine.version, variant).ok_or_else(|| format!("{id} : version illisible"))?;
    if !is_verified(&target, program, file) && !is_intact(&target, program) {
        return Err(format!("{id} {} n'est pas installée (ou a été modifiée) : installe-la d'abord", engine.version));
    }
    let Some(ready) = prepare_inner(engines, engine, system, variant, program, target_scriibe, io, false)? else { return Ok(None) };
    switch(engines, std::slice::from_ref(&ready))?;
    // Les versions sont rangées côte à côte : celle qui devient en service n'est plus « installée ».
    let _ = set_installed(engines, id, None);
    if let Err(e) = write_choice(engines, id, choice) {
        io.log.write(&format!("moteurs: {id} : choix non noté ({e})"));
    }
    io.log.write(&format!("moteurs: {id} {} mis en service à la demande de l'interface", ready.folder));
    clean(engines, io.log);
    Ok(Some(ready))
}

/// Installe (si besoin) puis met en service, d'un seul geste : « Installer et mettre en service », « Revenir à la version par défaut »
/// (version par défaut, téléchargée si elle n'est plus là). L'installation à côté ne change rien tant que l'essai n'a pas réussi.
#[allow(clippy::too_many_arguments)]
pub fn install_and_put_in_service(
    engines: &Path,
    engine: &ManagedEngine,
    default: bool,
    system: &str,
    variant: &str,
    program: &str,
    target_scriibe: &str,
    free_space: &dyn Fn(&Path) -> Option<u64>,
    io: &Io,
) -> Result<Option<Prepared>, String> {
    if repair_in_service(engines, engine, system, variant, program, free_space, io)? {
        return Ok(None);
    }
    install_beside(engines, engine, system, variant, program, free_space, io)?;
    put_in_service(engines, engine, default, system, variant, program, target_scriibe, io)
}

/// « Réinstaller » : la version **en service** dont le dossier est refusé au lancement (modifié, ou sans marque : installée avant les
/// marques) est retéléchargée, vérifiée contre le manifeste (taille et SHA-256 avant toute décompression), décompressée dans un dossier
/// d'essai, marquée, puis seulement alors mise à la place du dossier refusé (qui ne sert plus : Scriibe ne le lance pas). `Ok(false)` :
/// ce n'est pas la version en service, ou son dossier est sain : rien n'est fait. Échec : le dossier d'essai disparaît, rien ne change.
pub fn repair_in_service(
    engines: &Path,
    engine: &ManagedEngine,
    system: &str,
    variant: &str,
    program: &str,
    free_space: &dyn Fn(&Path) -> Option<u64>,
    io: &Io,
) -> Result<bool, String> {
    let id = engine.id.as_str();
    let fail = |e: String| format!("{id} {} : {e}", engine.version);
    let folder = managed::folder_name(&engine.version, variant).ok_or_else(|| format!("{id} : version illisible"))?;
    if managed::current_folder(current_text(engines).as_deref(), id).as_deref() != Some(folder.as_str()) {
        return Ok(false);
    }
    let target = managed::version_folder(engines, id, &engine.version, variant).ok_or_else(|| fail("dossier refusé".into()))?;
    if verify_folder(&target, program, id).is_ok() {
        return Ok(false);
    }
    let file = engine.file(system, variant).ok_or_else(|| format!("{id} : pas de fichier {system} {variant} dans le manifeste"))?;
    let need = needed_space(file.size);
    if let Some(free) = free_space(&engines.join(id)) {
        if free < need {
            return Err(NO_SPACE
                .replace("{need}", &need.div_ceil(1_048_576).to_string())
                .replace("{free}", &(free / 1_048_576).to_string()));
        }
    }
    let stage = engines.join(id).join(format!(".essai-{folder}"));
    let _ = std::fs::remove_dir_all(&stage);
    let staged = (|| -> Result<(), String> {
        let bytes = (io.fetch)(file)?;
        check_zip(&bytes, file)?;
        std::fs::create_dir_all(&stage).map_err(|e| format!("dossier d'essai ({e})"))?;
        (io.extract)(&bytes, &stage, file.root.as_deref())?;
        if !stage.join(program).exists() {
            return Err(format!("{program} absent du zip"));
        }
        mark_verified(&stage, program, file)
    })();
    if let Err(e) = staged {
        let _ = std::fs::remove_dir_all(&stage);
        io.log.write(&format!("moteurs: réinstallation de {id} {folder} refusée : {e}"));
        return Err(fail(e));
    }
    // Le serveur ne tourne pas sur un dossier refusé, mais s'il tourne encore (lancé avant), il est arrêté avant le remplacement.
    if let Err(e) = (io.stop_running)(id) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(fail(e));
    }
    let _ = std::fs::remove_dir_all(&target);
    if let Err(e) = managed::rename_dir_retried(&stage, &target) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(fail(format!("rangement du dossier impossible ({e})")));
    }
    io.log.write(&format!("moteurs: {id} {folder} réinstallé (le dossier en service était refusé)"));
    Ok(true)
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
    let kept = is_verified(&target, program, file) || is_intact(&target, program);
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
    let state = rollback::read_state(engines, id);
    let candidates = [managed::current_folder(current_text(engines).as_deref(), id), state.previous, state.installed, before];
    for folder in candidates.into_iter().flatten() {
        if !kept.contains(&folder) {
            kept.push(folder);
        }
    }
    kept
}

/// Les variantes que Scriibe sait ranger (celles du manifeste) : un dossier d'une autre variante n'est pas de Scriibe.
const VARIANTS: [&str; 4] = ["cpu", "vulkan", "metal", "cuda"];

/// `b12859` (llama.cpp, whisper.cpp), `b13171.unsloth.fb9792b` (build d'Unsloth) ou `v1.9.5` : la version d'un moteur de Scriibe.
fn is_engine_version(text: &str) -> bool {
    let digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    match text.strip_prefix('b') {
        Some(build) => match build.split_once(".unsloth.") {
            Some((number, commit)) => digits(number) && commit.len() == 7 && commit.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
            None => digits(build),
        },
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

/// Un dossier de version en cours de suppression (`.supprime-b12859-vulkan`, voir `uninstall_version`) dont il reste des restes.
fn is_trash_folder(name: &str) -> bool {
    name.strip_prefix(TRASH_PREFIX).is_some_and(is_engine_folder)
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
            if (is_trial_folder(&name) || is_trash_folder(&name) || is_engine_folder(&name)) && !kept.contains(&name) {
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

// --- Désinstaller une version (C10, tâche 8) ---

/// Les messages de la désinstallation, **avec leurs valeurs** : la page les reconnaît par ces modèles (`langues/en/interface.json`, même texte).
pub const UNINSTALL_IN_SERVICE: &str = "{engine} {version} est en service : elle ne peut pas être désinstallée";
pub const UNINSTALL_SET_ASIDE: &str =
    "{engine} {version} est celle que la mise à jour de Scriibe a mise de côté : elle ne peut pas être désinstallée";
pub const UNINSTALL_UNKNOWN: &str = "{engine} : ce n'est pas une version installée par Scriibe : rien n'est supprimé";
pub const UNINSTALL_LINK: &str = "{engine} {version} : c'est un lien symbolique, pas un dossier de Scriibe : rien n'est supprimé";
pub const UNINSTALL_NO_SERVICE: &str = "{engine} : aucun moteur géré en service : rien n'est supprimé";
pub const UNINSTALL_BUSY: &str = "Une installation ou un essai de moteur est en cours : réessaie quand il est fini";
pub const UNINSTALL_FAILED: &str = "{engine} {version} n'a pas pu être supprimée ({why}) : elle reste installée";

/// Préfixe du dossier où une version passe le temps de sa suppression (le renommage est atomique : la version n'est jamais « à moitié »
/// supprimée sous son nom).
const TRASH_PREFIX: &str = ".supprime-";

/// Ce que la désinstallation d'une version supprimerait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UninstallPlan {
    pub folder: String,
    pub version: String,
    /// Place libérée, en octets.
    pub size: u64,
    /// C'est la version précédente : « Revenir » et le retour automatique n'existeront plus.
    pub is_previous: bool,
}

/// Ce qu'une désinstallation a fait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uninstalled {
    pub plan: UninstallPlan,
    /// Des fichiers n'ont pas pu être supprimés (tenus ouverts) : la version n'est plus installée, le nettoyage retirera les restes.
    pub leftover: bool,
}

/// Ce qu'il faut à la désinstallation du monde extérieur.
pub struct UninstallIo<'a> {
    /// `Err` : une dictée ou un test est en cours, rien n'est supprimé.
    pub idle: &'a dyn Fn() -> Result<(), String>,
    pub log: &'a dyn Log,
}

/// Le dossier de moteur de la version de Scriibe mise de côté par une mise à jour (`avant-mise-a-jour.json`) : protégé (« Revenir »).
pub fn set_aside_folder(engines: &Path, id: &str) -> Option<String> {
    read_before(engines).and_then(|(_, before)| managed::current_folder(before.0.as_deref(), id))
}

fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else { return 0 };
    entries
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

fn fill(template: &str, engine: &str, version: &str) -> String {
    template.replace("{engine}", engine).replace("{version}", version)
}

/// Les refus de la désinstallation, sans rien toucher : la version en service, celle mise de côté, un dossier que Scriibe ne reconnaît pas
/// (`is_engine_folder`), un lien symbolique, un dossier absent. Sert aussi à la page (place libérée, avertissement de la précédente).
pub fn uninstall_plan(engines: &Path, id: &str, label: &str, folder: &str) -> Result<UninstallPlan, String> {
    let version = managed::describe_folder(folder).0;
    if !managed::KNOWN_ENGINES.iter().any(|(k, _)| *k == id) || folder.contains(['/', '\\', ':']) || !is_engine_folder(folder) {
        return Err(fill(UNINSTALL_UNKNOWN, label, &version));
    }
    let current =
        managed::current_folder(current_text(engines).as_deref(), id).ok_or_else(|| fill(UNINSTALL_NO_SERVICE, label, &version))?;
    if current == folder {
        return Err(fill(UNINSTALL_IN_SERVICE, label, &version));
    }
    if set_aside_folder(engines, id).as_deref() == Some(folder) {
        return Err(fill(UNINSTALL_SET_ASIDE, label, &version));
    }
    let path = engines.join(id).join(folder);
    match std::fs::symlink_metadata(&path) {
        Ok(m) if m.file_type().is_symlink() => return Err(fill(UNINSTALL_LINK, label, &version)),
        Ok(m) if m.is_dir() => {}
        _ => return Err(fill(UNINSTALL_UNKNOWN, label, &version)),
    }
    let is_previous = rollback::read_state(engines, id).previous.as_deref() == Some(folder);
    Ok(UninstallPlan { folder: folder.to_string(), version, size: dir_size(&path), is_previous })
}

/// Supprime **définitivement** une version installée (ni corbeille ni archive). Refuse sans rien changer (voir `uninstall_plan`) ; refuse
/// aussi si une autre opération sur les moteurs tient le verrou (installation, essai, mise à jour) ou si une dictée ou un test est en cours.
/// Le dossier est d'abord **renommé** (`.supprime-…`) : si le renommage échoue (fichier tenu ouvert sous Windows) rien n'a changé ; réussi,
/// `etat.json` (`previous`, `installee`) est mis à jour, puis le dossier renommé est supprimé. Des restes impossibles à supprimer ne
/// laissent jamais une version présentée comme installée : le nettoyage les retirera.
pub fn uninstall_version(engines: &Path, id: &str, label: &str, folder: &str, io: &UninstallIo) -> Result<Uninstalled, String> {
    let Some(_operation) = try_operation_lock() else { return Err(UNINSTALL_BUSY.to_string()) };
    (io.idle)()?;
    let version = managed::describe_folder(folder).0;
    let failed = |why: String| UNINSTALL_FAILED.replace("{engine}", label).replace("{version}", &version).replace("{why}", &why);
    let (plan, trash) = {
        let _files = managed::files_lock();
        let plan = uninstall_plan(engines, id, label, folder)?;
        let from = engines.join(id).join(folder);
        let trash = engines.join(id).join(format!("{TRASH_PREFIX}{folder}"));
        let _ = std::fs::remove_dir_all(&trash);
        managed::rename_dir_retried(&from, &trash).map_err(|e| {
            io.log.write(&format!("moteurs: désinstallation de {id} {folder} impossible : {e}"));
            failed(e.to_string())
        })?;
        let mut state = rollback::read_state(engines, id);
        let before = state.clone();
        if state.previous.as_deref() == Some(folder) {
            state.previous = None;
        }
        if state.installed.as_deref() == Some(folder) {
            state.installed = None;
        }
        if state != before {
            if let Err(e) = rollback::write_state_locked(engines, id, &state) {
                let _ = managed::rename_dir_retried(&trash, &from);
                io.log.write(&format!("moteurs: désinstallation de {id} {folder} annulée (état non écrit : {e})"));
                return Err(failed(format!("état non écrit : {e}")));
            }
        }
        (plan, trash)
    };
    let leftover = match std::fs::remove_dir_all(&trash) {
        Ok(()) => false,
        Err(e) => {
            io.log.write(&format!("moteurs: {id} {folder} désinstallée, restes non supprimés ({e}) : le nettoyage les retirera"));
            true
        }
    };
    io.log.write(&format!("moteurs: {id} {folder} désinstallée ({} Mo libérés)", plan.size / 1_048_576));
    Ok(Uninstalled { plan, leftover })
}
