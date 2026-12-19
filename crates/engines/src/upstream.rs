//! Versions **amont** installées directement depuis la carte « Versions des moteurs » (écart à R1, `docs/ECARTS.md`) : une version vue par
//! la veille est prise chez son auteur (llama.cpp, whisper.cpp, Unsloth) sans attendre une version de Scriibe. Elle n'est **pas** au
//! manifeste signé : seules la taille et la somme SHA-256 publiées par GitHub sont vérifiées, et la page la dit « non vérifiée par
//! Scriibe ». Ce qui a été choisi est noté dans `engines/amont.json` ; installer, tester et mettre en service sont ceux du catalogue.

use crate::managed::{self, EngineFile, Lifecycle, ListedVersion, ManagedEngine};
use crate::watch::Seen;
use serde_json::{json, Value};
use std::path::Path;

pub const FILE: &str = "amont.json";

/// Un fichier publié par GitHub pour une release, avec sa somme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub sha256: [u8; 32],
    pub url: String,
}

/// Une version amont choisie par l'utilisateur, pour le système et la variante de cet ordinateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// `whisper` ou `llama`.
    pub engine: String,
    /// La version au format des dossiers de Scriibe (`b13435`, `b13171.unsloth.8dc11a8`).
    pub version: String,
    /// L'étiquette de la release amont.
    pub tag: String,
    pub repo: String,
    pub system: String,
    pub variant: String,
    pub asset: Asset,
}

/// Une somme `sha256:…` de GitHub.
pub fn parse_digest(text: &str) -> Option<[u8; 32]> {
    let hex = text.strip_prefix("sha256:").unwrap_or(text);
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn repo_of(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "llama" => Some(("llama", "ggml-org/llama.cpp")),
        "whisper" => Some(("whisper", "ggml-org/whisper.cpp")),
        "unsloth" => Some(("llama", "unslothai/llama.cpp")),
        _ => None,
    }
}

/// La version d'une étiquette : une build `bNNNN` ; Unsloth : `b13171-mix-8dc11a8` → `b13171.unsloth.8dc11a8`. `None` : étiquette que
/// Scriibe ne sait pas ranger (`v1.9.6`, `nightly`).
pub fn version_of(kind: &str, tag: &str) -> Option<String> {
    let version = match kind {
        "unsloth" => {
            let (build, commit) = tag.split_once("-mix-")?;
            format!("{build}.unsloth.{commit}")
        }
        _ => tag.to_string(),
    };
    crate::engine_update::is_engine_folder(&format!("{version}-cpu")).then_some(version)
}

/// Le nom du fichier de l'auteur pour ce système et cette variante ; `None` : l'auteur n'en publie pas (whisper.cpp sur Mac ou en Vulkan).
pub fn asset_name(kind: &str, tag: &str, system: &str, variant: &str) -> Option<String> {
    if kind == "whisper" {
        return match (system, variant) {
            ("windows-x64", "cpu") => Some("whisper-bin-x64.zip".into()),
            ("linux-x64", "cpu") => Some("whisper-bin-ubuntu-x64.tar.gz".into()),
            _ => None,
        };
    }
    let end = match (system, variant) {
        ("macos-arm64", "metal") => "macos-arm64.tar.gz",
        ("windows-x64", "cpu") => "win-cpu-x64.zip",
        ("windows-x64", "vulkan") => "win-vulkan-x64.zip",
        ("linux-x64", "cpu") => "ubuntu-x64.tar.gz",
        ("linux-x64", "vulkan") => "ubuntu-vulkan-x64.tar.gz",
        _ => return None,
    };
    Some(format!("llama-{tag}-bin-{end}"))
}

/// La plus récente des releases vues qui a un fichier pour ce système (la dernière stable de whisper.cpp n'en a aucun).
pub fn candidate(kind: &str, seen: &Seen, system: &str, variant: &str) -> Option<Entry> {
    let (engine, repo) = repo_of(kind)?;
    let prefix = format!("https://github.com/{repo}/releases/download/");
    seen.recent.iter().find_map(|release| {
        let version = version_of(kind, &release.tag)?;
        let name = asset_name(kind, &release.tag, system, variant)?;
        let asset = release.assets.iter().find(|a| a.name == name && a.url.starts_with(&prefix))?;
        Some(Entry {
            engine: engine.into(),
            version,
            tag: release.tag.clone(),
            repo: repo.into(),
            system: system.into(),
            variant: variant.into(),
            asset: asset.clone(),
        })
    })
}

impl Entry {
    /// Le texte affiché sur la ligne de la version.
    pub fn label(&self) -> String {
        if self.repo == "unslothai/llama.cpp" {
            format!("{} (Unsloth)", self.tag)
        } else {
            self.tag.clone()
        }
    }

    /// La version telle que l'installation la lit. `required` : les options exigées de la version par défaut, essayées aussi sur elle.
    pub fn managed(&self, required: Vec<String>) -> ManagedEngine {
        let file = EngineFile {
            name: self.asset.name.clone(),
            size: self.asset.size,
            sha256: self.asset.sha256,
            root: None,
            required_options: required,
        };
        let files = vec![(self.system.clone(), self.variant.clone(), file)];
        let mut engine = ManagedEngine::new(&self.engine, Lifecycle::Server, &self.version, files);
        engine.tag = self.tag.clone();
        engine.label = self.label();
        engine.upstream = Some(self.repo.clone());
        engine
    }

