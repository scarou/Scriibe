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
    /// Le fichier est rangé dans le nuage (iCloud, OneDrive) sans être téléchargé : l'ouvrir lancerait le téléchargement. Par défaut, non.
    fn is_dataless(&self, _path: &Path) -> bool {
        false
    }
}

/// Mac : drapeau `SF_DATALESS` de `stat` (fichier iCloud pas encore téléchargé).
#[cfg(target_os = "macos")]
pub fn metadata_is_dataless(m: &std::fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    const SF_DATALESS: u32 = 0x4000_0000;
    m.st_flags() & SF_DATALESS != 0
}

/// Windows : attributs d'un fichier OneDrive « à la demande » (`RECALL_ON_DATA_ACCESS`, `RECALL_ON_OPEN`, `OFFLINE`).
#[cfg(windows)]
pub fn metadata_is_dataless(m: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const OFFLINE: u32 = 0x0000_1000;
    const RECALL_ON_OPEN: u32 = 0x0004_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    m.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

/// Linux : sans objet.
#[cfg(not(any(target_os = "macos", windows)))]
pub fn metadata_is_dataless(_m: &std::fs::Metadata) -> bool {
    false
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

    fn is_dataless(&self, path: &Path) -> bool {
        std::fs::metadata(path).is_ok_and(|m| metadata_is_dataless(&m))
    }

    fn walk(&self, root: &Path) -> Vec<PathBuf> {
        // Chaque dossier une seule fois (chemin canonique) : un lien vers un parent ne fait pas tourner le parcours sans fin.
        fn visit(dir: &Path, out: &mut Vec<PathBuf>, seen: &mut std::collections::HashSet<PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries.filter_map(Result::ok) {
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                let path = entry.path();
                if path.is_dir() {
                    if std::fs::canonicalize(&path).is_ok_and(|c| seen.insert(c)) {
                        visit(&path, out, seen);
                    }
                } else {
                    out.push(path);
                }
            }
        }
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::from_iter(std::fs::canonicalize(root).ok());
        visit(root, &mut out, &mut seen);
        out
    }
}

/// Le fichier `engines/actuels.json` (écrit par la mise à jour des moteurs, lot 3) dit quel dossier versionné sert pour chaque moteur :
/// `{"whisper": "v1.9.5", "llama": "b8123-vulkan"}` désigne `engines/whisper/v1.9.5/` et `engines/llama/b8123-vulkan/`. Une 0.14 ou 0.15
/// rétablie par un retour après le lot 3 trouve ainsi les moteurs rangés par version.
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
