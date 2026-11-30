//! Manifeste signé des mises à jour (docs/CADRAGE_MISES_A_JOUR.md § 0). Chaque Release de Scriibe porte `scriibe-manifest.json` et sa
//! signature minisign `scriibe-manifest.json.sig`. Scriibe vérifie la signature sur les octets bruts (64 Ko au plus) **avant** de lire
//! le JSON, avec l'une des clés publiques compilées ci-dessous ; puis la taille et le SHA-256 du fichier téléchargé, avant toute
//! décompression ou exécution. Une Release sans manifeste valide est signalée, jamais installée.
//!
//! Évolution du format (figée en 0.14.0, R2) : une version doit savoir lire les manifestes de toutes les suivantes. Les champs inconnus
//! sont ignorés (un système, une variante, un moteur inconnus aussi) ; `engines` est facultatif ; le sens d'un champ ne change jamais ;
//! `format` n'est monté que pour une rupture, et une version qui lit un `format` plus grand que le sien dit « cette version se met à
//! jour à la main » au lieu d'une erreur.

use minisign_verify::{PublicKey, Signature};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fmt;

/// Le format que cette version sait lire.
pub const FORMAT: u64 = 1;
/// Noms des deux fichiers dans la Release.
pub const MANIFEST_ASSET: &str = "scriibe-manifest.json";
pub const SIGNATURE_ASSET: &str = "scriibe-manifest.json.sig";
/// Au-delà, le manifeste n'est pas lu (ni sa signature vérifiée).
pub const MAX_MANIFEST: usize = 64 * 1024;
pub const MAX_SIGNATURE: usize = 4 * 1024;

/// Clé courante (750ABB33E0639E5D, clé privée sur le Mac de l'auteur) et clé de secours (F781671658B12503, rangée ailleurs) : un
/// manifeste signé par l'une ou l'autre est accepté. Ajouter ou retirer une clé : docs/ARCHITECTURE.md.
const KEY_CURRENT: &str = "RWRdnmPgM7sKdfipEBKvC8Nxb/xel9Im/m8k4C7fsUVgAjk3sGKiCNXP";
const KEY_BACKUP: &str = "RWQDJbFYFmeB92pt7xGk7lKlnDU+VXscNLATEO9/Hhaei+Yl9Olmq26w";
/// Clé d'essai (00121529517D4136) : seulement avec la fonctionnalité `depot-essai`, jamais dans une version publiée.
#[cfg(feature = "depot-essai")]
const KEY_TEST: &str = "RWQ2QX1RKRUSANBpFe83dHWojFXtB2Uk5bDTbTAi2xon6kkMXqnZ6Oz8";

/// Les clés publiques acceptées par cet exécutable.
pub fn trusted_keys() -> Vec<&'static str> {
    #[allow(unused_mut)]
    let mut keys = vec![KEY_CURRENT, KEY_BACKUP];
    #[cfg(feature = "depot-essai")]
    keys.push(KEY_TEST);
    keys
}

/// Le fichier de l'application pour un système.
#[derive(Debug, Clone, PartialEq)]
pub struct AppFile {
    /// Nom du fichier dans la Release.
    pub name: String,
    pub size: u64,
    pub sha256: [u8; 32],
    /// Mac : empreinte du certificat qui signe `Scriibe.app` (le `certificate leaf = H"…"` de son exigence de signature), en minuscules.
    pub signer: Option<String>,
}

/// Un manifeste dont la signature est valide et que cette version sait lire.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    pub format: u64,
    pub version: String,
    pub date: String,
    /// Numéro de schéma des réglages que cette version écrit.
    pub settings_schema: u64,
    pub ui_state_version: u64,
    /// Les systèmes connus dont l'entrée est lisible (les autres sont ignorés).
    pub app: Vec<(String, AppFile)>,
    /// `engines` (lot 3) : liste ouverte, un moteur d'identifiant ou de cycle de vie inconnu est ignoré sans erreur (raison gardée pour le
    /// journal). Vide si le manifeste n'en a pas (lots 1 et 2).
    pub engines: scriibe_engines::managed::Engines,
}

