//! Moteurs gérés par Scriibe (lot 3 des mises à jour) : l'entrée `engines` du manifeste
//! signé, les dossiers versionnés `engines/<id>/<version>-<variant>/`, le fichier `engines/actuels.json` qui dit lequel sert, et l'ordre
//! de recherche d'un programme (moteur géré d'abord, ou moteurs du système si le réglage avancé le demande).
//!
//! `engines` est une **liste ouverte** : un moteur dont l'identifiant ou le cycle de vie est inconnu de cette version est ignoré sans
//! erreur (la raison est rendue pour une ligne au journal) ; une entrée, un système ou une variante illisibles aussi. Le moteur ajouté
//! après une version est téléchargé et essayé par la version qui le connaît.

use crate::fs::{FileSystem, CURRENT_ENGINES_FILE};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// Verrou des fichiers d'état des moteurs (`actuels.json`, `etat.json`) : chaque écriture relit le fichier puis le réécrit en gardant les
/// autres moteurs ; deux écritures en même temps (deux boutons, la mise à jour et le veilleur du retour automatique) se perdraient l'une
/// l'autre. Un seul verrou pour les deux fichiers : les écritures sont courtes et rares. Un fil qui plante ne le bloque pas.
static FILES: Mutex<()> = Mutex::new(());

pub fn files_lock() -> MutexGuard<'static, ()> {
    FILES.lock().unwrap_or_else(|p| p.into_inner())
}

/// Comment un moteur vit : de là dépend son essai avant bascule (tâche 15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    /// Serveur HTTP lancé à la demande et gardé (`whisper-server`, `llama-server`) : essai par `--help`, `/health` ou `/`, requête courte.
    Server,
    /// Programme lancé à chaque dictée (`parakeet-cli`) : code 0 et texte non vide sur le WAV embarqué en moins de N s.
    PerCall,
    /// Programme compagnon persistant : réponse JSON valide au WAV embarqué en moins de N s.
    Helper,
}

impl Lifecycle {
    pub fn parse(text: &str) -> Option<Lifecycle> {
        match text {
            "Server" => Some(Lifecycle::Server),
            "PerCall" => Some(Lifecycle::PerCall),
            "Helper" => Some(Lifecycle::Helper),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Lifecycle::Server => "Server",
            Lifecycle::PerCall => "PerCall",
            Lifecycle::Helper => "Helper",
        }
    }
}

/// Les moteurs que cette version sait lancer, avec leur cycle de vie. Un moteur du manifeste absent d'ici, ou annoncé avec un autre cycle
/// de vie, est ignoré.
pub const KNOWN_ENGINES: &[(&str, Lifecycle)] = &[("whisper", Lifecycle::Server), ("llama", Lifecycle::Server)];

/// Les systèmes du manifeste (les mêmes clés que `app`).
pub const SYSTEMS: &[&str] = &["windows-x64", "macos-arm64", "linux-x64"];

/// Le fichier d'un moteur pour un système et une variante.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineFile {
    /// Nom du zip dans la Release de Scriibe.
    pub name: String,
    pub size: u64,
    pub sha256: [u8; 32],
    /// Dossier du zip dont le contenu devient le dossier versionné (Mac : `build/bin` du zip de llama.cpp) ; `None` : la racine du zip.
    /// Le programme doit se trouver à la racine du dossier versionné : une 0.14 ou 0.15 le cherche là (R1).
    pub root: Option<String>,
    /// Options que `--help` doit connaître avant la bascule (llama : `REQUIRED_OPTIONS`).
    pub required_options: Vec<String>,
}

/// Un moteur du manifeste que cette version connaît.
#[derive(Debug, Clone, PartialEq)]
pub struct ManagedEngine {
    pub id: String,
    pub lifecycle: Lifecycle,
    /// Identifiant Scriibe de la version épinglée (`b8123`, `b13171.unsloth.fb9792b`) : sert au dossier versionné.
    pub version: String,
    /// Étiquette de la release amont (peut contenir des tirets) ; la version elle-même quand le manifeste ne la dit pas.
    pub tag: String,
    /// Texte court affiché (`b12977 (v1.1.1)`) ; la version quand le manifeste ne le dit pas.
    pub label: String,
    /// Dépôt d'origine, parmi `UPSTREAMS` (absent d'un manifeste d'avant le catalogue).
    pub upstream: Option<String>,
    /// Date d'entrée au catalogue (`AAAA-MM-JJ`).
    pub added: Option<String>,
    /// Vrai pour la version que le banc de mesure recommande (toujours la version par défaut, § 3.2 du cadrage).
    pub recommended: bool,
    /// `(système, variante, fichier)` lisibles ; les autres sont ignorés.
    pub files: Vec<(String, String, EngineFile)>,
}

