//! L'accès aux fichiers dont les moteurs ont besoin, derrière un trait : les tests le remplacent par une liste de fichiers en mémoire.

use std::path::{Path, PathBuf};

pub trait FileSystem: Send + Sync {
    /// Le fichier (ou dossier) existe.
    fn exists(&self, path: &Path) -> bool;
    /// Noms des fichiers directement dans ce dossier.
    fn list_dir(&self, dir: &Path) -> Vec<String>;
    /// Tous les fichiers sous ce dossier, en descendant dans les sous-dossiers, sans les fichiers et dossiers cachés.
    fn walk(&self, root: &Path) -> Vec<PathBuf>;
}

/// Le vrai disque.
pub struct RealFs;

impl FileSystem for RealFs {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn list_dir(&self, dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|entries| entries.filter_map(Result::ok).filter_map(|e| e.file_name().into_string().ok()).collect())
            .unwrap_or_default()
    }

    fn walk(&self, root: &Path) -> Vec<PathBuf> {
        fn visit(dir: &Path, out: &mut Vec<PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries.filter_map(Result::ok) {
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                let path = entry.path();
                if path.is_dir() {
                    visit(&path, out);
                } else {
                    out.push(path);
                }
            }
        }
        let mut out = Vec::new();
        visit(root, &mut out);
        out
    }
}

/// Cherche un programme : d'abord aux emplacements habituels, puis dans les dossiers du `PATH` (avec `.exe` sous Windows).
pub fn find_binary(fs: &dyn FileSystem, name: &str, candidates: &[PathBuf], path_var: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    if let Some(found) = candidates.iter().find(|c| fs.exists(c)) {
        return Some(found.clone());
    }
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    path_var.and_then(|p| std::env::split_paths(p).map(|dir| dir.join(&file)).find(|f| fs.exists(f)))
}

/// Le fichier `engines/actuels.json` (écrit par la mise à jour des moteurs, lot 3) dit quel dossier versionné sert pour chaque moteur :
/// `{"whisper": "v1.9.5", "llama": "b8123-vulkan"}` désigne `engines/whisper/v1.9.5/` et `engines/llama/b8123-vulkan/`. Une 0.14 ou 0.15
/// rétablie par un retour après le lot 3 trouve ainsi les moteurs rangés par version (docs/CADRAGE_MISES_A_JOUR.md § 4.3, R1).
pub const CURRENT_ENGINES_FILE: &str = "actuels.json";

/// L'emplacement du programme désigné par `actuels.json` (`text` : son contenu) pour ce moteur ; rien si le fichier manque, est illisible
/// ou désigne un nom qui sortirait du dossier.
pub fn managed_candidate(engines: &Path, engine: &str, program: &str, text: Option<&str>) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_str(text?).ok()?;
    let folder = value.get(engine)?.as_str()?;
    let plain = !folder.is_empty() && folder != "." && folder != ".." && !folder.contains(['/', '\\', ':']);
    plain.then(|| engines.join(engine).join(folder).join(program))
}

/// Comme `managed_candidate`, en lisant le vrai `actuels.json` du dossier des moteurs de l'application.
pub fn managed_candidate_on_disk(engine: &str, program: &str) -> Option<PathBuf> {
    let engines = crate::engines_folder()?;
    managed_candidate(&engines, engine, program, std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Files(Vec<PathBuf>);
    impl FileSystem for Files {
        fn exists(&self, path: &Path) -> bool {
            self.0.iter().any(|f| f == path)
        }
        fn list_dir(&self, _: &Path) -> Vec<String> {
            Vec::new()
        }
        fn walk(&self, _: &Path) -> Vec<PathBuf> {
            Vec::new()
        }
    }

    const FAKE: &str = r#"{"whisper": "v1.9.5", "llama": "b8123-vulkan", "autre": 3}"#;

    #[test]
    fn a_fake_actuels_json_designates_the_versioned_folders() {
        let engines = Path::new("engines");
        assert_eq!(
            managed_candidate(engines, "whisper", "whisper-server", Some(FAKE)),
            Some(engines.join("whisper").join("v1.9.5").join("whisper-server"))
        );
        assert_eq!(
            managed_candidate(engines, "llama", "llama-server", Some(FAKE)),
            Some(engines.join("llama").join("b8123-vulkan").join("llama-server"))
        );
    }

    #[test]
    fn a_missing_unreadable_or_escaping_actuels_json_designates_nothing() {
        let engines = Path::new("engines");
        assert_eq!(managed_candidate(engines, "whisper", "w", None), None);
        assert_eq!(managed_candidate(engines, "whisper", "w", Some("pas du json")), None);
        assert_eq!(managed_candidate(engines, "whisper", "w", Some(r#"{"whisper": "../../x"}"#)), None);
        assert_eq!(managed_candidate(engines, "whisper", "w", Some(r#"{"whisper": 3}"#)), None);
        assert_eq!(managed_candidate(engines, "whisper", "w", Some(r#"{"llama": "b1"}"#)), None);
    }

    #[test]
    fn the_managed_engine_is_found_before_a_system_one() {
        let engines = Path::new("engines");
        let managed = managed_candidate(engines, "llama", "llama-server", Some(FAKE)).unwrap();
        let system = PathBuf::from("/opt/homebrew/bin/llama-server");
        let fs = Files(vec![system.clone(), managed.clone()]);
        // L'ordre de `binary_candidates` : le géré d'abord.
        assert_eq!(find_binary(&fs, "llama-server", &[managed.clone(), system.clone()], None), Some(managed));
        // Sans `actuels.json` : l'ordre d'avant.
        assert_eq!(find_binary(&fs, "llama-server", std::slice::from_ref(&system), None), Some(system));
    }
}