impl Manifest {
    pub fn file_for(&self, system: &str) -> Option<&AppFile> {
        self.app.iter().find(|(s, _)| s == system).map(|(_, f)| f)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestError {
    /// La Release n'a pas de manifeste ou pas de signature.
    Missing,
    TooBig,
    /// Signature illisible, fausse, ou faite par une clé inconnue.
    Signature,
    Unreadable(String),
    Product,
    /// Format plus récent que celui de cette version : mise à jour à la main.
    NewerFormat(u64),
    /// Le manifeste ne correspond pas à l'étiquette de la Release.
    Tag {
        manifest: String,
        tag: String,
    },
    /// Version refusée pour ce qu'on demande (règle 4 : une version plus ancienne seulement par « revenir à »).
    Version(String),
    NoFileForSystem(String),
    Size {
        expected: u64,
        got: u64,
    },
    Sha256,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManifestError::Missing => write!(f, "cette version n'a pas de manifeste signé"),
            ManifestError::TooBig => write!(f, "manifeste trop gros"),
            ManifestError::Signature => write!(f, "la signature du manifeste n'est pas celle de l'auteur"),
            ManifestError::Unreadable(why) => write!(f, "manifeste illisible ({why})"),
            ManifestError::Product => write!(f, "ce manifeste n'est pas celui de Scriibe"),
            ManifestError::NewerFormat(n) => write!(f, "manifeste au format {n}, plus récent que cette version de Scriibe"),
            ManifestError::Tag { manifest, tag } => write!(f, "le manifeste annonce la version {manifest}, la Release est {tag}"),
            ManifestError::Version(why) => write!(f, "{why}"),
            ManifestError::NoFileForSystem(system) => write!(f, "pas de fichier pour ce système ({system}) dans le manifeste"),
            ManifestError::Size { expected, got } => {
                write!(f, "taille du fichier différente du manifeste ({got} octets au lieu de {expected})")
            }
            ManifestError::Sha256 => write!(f, "empreinte SHA-256 du fichier différente du manifeste"),
        }
    }
}

/// Vérifie la signature sur les octets bruts avec l'une des `keys`, puis lit le manifeste.
pub fn verify(manifest: &[u8], signature: &[u8], keys: &[&str]) -> Result<Manifest, ManifestError> {
    if manifest.len() > MAX_MANIFEST || signature.len() > MAX_SIGNATURE {
        return Err(ManifestError::TooBig);
    }
    let text = std::str::from_utf8(signature).map_err(|_| ManifestError::Signature)?;
    let signature = Signature::decode(text).map_err(|_| ManifestError::Signature)?;
    let signed = keys.iter().filter_map(|k| PublicKey::from_base64(k).ok()).any(|key| key.verify(manifest, &signature, false).is_ok());
    if !signed {
        return Err(ManifestError::Signature);
    }
    parse(manifest)
}

/// Lit un manifeste déjà vérifié. Les champs inconnus sont ignorés.
fn parse(bytes: &[u8]) -> Result<Manifest, ManifestError> {
    let json: Value = serde_json::from_slice(bytes).map_err(|e| ManifestError::Unreadable(e.to_string()))?;
    if json["product"].as_str() != Some("scriibe") {
        return Err(ManifestError::Product);
    }
    let format = json["format"].as_u64().filter(|&n| n >= 1).ok_or_else(|| ManifestError::Unreadable("format absent".into()))?;
    if format > FORMAT {
        return Err(ManifestError::NewerFormat(format));
    }
    let version = json["version"].as_str().unwrap_or_default();
    if crate::web::update::parse_version(version).is_none() || version.starts_with('v') {
        return Err(ManifestError::Unreadable(format!("version « {version} »")));
    }
    let number = |field: &str| json[field].as_u64().ok_or_else(|| ManifestError::Unreadable(format!("{field} absent")));
    let app = ["windows-x64", "macos-arm64", "linux-x64"]
        .iter()
        .filter_map(|&system| app_file(&json["app"][system]).map(|f| (system.to_string(), f)))
        .collect();
    Ok(Manifest {
        format,
        version: version.to_string(),
        date: json["date"].as_str().unwrap_or_default().to_string(),
        settings_schema: number("settingsSchema")?,
        ui_state_version: number("uiStateVersion")?,
        app,
        engines: scriibe_engines::managed::parse_engines(&json["engines"], scriibe_engines::managed::KNOWN_ENGINES),
    })
}

