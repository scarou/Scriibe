//! « Parcourir… », « Importer… » et « Enregistrer sous… » : la boîte de fichier du bureau, par le portail FileChooser
//! (`org.freedesktop.portal.FileChooser`, D-Bus), qui marche sous Wayland comme sous X11 (GNOME, KDE…). Même rôle que
//! `macos/file_dialog.rs` et `windows/file_dialog.rs`.
//!
//! Chaque appel ouvre sa propre boucle `tokio` (courte, sur le fil appelant) : la boîte est modale et bloque jusqu'à sa fermeture,
//! donc à appeler depuis un fil de requête. Sans portail (pas de service D-Bus, pas d'implémentation installée), c'est une
//! erreur : l'appelant retombe sur le chemin tapé ou sur le dossier de repli. La logique pure est dans `portal_files.rs`.

use crate::portal_files::{globs, uri_to_path};
use ashpd::desktop::file_chooser::{FileFilter, SelectedFiles};
use ashpd::desktop::ResponseError;
use ashpd::Error;

const OPEN_FAILED: &str = "la boîte de choix de fichier n'a pas pu s'ouvrir";

/// `filter` comme sous Windows et macOS : paires « Modèles Whisper (*.bin) », « *.bin ».
fn filters(filter: &[(&str, &str)]) -> Vec<FileFilter> {
    filter
        .iter()
        .filter_map(|(label, pattern)| {
            let patterns = globs(pattern);
            (!patterns.is_empty()).then(|| patterns.iter().fold(FileFilter::new(label), |f, glob| f.glob(glob)))
        })
        .collect()
}

/// Le chemin du premier fichier choisi ; `Ok(None)` si l'utilisateur annule, une erreur si le portail est absent ou refuse.
fn outcome(result: Result<SelectedFiles, Error>) -> Result<Option<String>, String> {
    match result {
        Ok(files) => files
            .uris()
            .first()
            .map(|uri| {
                uri_to_path(&uri.to_string()).ok_or_else(|| "le bureau a rendu un emplacement qui n'est pas un fichier local".to_string())
            })
            .transpose(),
        Err(Error::Response(ResponseError::Cancelled)) => Ok(None),
        Err(_) => Err(OPEN_FAILED.into()),
    }
}

/// Une seule boucle `tokio`, gardée pour toute la vie du processus : ashpd garde une connexion D-Bus d'un appel à l'autre, et sa boucle
/// est celle du premier appel. Avec une boucle jetable par appel, le premier appel (Enregistrer sous) marchait et les suivants
/// (Restaurer une sauvegarde) restaient muets, sans boîte ni erreur (essai du PC Linux, tâche 5).
fn runtime() -> Result<&'static tokio::runtime::Runtime, String> {
    static RUNTIME: std::sync::OnceLock<Option<tokio::runtime::Runtime>> = std::sync::OnceLock::new();
    RUNTIME
        .get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().ok())
        .as_ref()
        .ok_or_else(|| OPEN_FAILED.to_string())
}

fn block_on<T>(future: impl std::future::Future<Output = T>) -> Result<T, String> {
    runtime().map(|runtime| runtime.block_on(future))
}

/// Le chemin choisi, ou rien si l'utilisateur annule (ou si la boîte n'a pas pu s'ouvrir).
pub fn pick_file(title: &str, filter: &[(&str, &str)]) -> Option<String> {
    try_pick_file(title, filter).ok().flatten()
}

/// Comme `pick_file`, mais distingue une annulation (`Ok(None)`) d'un échec (`Err`, par exemple sans portail).
pub fn try_pick_file(title: &str, filter: &[(&str, &str)]) -> Result<Option<String>, String> {
    let request = SelectedFiles::open_file().title(title).modal(true).multiple(false).filters(filters(filter));
    block_on(async move { outcome(request.send().await.and_then(|r| r.response())) })?
}

/// Un dossier choisi (« Choisir un dossier… » du dossier des modèles) ; `Ok(None)` si l'utilisateur annule.
pub fn pick_folder(title: &str) -> Result<Option<String>, String> {
    let request = SelectedFiles::open_file().title(title).modal(true).multiple(false).directory(true);
    block_on(async move { outcome(request.send().await.and_then(|r| r.response())) })?
}

/// Le chemin choisi pour enregistrer (le portail demande lui-même confirmation avant d'écraser) ; `Ok(None)` si l'utilisateur annule.
pub fn pick_save(title: &str, default_name: &str, filter: &[(&str, &str)]) -> Result<Option<String>, String> {
    let request = SelectedFiles::save_file().title(title).modal(true).current_name(default_name).filters(filters(filter));
    block_on(async move { outcome(request.send().await.and_then(|r| r.response())) })?
}