/// Les dépôts amont acceptés (liste fermée, comme dans les scripts du dépôt) : un autre est refusé.
pub const UPSTREAMS: &[&str] = &["ggml-org/llama.cpp", "ggml-org/whisper.cpp", "unslothai/llama.cpp"];

impl ManagedEngine {
    /// Une version sans autre renseignement : étiquette et libellé égaux à la version.
    pub fn new(id: &str, lifecycle: Lifecycle, version: &str, files: Vec<(String, String, EngineFile)>) -> Self {
        Self {
            id: id.to_string(),
            lifecycle,
            version: version.to_string(),
            tag: version.to_string(),
            label: version.to_string(),
            upstream: None,
            added: None,
            recommended: false,
            files,
        }
    }

    pub fn file(&self, system: &str, variant: &str) -> Option<&EngineFile> {
        self.files.iter().find(|(s, v, _)| s == system && v == variant).map(|(_, _, f)| f)
    }

    /// Les variantes proposées pour ce système, dans l'ordre du manifeste.
    pub fn variants(&self, system: &str) -> Vec<&str> {
        self.files.iter().filter(|(s, _, _)| s == system).map(|(_, v, _)| v.as_str()).collect()
    }
}

/// Ce que cette version retient de `engines`, et ce qu'elle a ignoré (une raison par entrée, pour le journal).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Engines {
    /// Une entrée par moteur : sa version **par défaut** (celle que l'étape de mise à jour installe). Jamais les versions du catalogue,
    /// pour que ce qui parcourt cette liste (mise à jour, premier lancement) ne les installe pas toutes.
    pub list: Vec<ManagedEngine>,
    /// Les autres versions testées de chaque moteur (`catalogue` du manifeste), dans l'ordre du manifeste. Seules ces versions et la
    /// version par défaut sont installables (R1) : rien n'est lu ailleurs.
    pub catalogue: Vec<ManagedEngine>,
    pub ignored: Vec<String>,
}

impl Engines {
    /// La version par défaut du moteur.
    pub fn get(&self, id: &str) -> Option<&ManagedEngine> {
        self.list.iter().find(|e| e.id == id)
    }

    /// Les versions installables d'un moteur : la version par défaut, puis celles du catalogue.
    pub fn versions(&self, id: &str) -> Vec<&ManagedEngine> {
        self.list.iter().chain(self.catalogue.iter()).filter(|e| e.id == id).collect()
    }

    /// Une version installable précise ; `None` pour toute version absente du manifeste (R1).
    pub fn version(&self, id: &str, version: &str) -> Option<&ManagedEngine> {
        self.versions(id).into_iter().find(|e| e.version == version)
    }
}

/// Lit `engines` (objet `{id: entrée}`) ; absent ou d'un autre type : aucun moteur, sans erreur.
pub fn parse_engines(value: &Value, known: &[(&str, Lifecycle)]) -> Engines {
    let mut out = Engines::default();
    let Some(entries) = value.as_object() else {
        if !value.is_null() {
            out.ignored.push("engines n'est pas un objet : ignoré".into());
        }
        return out;
    };
    for (id, entry) in entries {
        match parse_engine(id, entry, known) {
            Ok(engine) => {
                parse_catalogue(&engine, &entry["catalogue"], &mut out);
                out.list.push(engine);
            }
            Err(why) => out.ignored.push(format!("moteur « {id} » ignoré : {why}")),
        }
    }
    out
}

/// Les versions du catalogue d'un moteur. Une entrée illisible, en double, ou qui se dit recommandée est ignorée avec sa raison, jamais
/// une erreur : le moteur garde sa version par défaut.
fn parse_catalogue(default: &ManagedEngine, value: &Value, out: &mut Engines) {
    let id = &default.id;
    let items = match value {
        Value::Null => return,
        Value::Array(items) => items,
        _ => {
            out.ignored.push(format!("moteur « {id} » : catalogue illisible, ignoré"));
            return;
        }
    };
    for item in items {
        let at = item["version"].as_str().unwrap_or("?");
        let parsed = if item["recommended"].is_null() {
            parse_version(id, default.lifecycle, item)
        } else {
            Err("recommandée seulement en tête du moteur".to_string())
        };
        match parsed {
            Ok(engine) if engine.version == default.version || out.catalogue.iter().any(|e| e.id == *id && e.version == engine.version) => {
                out.ignored.push(format!("moteur « {id} », version « {} » : déjà au manifeste, ignorée", engine.version));
            }
            Ok(engine) => out.catalogue.push(engine),
            Err(why) => out.ignored.push(format!("moteur « {id} », version « {at} » du catalogue ignorée : {why}")),
        }
    }
}