/// Une entrée de système illisible est ignorée : le système est alors « sans fichier ».
fn app_file(entry: &Value) -> Option<AppFile> {
    let name = entry["name"].as_str().filter(|n| !n.is_empty() && !n.contains(['/', '\\']))?;
    let size = entry["size"].as_u64().filter(|&s| s > 0)?;
    let sha256 = scriibe_engines::managed::parse_sha256(entry["sha256"].as_str()?)?;
    let signer = entry["signer"].as_str().map(str::to_ascii_lowercase);
    Some(AppFile { name: name.to_string(), size, sha256, signer })
}

/// Ce que l'on demande à une version (règles 2 et 4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Purpose {
    /// Mise à jour (vérification automatique ou bouton) : strictement plus récente.
    Update,
    /// « Réinstaller cette version » : la même.
    Reinstall,
    /// « Revenir à » : plus ancienne, seulement sur action explicite.
    GoBack,
}

/// La plus ancienne version proposée par « Revenir à » (D3) : avant elle, pas de manifeste signé, donc rien de vérifiable.
pub const OLDEST_GO_BACK: &str = "0.14.0";

/// Règle D3 : « revenir à » ne descend pas sous la première version qui a un manifeste signé (installation à la main, guide de l'aide).
pub fn check_go_back_floor(version: &str) -> Result<(), ManifestError> {
    use crate::web::update::parse_version;
    match (parse_version(version), parse_version(OLDEST_GO_BACK)) {
        (Some(v), Some(floor)) if v >= floor => Ok(()),
        _ => Err(ManifestError::Version(format!(
            "la version {version} est d'avant la {OLDEST_GO_BACK} : elle n'a pas de manifeste signé, Scriibe ne l'installe pas (installation à la main)"
        ))),
    }
}

/// Compare la version du manifeste à la version installée selon ce qu'on demande. Un manifeste ancien rejoué ne fait jamais redescendre
/// Scriibe hors de « revenir à ».
pub fn check_version(purpose: Purpose, manifest: &str, installed: &str) -> Result<(), ManifestError> {
    use crate::web::update::parse_version;
    let (Some(m), Some(i)) = (parse_version(manifest), parse_version(installed)) else {
        return Err(ManifestError::Version(format!("numéro de version illisible ({manifest} ou {installed})")));
    };
    let fits = match purpose {
        Purpose::Update => m > i,
        Purpose::Reinstall => m == i,
        Purpose::GoBack => m < i,
    };
    if fits {
        return Ok(());
    }
    Err(ManifestError::Version(match purpose {
        Purpose::Update => format!("la version {manifest} n'est pas plus récente que la version installée ({installed})"),
        Purpose::Reinstall => format!("la version {manifest} n'est pas la version installée ({installed})"),
        Purpose::GoBack => format!("la version {manifest} n'est pas plus ancienne que la version installée ({installed})"),
    }))
}

