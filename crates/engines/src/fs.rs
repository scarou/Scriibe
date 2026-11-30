//! L'accès aux fichiers dont les moteurs ont besoin, derrière un trait : les tests le remplacent par une liste de fichiers en mémoire.

use std::path::{Path, PathBuf};

pub trait FileSystem: Send + Sync {
    /// Le fichier (ou dossier) existe.
    fn exists(&self, path: &Path) -> bool;
    /// Noms des fichiers directement dans ce dossier.
    fn list_dir(&self, dir: &Path) -> Vec<String>;
    /// Tous les fichiers sous ce dossier, en descendant dans les sous-dossiers, sans les fichiers et dossiers cachés.
    fn walk(&self, root: &Path) -> Vec<PathBuf>;
    /// Le fichier s'ouvre et se lit (un octet au moins) : présent ne veut pas dire lisible (droits, disque, fichier vide). Par défaut,
    /// « existe » (les faux disques des essais).
    fn readable(&self, path: &Path) -> bool {
        self.exists(path)
    }
}

/// Le vrai disque.
pub struct RealFs;

impl FileSystem for RealFs {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn readable(&self, path: &Path) -> bool {
        use std::io::Read;
        std::fs::File::open(path).and_then(|mut f| f.read(&mut [0u8; 1])).is_ok_and(|n| n > 0)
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

/// Le fichier `engines/actuels.json` (écrit par la mise à jour des moteurs, lot 3) dit quel dossier versionné sert pour chaque moteur :
/// `{"whisper": "v1.9.5", "llama": "b8123-vulkan"}` désigne `engines/whisper/v1.9.5/` et `engines/llama/b8123-vulkan/`. Une 0.14 ou 0.15
/// rétablie par un retour après le lot 3 trouve ainsi les moteurs rangés par version (docs/CADRAGE_MISES_A_JOUR.md § 4.3, R1).
pub const CURRENT_ENGINES_FILE: &str = "actuels.json";

/// L'emplacement du programme désigné par `actuels.json` (`text` : son contenu) pour ce moteur ; rien si le fichier manque, est illisible
/// ou désigne un nom qui sortirait du dossier.
pub fn managed_candidate(engines: &Path, engine: &str, program: &str, text: Option<&str>) -> Option<PathBuf> {
    let folder = crate::managed::current_folder(text, engine)?;
    Some(engines.join(engine).join(folder).join(program))
}

/// Comme `managed_candidate`, en lisant le vrai `actuels.json` du dossier des moteurs de l'application.
pub fn managed_candidate_on_disk(engine: &str, program: &str) -> Option<PathBuf> {
    let engines = crate::engines_folder()?;
    managed_candidate(&engines, engine, program, std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
