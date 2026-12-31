//! Moteurs de Scriibe : les processus `whisper-server` et `llama-server`, leurs modèles et leurs options.
//!
//! Même principe que Scribe : les moteurs de modèles restent des processus séparés, appelés en HTTP. Ce crate contient pour l'instant
//! la partie qui se vérifie sans lancer de processus (choix des modèles, options, état annoncé) ; le lancement et les clients HTTP
//! viennent ensuite.

pub mod compare;
pub mod cpp_runtime;
pub mod engine_update;
pub mod fs;
pub mod http;
pub mod library;
pub mod llama;
pub mod managed;
pub mod rollback;
pub mod runtime;
pub mod server;
pub mod services;
pub mod speech;
pub mod testing;
pub mod trial;
pub mod upstream;
pub mod watch;
pub mod whisper;

/// Nom de l'appli, tel qu'il apparaît dans les messages.
pub const APP_NAME: &str = "Scriibe";

/// Dernier élément d'un chemin, avec `/` ou `\` (les chemins viennent de plusieurs systèmes).
pub fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Dossier où l'appli range les moteurs téléchargés (`whisper-server`, `llama-server`), s'il peut être déterminé.
/// `SCRIIBE_DATA` (essais), défini et non vide, le remplace par `SCRIIBE_DATA/engines` : une instance d'essai ne touche pas aux vrais
/// moteurs, et démarre donc sans aucun moteur.
pub fn engines_folder() -> Option<std::path::PathBuf> {
    engines_folder_from(|name| std::env::var_os(name))
}

/// Le calcul de `engines_folder`, sur un environnement donné (les tests n'ont pas à changer celui du processus).
fn engines_folder_from(env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let var = |name: &str| env(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(data) = var("SCRIIBE_DATA") {
        return Some(data.join("engines"));
    }
    let base = if cfg!(windows) {
        PathBuf::from(env("LOCALAPPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(env("HOME")?).join("Library/Application Support")
    } else {
        var("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| PathBuf::from(h).join(".local/share")))?
    };
    Some(base.join(APP_NAME).join("engines"))
}

/// Nombre de fils de calcul pour un moteur de modèle : les cœurs physiques (au plus 8), pas les fils logiques. Sur un processeur à
/// hyper-threading, whisper.cpp et llama.cpp ne vont pas plus vite avec 8 fils sur 4 cœurs, et ralentissent parfois.
pub fn compute_threads() -> usize {
    let logical = std::thread::available_parallelism().map_or(4, |n| n.get());
    sysinfo::System::new().physical_core_count().filter(|n| *n > 0).unwrap_or(logical).min(logical).min(8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::Path;

    fn folder(data: Option<&str>) -> Option<std::path::PathBuf> {
        engines_folder_from(|name| match name {
            "SCRIIBE_DATA" => data.map(OsString::from),
            "HOME" | "LOCALAPPDATA" => Some(OsString::from("maison")),
            _ => None,
        })
    }

    fn usual() -> std::path::PathBuf {
        let base = Path::new("maison");
        let base = if cfg!(windows) {
            base.to_path_buf()
        } else if cfg!(target_os = "macos") {
            base.join("Library/Application Support")
        } else {
            base.join(".local/share")
        };
        base.join(APP_NAME).join("engines")
    }

    #[test]
    fn without_scriibe_data_the_engines_stay_in_their_usual_folder() {
        assert_eq!(folder(None), Some(usual()));
    }

    #[test]
    fn an_empty_scriibe_data_changes_nothing() {
        assert_eq!(folder(Some("")), Some(usual()));
    }

    #[test]
    fn scriibe_data_moves_the_engines_with_the_data() {
        assert_eq!(folder(Some("essai")), Some(Path::new("essai").join("engines")));
    }
}