fn parse_engine(id: &str, entry: &Value, known: &[(&str, Lifecycle)]) -> Result<ManagedEngine, String> {
    let Some(&(_, expected)) = known.iter().find(|(k, _)| *k == id) else {
        return Err("inconnu de cette version".into());
    };
    let lifecycle = entry["lifecycle"].as_str().ok_or("cycle de vie absent")?;
    let lifecycle = Lifecycle::parse(lifecycle).ok_or_else(|| format!("cycle de vie « {lifecycle} » inconnu de cette version"))?;
    if lifecycle != expected {
        return Err(format!("cycle de vie {} au lieu de {}", lifecycle.name(), expected.name()));
    }
    parse_version(id, lifecycle, entry)
}

/// Une version : celle du haut du moteur ou une entrée du catalogue (mêmes champs).
fn parse_version(id: &str, lifecycle: Lifecycle, entry: &Value) -> Result<ManagedEngine, String> {
    let version = entry["version"].as_str().filter(|v| is_plain_name(v)).ok_or("version absente ou illisible")?;
    let mut files = Vec::new();
    for &system in SYSTEMS {
        let Some(variants) = entry["files"][system].as_object() else { continue };
        for (variant, file) in variants {
            if !is_variant_name(variant) {
                continue;
            }
            if let Some(file) = engine_file(file) {
                files.push((system.to_string(), variant.clone(), file));
            }
        }
    }
    let mut engine = ManagedEngine::new(id, lifecycle, version, files);
    match &entry["tag"] {
        Value::Null => {}
        Value::String(tag) if is_tag(tag) => engine.tag = tag.clone(),
        _ => return Err("étiquette amont illisible".into()),
    }
    match &entry["upstream"] {
        Value::Null => {}
        Value::String(repo) if UPSTREAMS.contains(&repo.as_str()) => engine.upstream = Some(repo.clone()),
        _ => return Err("dépôt d'origine hors de la liste acceptée".into()),
    }
    if let Some(label) = entry["label"].as_str().filter(|l| is_label(l)) {
        engine.label = label.to_string();
    }
    engine.added = entry["added"].as_str().filter(|d| is_date(d)).map(str::to_string);
    engine.recommended = entry["recommended"].is_object();
    Ok(engine)
}