    fn to_json(&self) -> Value {
        let sha256: String = self.asset.sha256.iter().map(|b| format!("{b:02x}")).collect();
        json!({"engine": self.engine, "version": self.version, "tag": self.tag, "repo": self.repo, "system": self.system,
               "variant": self.variant, "name": self.asset.name, "size": self.asset.size, "sha256": sha256, "url": self.asset.url})
    }

    /// Relit une entrée ; un fichier retouché à la main avec une autre adresse ou une version étrangère est ignoré.
    fn from_json(value: &Value) -> Option<Entry> {
        let text = |key: &str| value[key].as_str().map(str::to_string);
        let repo = text("repo").filter(|r| managed::UPSTREAMS.contains(&r.as_str()))?;
        let url = text("url").filter(|u| u.starts_with(&format!("https://github.com/{repo}/releases/download/")))?;
        let engine = text("engine").filter(|e| e == "whisper" || e == "llama")?;
        let version = text("version").filter(|v| crate::engine_update::is_engine_folder(&format!("{v}-cpu")))?;
        let asset = Asset { name: text("name")?, size: value["size"].as_u64()?, sha256: parse_digest(&text("sha256")?)?, url };
        Some(Entry { engine, version, tag: text("tag")?, repo, system: text("system")?, variant: text("variant")?, asset })
    }
}

pub fn read(engines: &Path) -> Vec<Entry> {
    let Ok(text) = std::fs::read_to_string(engines.join(FILE)) else { return Vec::new() };
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v.as_array().map(|a| a.iter().filter_map(Entry::from_json).collect()))
        .unwrap_or_default()
}

/// L'entrée notée pour ce moteur et cette version.
pub fn find(engines: &Path, id: &str, version: &str) -> Option<Entry> {
    read(engines).into_iter().find(|e| e.engine == id && e.version == version)
}

/// Note une version choisie (elle remplace la même). Les versions notées qui ne sont plus sur le disque sont oubliées.
pub fn add(engines: &Path, entry: &Entry) -> std::io::Result<()> {
    let _files = managed::files_lock();
    let mut entries = read(engines);
    entries.retain(|e| {
        !(e.engine == entry.engine && e.version == entry.version)
            && managed::version_folder(engines, &e.engine, &e.version, &e.variant).is_some_and(|f| f.is_dir())
    });
    entries.push(entry.clone());
    std::fs::create_dir_all(engines)?;
    let text = Value::Array(entries.iter().map(Entry::to_json).collect()).to_string();
    managed::write_atomic(&engines.join(FILE), text.as_bytes())
}

/// Les versions d'un moteur que la page montre : le catalogue livré, puis les versions amont choisies qui n'y sont pas.
pub fn listed(engines: &Path, id: &str) -> Vec<ListedVersion> {
    let mut out = managed::embedded_versions(id);
    for entry in read(engines).into_iter().filter(|e| e.engine == id) {
        if !out.iter().any(|l| l.version == entry.version) {
            out.push(ListedVersion {
                version: entry.version.clone(),
                label: entry.label(),
                is_default: false,
                recommended: false,
                unverified: true,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch::Release;

    fn release(tag: &str, asset: Option<(&str, &str)>) -> Release {
        let assets = asset.map(|(name, url)| Asset { name: name.into(), size: 10, sha256: [7; 32], url: url.into() }).into_iter().collect();
        Release { tag: tag.into(), published: None, prerelease: false, url: String::new(), build: None, assets }
    }

    #[test]
    fn the_candidate_is_the_latest_release_with_a_file_from_the_right_repository() {
        let url = "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip";
        let seen = Seen { recent: vec![release("v1.9.6", None), release("b5907", Some(("whisper-bin-x64.zip", url)))], ..Seen::default() };
        let found = candidate("whisper", &seen, "windows-x64", "cpu").expect("b5907 a un fichier");
        assert_eq!(found.version, "b5907");
        assert!(candidate("whisper", &seen, "macos-arm64", "metal").is_none(), "rien pour le Mac chez whisper.cpp");
        let foreign =
            Seen { recent: vec![release("b5907", Some(("whisper-bin-x64.zip", "https://example.org/x.zip")))], ..Seen::default() };
        assert!(candidate("whisper", &foreign, "windows-x64", "cpu").is_none());
    }

    #[test]
    fn unsloth_tags_become_scriibe_versions() {
        assert_eq!(version_of("unsloth", "b13171-mix-8dc11a8").as_deref(), Some("b13171.unsloth.8dc11a8"));
        assert_eq!(version_of("llama", "v1.2.0").as_deref(), Some("v1.2.0"));
        assert_eq!(version_of("llama", "nightly"), None);
    }

    #[test]
    fn a_chosen_version_is_noted_read_back_and_listed_as_unverified() {
        let dir = std::env::temp_dir().join(format!("scriibe-amont-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let url = "https://github.com/ggml-org/llama.cpp/releases/download/b99999/llama-b99999-bin-macos-arm64.tar.gz";
        let seen = Seen { recent: vec![release("b99999", Some(("llama-b99999-bin-macos-arm64.tar.gz", url)))], ..Seen::default() };
        let entry = candidate("llama", &seen, "macos-arm64", "metal").unwrap();
        add(&dir, &entry).unwrap();
        assert_eq!(read(&dir), vec![entry]);
        assert!(listed(&dir, "llama").iter().any(|l| l.version == "b99999" && l.unverified));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