/// Taille puis SHA-256 du fichier complet, avant toute décompression ou exécution.
pub fn check_file(bytes: &[u8], file: &AppFile) -> Result<(), ManifestError> {
    if bytes.len() as u64 != file.size {
        return Err(ManifestError::Size { expected: file.size, got: bytes.len() as u64 });
    }
    if Sha256::digest(bytes).as_slice() != file.sha256 {
        return Err(ManifestError::Sha256);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Clés d'essai propres aux tests (clés privées jetées après avoir signé `testdata/`) ; la C n'est pas acceptée.
    const A: &str = "RWQZZdFBgJCZtXeJ7zCC3EMuBAmiQyDMaMxvNH7aWpGa6eknwaOzwgqQ";
    const B: &str = "RWToaqxwRDX/S0JgVxCsN4nakIUgyJeQfwEA8FRUo58xhBRz0fwdRYCq";
    const KEYS: &[&str] = &[A, B];
    const PROGRAM: &[u8] = b"programme d'essai";

    fn data(name: &str) -> Vec<u8> {
        std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/web/testdata").join(name)).unwrap()
    }

    fn verified(json: &str, sig: &str) -> Result<Manifest, ManifestError> {
        verify(&data(json), &data(sig), KEYS)
    }

    #[test]
    fn a_correct_manifest_is_accepted_with_either_key() {
        for sig in ["good.json.a.sig", "good.json.b.sig"] {
            let m = verified("good.json", sig).unwrap();
            assert_eq!((m.format, m.version.as_str(), m.settings_schema, m.ui_state_version), (1, "9.0.0", 3, 1));
            let mac = m.file_for("macos-arm64").unwrap();
            assert_eq!(mac.signer.as_deref(), Some("6b1bdc4fd16781f1a157c9283da99b954851b087"));
            assert_eq!(check_file(PROGRAM, m.file_for("windows-x64").unwrap()), Ok(()));
        }
    }

    #[test]
    fn a_signature_by_an_unknown_key_is_refused() {
        assert_eq!(verified("good.json", "good.json.c.sig"), Err(ManifestError::Signature));
    }

    #[test]
    fn a_false_signature_is_refused() {
        let sig = String::from_utf8(data("good.json.a.sig")).unwrap();
        let mut lines: Vec<String> = sig.lines().map(String::from).collect();
        // Deuxième ligne : la signature elle-même (base64) ; un caractère changé.
        let line = &mut lines[1];
        let last = line.pop().unwrap();
        line.push(if last == 'A' { 'B' } else { 'A' });
        assert_eq!(verify(&data("good.json"), lines.join("\n").as_bytes(), KEYS), Err(ManifestError::Signature));
        assert_eq!(verify(&data("good.json"), b"pas une signature", KEYS), Err(ManifestError::Signature));
    }

    #[test]
    fn a_manifest_changed_by_one_byte_is_refused() {
        let mut bytes = data("good.json");
        let at = bytes.iter().position(|&b| b == b'9').unwrap();
        bytes[at] = b'8';
        assert_eq!(verify(&bytes, &data("good.json.a.sig"), KEYS), Err(ManifestError::Signature));
    }

    #[test]
    fn a_manifest_too_big_is_refused_before_its_signature_is_read() {
        let big = vec![b' '; MAX_MANIFEST + 1];
        assert_eq!(verify(&big, &data("good.json.a.sig"), KEYS), Err(ManifestError::TooBig));
        assert_eq!(verify(&data("good.json"), &vec![b'x'; MAX_SIGNATURE + 1], KEYS), Err(ManifestError::TooBig));
    }

    #[test]
    fn another_product_is_refused() {
        assert_eq!(verified("product.json", "product.json.a.sig"), Err(ManifestError::Product));
    }

    #[test]
    fn a_different_size_or_sum_is_refused() {
        let m = verified("good.json", "good.json.a.sig").unwrap();
        let file = m.file_for("linux-x64").unwrap();
        assert_eq!(check_file(b"programme d'essai!", file), Err(ManifestError::Size { expected: 17, got: 18 }));
        assert_eq!(check_file(b"programme d'essaI", file), Err(ManifestError::Sha256));
    }

    #[test]
    fn a_manifest_without_this_system_has_no_file_for_it() {
        let m = verified("linux-only.json", "linux-only.json.a.sig").unwrap();
        assert!(m.file_for("linux-x64").is_some());
        assert!(m.file_for("windows-x64").is_none() && m.file_for("macos-arm64").is_none());
    }

    #[test]
    fn an_old_manifest_is_refused_except_to_go_back() {
        let m = verified("old.json", "old.json.a.sig").unwrap();
        assert!(matches!(check_version(Purpose::Update, &m.version, "0.14.0"), Err(ManifestError::Version(_))));
        assert!(matches!(check_version(Purpose::Reinstall, &m.version, "0.14.0"), Err(ManifestError::Version(_))));
        assert_eq!(check_version(Purpose::GoBack, &m.version, "0.14.0"), Ok(()));
        assert_eq!(check_version(Purpose::Reinstall, "0.14.0", "0.14.0"), Ok(()));
        assert_eq!(check_version(Purpose::Update, "0.14.1", "0.14.0"), Ok(()));
        assert!(check_version(Purpose::GoBack, "0.14.0", "0.14.0").is_err());
    }

    #[test]
    fn a_manifest_from_the_future_is_read_and_its_unknown_fields_ignored() {
        // Champs, système, variante et moteurs en plus : l'application reste installable.
        let m = verified("future.json", "future.json.a.sig").unwrap();
        assert_eq!(m.app.len(), 3);
        assert_eq!(check_file(PROGRAM, m.file_for("windows-x64").unwrap()), Ok(()));
        // Ses moteurs (« whisper.cpp », « moteur-inconnu ») sont inconnus de cette version : ignorés sans erreur, une raison chacun.
        assert!(m.engines.list.is_empty());
        assert_eq!(m.engines.ignored.len(), 2, "{:?}", m.engines.ignored);
        assert!(m.engines.ignored.iter().all(|reason| reason.contains("inconnu de cette version")));
    }

    #[test]
    fn engines_are_read_as_an_open_list() {
        // Manifeste du lot 3 (lu après vérification de la signature : ici `parse` seul, sans resigner `testdata/`).
        let mut json: Value = serde_json::from_slice(&data("good.json")).unwrap();
        let sum = "2236724330d4bd19f839c6f7609a96c70c0b8e5f2a6582056ee46a9310f27a12";
        json["engines"] = serde_json::json!({
            "whisper": {"lifecycle": "Server", "version": "v1.9.5", "files": {
                "linux-x64": {"cpu": {"name": "whisper-server-v1.9.5-linux-x64.zip", "size": 10, "sha256": sum, "requiredOptions": ["-ac"]}}
            }},
            "llama": {"lifecycle": "Server", "version": "b8123", "files": {
                "windows-x64": {"vulkan": {"name": "llama-b8123-bin-win-vulkan-x64.zip", "size": 20, "sha256": sum}}
            }},
            "parakeet": {"lifecycle": "PerCall", "version": "v1.9.5", "files": {}},
            "speech": {"lifecycle": "Companion", "version": "1"}
        });
        let m = parse(json.to_string().as_bytes()).unwrap();
        assert_eq!(m.app.len(), 3, "l'application reste installable");
        assert_eq!(m.engines.get("whisper").unwrap().file("linux-x64", "cpu").unwrap().required_options, ["-ac"]);
        assert_eq!(m.engines.get("llama").unwrap().version, "b8123");
        assert_eq!(m.engines.ignored.len(), 2, "{:?}", m.engines.ignored);
        assert!(m.engines.ignored.iter().any(|r| r.contains("« parakeet »")));
        assert!(m.engines.ignored.iter().any(|r| r.contains("« speech »")));
    }

    #[test]
    fn a_newer_format_asks_for_a_manual_update() {
        assert_eq!(verified("format2.json", "format2.json.a.sig"), Err(ManifestError::NewerFormat(2)));
    }

    #[test]
    fn the_published_program_trusts_only_the_two_real_keys() {
        #[cfg(not(feature = "depot-essai"))]
        assert_eq!(trusted_keys(), vec![KEY_CURRENT, KEY_BACKUP]);
        #[cfg(feature = "depot-essai")]
        assert_eq!(trusted_keys(), vec![KEY_CURRENT, KEY_BACKUP, KEY_TEST]);
        assert!(trusted_keys().iter().all(|k| PublicKey::from_base64(k).is_ok()));
    }
}