/// Une variante illisible est ignorée : ce système n'a alors pas cette variante.
fn engine_file(entry: &Value) -> Option<EngineFile> {
    let name = entry["name"].as_str().filter(|n| !n.is_empty() && !n.contains(['/', '\\']))?;
    let size = entry["size"].as_u64().filter(|&s| s > 0)?;
    let sha256 = parse_sha256(entry["sha256"].as_str()?)?;
    let root = match &entry["root"] {
        Value::Null => None,
        Value::String(r) if is_relative_path(r) => Some(r.clone()),
        _ => return None,
    };
    let required_options = match &entry["requiredOptions"] {
        Value::Null => Vec::new(),
        Value::Array(list) => list.iter().map(|o| o.as_str().map(str::to_string)).collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
    Some(EngineFile { name: name.to_string(), size, sha256, root, required_options })
}

/// 64 chiffres hexadécimaux.
pub fn parse_sha256(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
}

/// Une version de moteur : lettres, chiffres, `.` et `_`, sans tiret (le tiret sépare la version de la variante dans le nom du dossier).
pub fn is_plain_name(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && !text.starts_with('.')
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

/// Étiquette de release amont : comme une version, mais le tiret est permis (`b13171-mix-fb9792b`).
pub fn is_tag(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && !text.starts_with(['.', '-'])
        && text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Libellé affiché : une ligne courte, sans caractère de commande.
fn is_label(text: &str) -> bool {
    !text.trim().is_empty() && text.chars().count() <= 64 && !text.chars().any(char::is_control)
}

/// `AAAA-MM-JJ`.
fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

/// Une variante : minuscules et chiffres (`cpu`, `vulkan`, `metal`).
pub fn is_variant_name(text: &str) -> bool {
    !text.is_empty() && text.len() <= 32 && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// Chemin relatif sans `..` ni racine (`build/bin`).
fn is_relative_path(text: &str) -> bool {
    !text.is_empty()
        && !text.contains('\\')
        && text.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
        && !text.contains(':')
}

/// Nom du dossier versionné : `b8123-vulkan`, `v1.9.5-cpu`.
pub fn folder_name(version: &str, variant: &str) -> Option<String> {
    (is_plain_name(version) && is_variant_name(variant)).then(|| format!("{version}-{variant}"))
}

/// `engines/<id>/<version>-<variant>/`.
pub fn version_folder(engines: &Path, id: &str, version: &str, variant: &str) -> Option<PathBuf> {
    let folder = folder_name(version, variant)?;
    KNOWN_ENGINES.iter().any(|(k, _)| *k == id).then(|| engines.join(id).join(folder))
}

/// Version et variante lues dans le nom d'un dossier versionné (`b8123-vulkan` → `b8123`, `vulkan`) ; un dossier sans variante
/// (`v1.9.5`) n'a que sa version.
pub fn describe_folder(folder: &str) -> (String, Option<String>) {
    match folder.rsplit_once('-') {
        Some((version, variant)) if is_plain_name(version) && is_variant_name(variant) => (version.to_string(), Some(variant.to_string())),
        _ => (folder.to_string(), None),
    }
}

/// Le dossier versionné en service pour ce moteur, d'après le contenu d'`actuels.json`.
pub fn current_folder(text: Option<&str>, id: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text?).ok()?;
    let folder = value.get(id)?.as_str()?;
    (!folder.is_empty() && folder != "." && folder != ".." && !folder.contains(['/', '\\', ':'])).then(|| folder.to_string())
}

/// Le contenu d'`actuels.json` après la bascule de `id` vers `folder` : les autres clés sont gardées telles quelles (un moteur rangé par
/// une version plus récente, que celle-ci ne connaît pas, n'est pas oublié) ; un fichier illisible repart de zéro.
pub fn with_current(text: Option<&str>, id: &str, folder: &str) -> String {
    let mut map: Map<String, Value> =
        text.and_then(|t| serde_json::from_str::<Value>(t).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default();
    map.insert(id.to_string(), Value::String(folder.to_string()));
    let mut out = serde_json::to_string_pretty(&Value::Object(map)).unwrap_or_default();
    out.push('\n');
    out
}

/// Réécrit `engines/actuels.json` de façon atomique : fichier temporaire du même dossier, `fsync`, renommage, puis `fsync` du dossier
/// (Unix). Une coupure laisse l'ancien fichier ou le nouveau, jamais un fichier à moitié écrit.
pub fn write_current(engines: &Path, id: &str, folder: &str) -> std::io::Result<()> {
    let _files = files_lock();
    write_current_locked(engines, id, folder)
}

/// `write_current` pour qui tient déjà `files_lock` (le verrou ne se prend pas deux fois).
pub fn write_current_locked(engines: &Path, id: &str, folder: &str) -> std::io::Result<()> {
    if !KNOWN_ENGINES.iter().any(|(k, _)| *k == id) || current_folder(Some(&with_current(None, id, folder)), id).is_none() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("moteur ou dossier refusé ({id}, {folder})")));
    }
    std::fs::create_dir_all(engines)?;
    let path = engines.join(CURRENT_ENGINES_FILE);
    let text = with_current(std::fs::read_to_string(&path).ok().as_deref(), id, folder);
    write_atomic(&path, text.as_bytes())
}

/// Écrit un fichier de façon atomique : fichier temporaire du même dossier, `fsync`, renommage, puis `fsync` du dossier (Unix).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().ok_or_else(|| std::io::Error::other("fichier sans dossier"))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let written = (|| {
        let mut file = std::fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        rename_retried(&temp, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written?;
    #[cfg(unix)]
    if let Ok(dir) = std::fs::File::open(dir) {
        let _ = dir.sync_all();
    }
    Ok(())
}

/// Réessaie une opération qui échoue (`attempts` essais en tout), avec un délai qui double (4 s au plus) ; `sleep` rend le temps
/// simulable dans les essais.
pub fn retry<T>(
    attempts: u32,
    first_delay: Duration,
    sleep: &dyn Fn(Duration),
    mut operation: impl FnMut() -> std::io::Result<T>,
) -> std::io::Result<T> {
    let mut delay = first_delay;
    let mut attempt = 1;
    loop {
        match operation() {
            Ok(value) => return Ok(value),
            Err(e) if attempt >= attempts => return Err(e),
            Err(_) => {
                sleep(delay);
                delay = (delay * 2).min(Duration::from_secs(4));
                attempt += 1;
            }
        }
    }
}

/// Renomme un dossier (le dossier d'essai d'un moteur devient son dossier versionné). Sous Windows, un antivirus qui analyse les
/// programmes qu'on vient de décompresser tient le dossier ouvert : huit essais, de 250 ms à 4 s, quelques secondes en tout. Ailleurs, un
/// seul essai (un échec y est une vraie erreur).
pub fn rename_dir_retried(from: &Path, to: &Path) -> std::io::Result<()> {
    let attempts = if cfg!(windows) { 8 } else { 1 };
    retry(attempts, Duration::from_millis(250), &std::thread::sleep, || std::fs::rename(from, to))
}

/// Windows : un antivirus ou l'indexation peut tenir le fichier un instant ; quelques essais rapprochés.
fn rename_retried(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut last = None;
    for attempt in 0..5 {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) => last = Some(e),
        }
        if cfg!(windows) && attempt < 4 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        } else {
            break;
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("renommage impossible")))
}

/// D'où vient le programme trouvé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Dossier versionné désigné par `actuels.json` : vérifié par le manifeste.
    Managed,
    /// Rangé par Scriibe avant le lot 3 (à côté de l'appli, `engines/<id>/`) : version inconnue.
    App,
    /// Installé hors de Scriibe (Homebrew, `/usr/bin`, `PATH`).
    System,
}

impl Origin {
    pub fn name(self) -> &'static str {
        match self {
            Origin::Managed => "managed",
            Origin::App => "app",
            Origin::System => "system",
        }
    }
}

/// Le programme d'un moteur, partagé par ses lanceurs (Whisper : serveur normal et serveur court) : le retour automatique d'un moteur
/// le change en cours de route (`set`), sans relancer Scriibe.
#[derive(Debug, Default)]
pub struct Binary(std::sync::Mutex<Option<(PathBuf, Origin)>>);

impl Binary {
    pub fn new(found: Option<(PathBuf, Origin)>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self(std::sync::Mutex::new(found)))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(PathBuf, Origin)>> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn path(&self) -> Option<PathBuf> {
        self.lock().as_ref().map(|(p, _)| p.clone())
    }

    pub fn origin(&self) -> Option<Origin> {
        self.lock().as_ref().map(|(_, o)| *o)
    }

    pub fn set(&self, path: PathBuf, origin: Origin) {
        *self.lock() = Some((path, origin));
    }
}

/// Contrôle avant lancement d'un programme : seulement s'il est **géré** (dossier versionné de Scriibe) ; un moteur du système, ou rangé
/// avant les moteurs gérés, n'est pas contrôlé (choix explicite de la personne, dit par l'écran).
pub fn verify_managed(binary: &Binary, program: &Path, label: &str) -> Result<(), String> {
    if binary.origin() != Some(Origin::Managed) {
        return Ok(());
    }
    let (Some(folder), Some(name)) = (program.parent(), program.file_name()) else { return Ok(()) };
    crate::engine_update::verify_folder(folder, &name.to_string_lossy(), label)
}

/// Les emplacements où chercher un programme, par origine.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub managed: Option<PathBuf>,
    pub app: Vec<PathBuf>,
    pub system: Vec<PathBuf>,
}

/// Ordre de recherche (§ 4.4) : le moteur géré, puis celui rangé par Scriibe avant le lot 3, puis le système (dossiers habituels, puis
/// `PATH`). Avec `prefer_system` (réglage avancé « moteurs du système », pour qui installe ou compile les moteurs lui-même), le système
/// passe d'abord ; le géré reste le recours.
pub fn search(
    fs: &dyn FileSystem,
    name: &str,
    places: &Places,
    path_var: Option<&std::ffi::OsStr>,
    prefer_system: bool,
) -> Option<(PathBuf, Origin)> {
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let path_dirs: Vec<PathBuf> = path_var.map(|p| std::env::split_paths(p).map(|dir| dir.join(&file)).collect()).unwrap_or_default();
    let managed = places.managed.iter().map(|p| (p, Origin::Managed));
    let app = places.app.iter().map(|p| (p, Origin::App));
    let system = places.system.iter().chain(path_dirs.iter()).map(|p| (p, Origin::System));
    let order: Vec<(&PathBuf, Origin)> =
        if prefer_system { system.chain(managed).chain(app).collect() } else { managed.chain(app).chain(system).collect() };
    order.into_iter().find(|(p, _)| fs.exists(p)).map(|(p, o)| (p.clone(), o))
}

/// Ce que l'interface montre d'un moteur trouvé : son origine et, pour un moteur géré, sa version et sa variante.
pub fn describe(found: Option<&(PathBuf, Origin)>, current: Option<&str>) -> Value {
    let Some((path, origin)) = found else {
        return Value::Null;
    };
    let (version, variant) = match (origin, current) {
        (Origin::Managed, Some(folder)) => {
            let (v, variant) = describe_folder(folder);
            (Some(v), variant)
        }
        _ => (None, None),
    };
    serde_json::json!({"path": path.display().to_string(), "origin": origin.name(), "version": version, "variant": variant})
}

/// Le verrou livré avec cette version : le catalogue du manifeste signé de cette même version, lisible sans réseau pour **afficher**
/// (libellé, « par défaut », « recommandée »). Il ne sert jamais à installer : seules les entrées du manifeste signé le sont (R1).
const EMBEDDED_LOCK: &str = include_str!("../../../engines.lock.json");

/// Une version du catalogue livré, telle que l'écran la montre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedVersion {
    pub version: String,
    pub label: String,
    pub is_default: bool,
    pub recommended: bool,
    /// Version amont installée directement : hors du manifeste signé.
    pub unverified: bool,
}

/// Les versions d'un moteur au catalogue livré avec cette version de Scriibe, la version par défaut d'abord.
pub fn embedded_versions(id: &str) -> Vec<ListedVersion> {
    listed_versions(EMBEDDED_LOCK, id)
}

fn listed_versions(lock_text: &str, id: &str) -> Vec<ListedVersion> {
    let Ok(lock) = serde_json::from_str::<Value>(lock_text) else { return Vec::new() };
    let engine = &lock["engines"][id];
    let make = |entry: &Value, is_default: bool| {
        let version = entry["version"].as_str().filter(|v| is_plain_name(v))?;
        let label = entry["label"].as_str().filter(|l| is_label(l)).unwrap_or(version);
        Some(ListedVersion {
            version: version.into(),
            label: label.into(),
            is_default,
            recommended: is_default && entry["recommended"].is_object(),
            unverified: false,
        })
    };
    let mut out: Vec<ListedVersion> = make(engine, true).into_iter().collect();
    for entry in engine["catalogue"].as_array().into_iter().flatten() {
        out.extend(make(entry, false));
    }
    out
}

/// `describe` complété, pour un moteur géré, de son libellé et de son rôle au catalogue (`default`, `recommended`, `catalogue`) ; `null`
/// pour une version qui n'y figure plus (rangée par une version plus ancienne de Scriibe).
pub fn annotate(described: Value, id: &str) -> Value {
    annotate_with(described, &embedded_versions(id))
}

fn annotate_with(mut described: Value, listed: &[ListedVersion]) -> Value {
    if described["origin"] != "managed" {
        return described;
    }
    let found = described["version"].as_str().and_then(|v| listed.iter().find(|l| l.version == v));
    let (label, role) = match found {
        Some(l) => (
            Value::from(l.label.clone()),
            Value::from(if l.recommended {
                "recommended"
            } else if l.is_default {
                "default"
            } else {
                "catalogue"
            }),
        ),
        None => (Value::Null, Value::Null),
    };
    described["label"] = label;
    described["role"] = role;
    described
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SUM: &str = "2236724330d4bd19f839c6f7609a96c70c0b8e5f2a6582056ee46a9310f27a12";

    fn llama() -> Value {
        json!({
            "lifecycle": "Server",
            "version": "b8123",
            "files": {
                "windows-x64": {
                    "cpu": {"name": "llama-b8123-bin-win-cpu-x64.zip", "size": 10, "sha256": SUM, "requiredOptions": ["--jinja", "-md"]},
                    "vulkan": {"name": "llama-b8123-bin-win-vulkan-x64.zip", "size": 20, "sha256": SUM, "requiredOptions": ["--jinja"]}
                },
                "macos-arm64": {"metal": {"name": "llama-b8123-bin-macos-arm64.zip", "size": 30, "sha256": SUM, "root": "build/bin"}},
                "riscv-64": {"cpu": {"name": "x.zip", "size": 1, "sha256": SUM}}
            },
            "notes": "champ inconnu"
        })
    }

    #[test]
    fn a_known_engine_is_read_with_its_systems_and_variants() {
        let engines = parse_engines(&json!({"llama": llama()}), KNOWN_ENGINES);
        assert!(engines.ignored.is_empty(), "{:?}", engines.ignored);
        let llama = engines.get("llama").unwrap();
        assert_eq!((llama.lifecycle, llama.version.as_str()), (Lifecycle::Server, "b8123"));
        assert_eq!(llama.variants("windows-x64"), ["cpu", "vulkan"]);
        assert_eq!(llama.file("windows-x64", "cpu").unwrap().required_options, ["--jinja", "-md"]);
        assert_eq!(llama.file("macos-arm64", "metal").unwrap().root.as_deref(), Some("build/bin"));
        assert!(llama.variants("riscv-64").is_empty(), "système inconnu ignoré");
    }

    #[test]
    fn an_unknown_engine_or_lifecycle_is_ignored_without_error() {
        let manifest = json!({
            "llama": llama(),
            "parakeet": {"lifecycle": "PerCall", "version": "v1.9.5", "files": {}},
            "whisper": {"lifecycle": "Daemon", "version": "v1.9.5", "files": {}},
            "apple": {"lifecycle": "Helper"}
        });
        let engines = parse_engines(&manifest, KNOWN_ENGINES);
        assert_eq!(engines.list.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["llama"], "le moteur connu reste lu");
        assert_eq!(engines.ignored.len(), 3, "{:?}", engines.ignored);
        assert!(engines.ignored.iter().any(|l| l.contains("« parakeet »") && l.contains("inconnu de cette version")));
        assert!(engines.ignored.iter().any(|l| l.contains("« whisper »") && l.contains("« Daemon » inconnu")));
        // Une version qui connaît `PerCall` pour parakeet le lit.
        let later = parse_engines(&manifest, &[("parakeet", Lifecycle::PerCall)]);
        assert_eq!(later.get("parakeet").map(|e| e.lifecycle), Some(Lifecycle::PerCall));
    }

    #[test]
    fn a_known_engine_announced_with_another_lifecycle_is_ignored() {
        let engines = parse_engines(&json!({"whisper": {"lifecycle": "Helper", "version": "v2", "files": {}}}), KNOWN_ENGINES);
        assert!(engines.list.is_empty());
        assert!(engines.ignored[0].contains("Helper au lieu de Server"));
    }

    #[test]
    fn unreadable_entries_and_variants_are_dropped_alone() {
        let mut bad = llama();
        bad["files"]["windows-x64"]["vulkan"]["sha256"] = json!("court");
        bad["files"]["windows-x64"]["Vulkan GPU"] = bad["files"]["windows-x64"]["cpu"].clone();
        bad["files"]["macos-arm64"]["metal"]["root"] = json!("../..");
        let engines = parse_engines(&json!({"llama": bad, "whisper": {"lifecycle": "Server", "version": "../v1"}}), KNOWN_ENGINES);
        assert_eq!(engines.get("llama").unwrap().variants("windows-x64"), ["cpu"]);
        assert!(engines.get("llama").unwrap().variants("macos-arm64").is_empty(), "racine qui sort du dossier refusée");
        assert!(engines.ignored.iter().any(|l| l.contains("« whisper »") && l.contains("version")));
        assert_eq!(parse_engines(&Value::Null, KNOWN_ENGINES), Engines::default(), "engines absent : rien, sans erreur");
        assert_eq!(parse_engines(&json!([1, 2]), KNOWN_ENGINES).ignored.len(), 1);
    }

    #[test]
    fn versioned_folders_are_named_by_version_and_variant() {
        let engines = Path::new("engines");
        assert_eq!(version_folder(engines, "llama", "b8123", "vulkan"), Some(engines.join("llama").join("b8123-vulkan")));
        assert_eq!(version_folder(engines, "whisper", "v1.9.5", "cpu"), Some(engines.join("whisper").join("v1.9.5-cpu")));
        for (id, version, variant) in
            [("llama", "../b1", "cpu"), ("llama", "b1-rc", "cpu"), ("llama", "b1", "Vulkan"), ("autre", "b1", "cpu")]
        {
            assert_eq!(version_folder(engines, id, version, variant), None, "{id} {version} {variant}");
        }
        assert_eq!(describe_folder("b8123-vulkan"), ("b8123".into(), Some("vulkan".into())));
        assert_eq!(describe_folder("v1.9.5"), ("v1.9.5".into(), None), "dossier sans variante (lu dès 0.14)");
    }

    #[test]
    fn actuels_json_keeps_the_engines_it_does_not_know() {
        let before = r#"{"whisper": "v1.9.5-cpu", "parakeet": "v2-cpu", "llama": "b1-cpu"}"#;
        let after = with_current(Some(before), "llama", "b8123-vulkan");
        assert_eq!(current_folder(Some(&after), "llama").as_deref(), Some("b8123-vulkan"));
        assert_eq!(current_folder(Some(&after), "parakeet").as_deref(), Some("v2-cpu"));
        assert_eq!(current_folder(Some(&after), "whisper").as_deref(), Some("v1.9.5-cpu"));
        // Ce qu'une 0.14 lit (`fs::managed_candidate`) : le même dossier.
        let read_by_014 = crate::fs::managed_candidate(Path::new("e"), "llama", "llama-server", Some(&after));
        assert_eq!(read_by_014, Some(Path::new("e").join("llama").join("b8123-vulkan").join("llama-server")));
        assert_eq!(current_folder(Some(&with_current(Some("illisible"), "whisper", "v1-cpu")), "whisper").as_deref(), Some("v1-cpu"));
    }

    #[test]
    fn actuels_json_is_rewritten_whole_and_leaves_no_temporary_file() {
        let dir = std::env::temp_dir().join(format!("scriibe-actuels-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_current(&dir, "whisper", "v1.9.5-cpu").unwrap();
        write_current(&dir, "llama", "b8123-vulkan").unwrap();
        let text = std::fs::read_to_string(dir.join(CURRENT_ENGINES_FILE)).unwrap();
        assert_eq!(current_folder(Some(&text), "whisper").as_deref(), Some("v1.9.5-cpu"));
        assert_eq!(current_folder(Some(&text), "llama").as_deref(), Some("b8123-vulkan"));
        assert!(write_current(&dir, "llama", "../x").is_err(), "dossier qui sortirait refusé");
        assert!(write_current(&dir, "autre", "b1-cpu").is_err(), "moteur inconnu refusé");
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|e| e.file_name()).collect();
        assert_eq!(names, [std::ffi::OsString::from(CURRENT_ENGINES_FILE)], "aucun fichier temporaire laissé");
        let _ = std::fs::remove_dir_all(dir);
    }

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

    fn places() -> Places {
        let engines = Path::new("/data").join("engines");
        Places {
            managed: Some(engines.join("llama").join("b8123-vulkan").join("llama-server")),
            app: vec![engines.join("llama").join("llama-server")],
            system: vec![Path::new("/opt/homebrew/bin").join("llama-server")],
        }
    }

    #[test]
    fn search_order_takes_the_managed_engine_first_unless_the_setting_prefers_the_system() {
        let p = places();
        let managed = p.managed.clone().unwrap();
        let app = p.app[0].clone();
        let system = p.system[0].clone();
        let every = Files(vec![managed.clone(), app.clone(), system.clone()]);
        // Avec un moteur système : le géré d'abord, sauf réglage « moteurs du système ».
        assert_eq!(search(&every, "llama-server", &p, None, false), Some((managed.clone(), Origin::Managed)));
        assert_eq!(search(&every, "llama-server", &p, None, true), Some((system.clone(), Origin::System)));
        // Sans moteur système : le géré, réglage ou non.
        let no_system = Files(vec![managed.clone(), app.clone()]);
        assert_eq!(search(&no_system, "llama-server", &p, None, false), Some((managed.clone(), Origin::Managed)));
        assert_eq!(search(&no_system, "llama-server", &p, None, true), Some((managed.clone(), Origin::Managed)));
        // Sans moteur géré : celui rangé par Scriibe avant le lot 3 passe avant le système ; le système seul reste trouvé.
        assert_eq!(search(&Files(vec![app.clone(), system.clone()]), "llama-server", &p, None, false), Some((app, Origin::App)));
        assert_eq!(search(&Files(vec![system.clone()]), "llama-server", &p, None, false), Some((system, Origin::System)));
        assert_eq!(search(&Files(vec![]), "llama-server", &p, None, true), None);
    }

    #[test]
    fn the_path_counts_as_system() {
        let p = places();
        let managed = p.managed.clone().unwrap();
        let bin = Path::new("/home/moi/bin");
        let file = bin.join(if cfg!(windows) { "llama-server.exe" } else { "llama-server" });
        let path_var = std::env::join_paths([bin]).unwrap();
        let fs = Files(vec![managed.clone(), file.clone()]);
        assert_eq!(search(&fs, "llama-server", &p, Some(&path_var), false), Some((managed, Origin::Managed)));
        assert_eq!(search(&fs, "llama-server", &p, Some(&path_var), true), Some((file, Origin::System)));
    }

    #[test]
    fn the_version_shown_is_that_of_the_managed_folder() {
        let managed = (PathBuf::from("/e/llama/b8123-vulkan/llama-server"), Origin::Managed);
        let shown = describe(Some(&managed), Some("b8123-vulkan"));
        assert_eq!(
            (shown["origin"].as_str(), shown["version"].as_str(), shown["variant"].as_str()),
            (Some("managed"), Some("b8123"), Some("vulkan"))
        );
        let system = (PathBuf::from("/opt/homebrew/bin/llama-server"), Origin::System);
        let shown = describe(Some(&system), Some("b8123-vulkan"));
        assert_eq!((shown["origin"].as_str(), shown["version"].as_str()), (Some("system"), None), "version d'un moteur système inconnue");
        assert!(describe(None, None).is_null());
    }
}
