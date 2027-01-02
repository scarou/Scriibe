//! Téléchargements proposés par la page d'essais. Rien ne part sans que la personne ait vu le nom, la taille et la source, puis confirmé.
//! Les noms de fichiers sont résolus à l'instant (API de GitHub et de Hugging Face) : on affiche la vraie taille avant de télécharger.

use super::hub;
use super::update::OpenFailure;
use scriibe_core::offline::Outgoing;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

pub use super::catalog::ITEMS;

/// Le moteur et la variante que désigne un bouton de programme (`kind` « program »). Les fichiers viennent **du manifeste signé de la
/// version installée** (§ 4.1, § 4.2) : zips de la Release de Scriibe, taille et SHA-256 vérifiés avant toute décompression ; plus aucune
/// recherche « parmi les dernières Releases » de `ggml-org`.
fn engine_of(id: &str) -> Option<(&'static str, &'static str)> {
    super::catalog::item(id).and_then(|i| i.engine)
}

/// Les modèles que seul l'assistant de départ installe (ses chaînes « petit modèle » et « carte graphique », mesurées avec eux) : la carte
/// « Modèles recommandés » ne les montre plus, elle ne propose que des modèles essayés avec Scriibe (Gemma 4 E4B pour la mise au propre).
pub const ASSISTANT_ONLY: [&str; 2] = ["qwen-1.5b", "qwen-3b"];

/// La page ne montre que les programmes de son système (liste par système : `catalog::ITEMS`) ; Homebrew reste possible sur Mac, la page
/// l'explique.
pub fn offered(id: &str) -> bool {
    super::catalog::offered_on(id, super::catalog::System::current())
}

#[derive(Debug, Clone)]
pub struct Resolved {
    pub name: String,
    pub size: u64,
    pub url: String,
    /// Dossier où le fichier (ou le contenu du zip) est rangé.
    pub dest: PathBuf,
    /// Un moteur du manifeste : zip vérifié (taille, SHA-256), décompressé dans son dossier versionné, mis en service par `actuels.json`.
    /// `None` : un modèle, rangé tel quel dans `dest`.
    pub engine: Option<EngineInstall>,
    /// SHA-256 attendu d'un modèle épinglé (`catalog::MODEL_SOURCES`) : `fetch` le compare à la réception et supprime un fichier qui ne
    /// correspond pas. `None` : un fichier choisi sur Hugging Face, ou un modèle pas encore épinglé (rien à comparer).
    pub sha256: Option<[u8; 32]>,
}

/// Ce que le manifeste dit d'un moteur à installer.
#[derive(Debug, Clone)]
pub struct EngineInstall {
    pub id: String,
    /// Nom du dossier versionné (`b12859-vulkan`) : `dest` est `engines/<id>/<dossier>`.
    pub folder: String,
    pub variant: String,
    /// Le moteur tel que le manifeste signé le décrit (version, fichiers) : c'est lui que `engine_update` télécharge, essaie et bascule.
    pub engine: scriibe_engines::managed::ManagedEngine,
    /// Adresse du zip dans la Release de Scriibe.
    pub url: String,
    /// Vrai : installé puis mis en service (essai, bascule). Faux (« Installer » d'une version du catalogue) : installé à côté seulement.
    pub switch: bool,
    /// Vrai : la version par défaut du manifeste (la mettre en service efface le choix de l'utilisateur).
    pub default: bool,
    /// Vrai : version amont (archive de l'auteur, `url` chez lui), hors du manifeste signé.
    pub upstream: bool,
}

/// `llama-metal@b12977` (installer et mettre en service) ou `llama-metal@b12977#a-cote` (installer à côté, sans bascule) : le programme
/// de la page Installation, puis la version du catalogue voulue. Sans `@`, la version par défaut du manifeste.
fn split_version(id: &str) -> (&str, Option<(&str, bool)>) {
    match id.split_once('@') {
        Some((base, rest)) => match rest.split_once('#') {
            Some((version, "a-cote")) => (base, Some((version, false))),
            _ => (base, Some((rest, true))),
        },
        None => (id, None),
    }
}

/// Installe un moteur du manifeste **comme la mise à jour** : téléchargement plafonné et en https seulement (reprise du `.part`), taille et
/// SHA-256 vérifiés, essai par cycle de vie avec les modèles configurés, puis seulement bascule. Fourni par `engines_step::installer`
/// (il a besoin des réglages, du chef d'orchestre et des serveurs). Le second argument rend compte de la progression du téléchargement.
pub type EngineInstaller = Arc<dyn Fn(&EngineInstall, &dyn Fn(u64, u64)) -> Result<(), String> + Send + Sync>;

#[derive(Debug, Clone, PartialEq)]
pub enum Progress {
    /// Dans une installation en suite (l'accueil), pas encore son tour.
    Queued,
    Running {
        done: u64,
        total: u64,
    },
    Done,
    Failed(String),
}

#[derive(Default)]
pub struct Downloads {
    progress: Mutex<HashMap<String, Progress>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(15)).timeout_read(Duration::from_secs(60)).build()
}

/// Second rempart du hors ligne strict (C2, R2) : la route a déjà refusé, mais un appelant oublié ne passe pas non plus.
fn refuse_if_strict(what: Outgoing) -> Result<(), String> {
    scriibe_core::offline::network_refusal(what).map_or(Ok(()), |message| Err(message.to_string()))
}

/// Un lecteur qui s'arrête dès que la case « Hors ligne strict » est cochée : un téléchargement en cours est coupé au prochain morceau
/// (le fichier partiel reste, comme pour une annulation).
pub(crate) struct StrictReader<R> {
    pub(crate) inner: R,
    pub(crate) what: Outgoing,
}

impl<R: std::io::Read> std::io::Read for StrictReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if let Some(message) = scriibe_core::offline::network_refusal(self.what) {
            return Err(std::io::Error::other(message));
        }
        self.inner.read(buf)
    }
}

fn get_json(url: &str, what: Outgoing) -> Result<Value, String> {
    refuse_if_strict(what)?;
    let response = agent()
        .get(url)
        .set("User-Agent", "scriibe")
        .set("Accept", "application/json")
        .timeout(Duration::from_secs(30))
        .call()
        .map_err(|e| format!("{url} : {e}"))?;
    serde_json::from_reader(response.into_reader()).map_err(|e| format!("réponse illisible de {url} ({e})"))
}

/// Comme `get_json`, avec des paramètres d'adresse (encodés par `ureq`).
fn get_json_query(url: &str, query: &[(&str, &str)], what: Outgoing) -> Result<Value, String> {
    refuse_if_strict(what)?;
    let mut request = agent().get(url).set("User-Agent", "scriibe").set("Accept", "application/json").timeout(Duration::from_secs(30));
    for (key, value) in query {
        request = request.query(key, value);
    }
    let response = request.call().map_err(|e| format!("{url} : {e}"))?;
    serde_json::from_reader(response.into_reader()).map_err(|e| format!("réponse illisible de {url} ({e})"))
}

/// Les fichiers d'un dépôt Hugging Face qu'on peut prendre comme modèle de ce genre, avec leur taille.
pub fn hub_list(repo: &str, kind: hub::Kind) -> Result<Vec<hub::HubFile>, String> {
    if !hub::valid_repo(repo) {
        return Err(format!("« {repo} » n'est pas un nom de dépôt (attendu : propriétaire/nom)"));
    }
    let tree = get_json(&format!("https://huggingface.co/api/models/{repo}/tree/main"), Outgoing::HubSearch)?;
    Ok(hub::files_from_tree(&tree, kind))
}

/// Des dépôts Hugging Face qui correspondent à ces mots (les modèles GGUF pour la mise au propre).
pub fn hub_search(words: &str, kind: hub::Kind, sort: &str) -> Result<Vec<hub::HubRepo>, String> {
    let mut query = vec![("search", words), ("sort", hub::sort_key(sort)), ("direction", "-1"), ("limit", "15")];
    if kind == hub::Kind::Llama {
        query.push(("filter", "gguf"));
    }
    Ok(hub::repos_from_search(&get_json_query("https://huggingface.co/api/models", &query, Outgoing::HubSearch)?))
}

/// Taille d'un fichier d'un dépôt Hugging Face.
fn hub_file(repo: &str, file: &str) -> Result<(String, u64, String), String> {
    let tree = get_json(&format!("https://huggingface.co/api/models/{repo}/tree/main"), Outgoing::ModelDownload)?;
    let entries = tree.as_array().ok_or("liste de fichiers illisible")?;
    match entries.iter().find(|e| e["path"].as_str() == Some(file)) {
        Some(entry) => {
            let size = entry["lfs"]["size"].as_u64().or_else(|| entry["size"].as_u64()).unwrap_or(0);
            Ok((file.to_string(), size, format!("https://huggingface.co/{repo}/resolve/main/{file}")))
        }
        None => {
            let names: Vec<&str> =
                entries.iter().filter_map(|e| e["path"].as_str()).filter(|n| n.ends_with(".gguf") || n.ends_with(".bin")).collect();
            Err(format!("« {file} » n'est pas dans {repo} (fichiers : {})", names.join(", ")))
        }
    }
}

/// Le programme d'un moteur d'après le manifeste signé de la version installée (`update::installed`, relu et vérifié par sa signature).
fn engine_resolved(engine: &str, variant: &str, engines: &Path, wanted: Option<(&str, bool)>) -> Result<Resolved, String> {
    use super::update::{self, Verification};
    let latest = update::installed_once().map_err(|e| format!("la Release de la version installée est introuvable ({e})"))?;
    match &latest.verification {
        Verification::Verified { .. } => {}
        Verification::Unverifiable(why) => {
            return Err(format!(
                "la version installée n'a pas de manifeste signé vérifiable ({why}) : ses moteurs ne se téléchargent pas ici"
            ))
        }
        Verification::Manual => {
            return Err("le manifeste de la version installée est d'un format plus récent : mets Scriibe à jour d'abord".into())
        }
    }
    let default = latest
        .engines
        .get(engine)
        .ok_or_else(|| format!("le manifeste de la version {} n'épingle pas ce moteur (versions d'avant le lot 3)", latest.version))?;
    // La version par défaut et le catalogue viennent du manifeste signé ; à défaut, une version amont choisie par la veille (écart à R1).
    let (entry, switch, amont) = match wanted {
        None => (default.clone(), true, None),
        Some((version, switch)) => match latest.engines.version(engine, version) {
            Some(listed) => (listed.clone(), switch, None),
            None => {
                let chosen = scriibe_engines::upstream::find(engines, engine, version)
                    .ok_or_else(|| format!("{version} n'est pas au catalogue de la version {} de Scriibe", latest.version))?;
                let required = default.file(update::system_key(), variant).map(|f| f.required_options.clone()).unwrap_or_default();
                (chosen.managed(required), switch, Some(chosen.asset.url.clone()))
            }
        },
    };
    let file = entry
        .file(update::system_key(), variant)
        .ok_or_else(|| format!("le manifeste de la version {} n'a pas de fichier « {variant} » pour ce système", latest.version))?;
    let url = match &amont {
        Some(url) => url.clone(),
        None => latest
            .asset_url(&file.name)
            .ok_or_else(|| format!("{} n'est pas dans la Release de la version {}", file.name, latest.version))?
            .to_string(),
    };
    let folder = scriibe_engines::managed::folder_name(&entry.version, variant).ok_or("version de moteur illisible dans le manifeste")?;
    let dest = engines.join(engine).join(&folder);
    let install = EngineInstall {
        id: engine.to_string(),
        folder,
        variant: variant.to_string(),
        engine: entry.clone(),
        url: url.clone(),
        switch,
        default: entry.version == default.version,
        upstream: amont.is_some(),
    };
    Ok(Resolved { name: file.name.clone(), size: file.size, url, dest, engine: Some(install), sha256: None })
}

/// Le nom, la taille et la source de ce qu'on téléchargerait.
pub fn resolve(id: &str, data: &Path) -> Result<Resolved, String> {
    refuse_if_strict(Outgoing::ModelDownload)?;
    // Toujours le dossier de Scriibe, jamais le dossier de modèles choisi (lecture seule).
    let models = crate::app::models_folder(data);
    if let Some((repo, file, _)) = hub::parse_download_id(id) {
        return hub_resolved(&repo, &file, models);
    }
    let (plain, wanted) = split_version(id);
    if let Some((engine, variant)) = engine_of(plain) {
        if !offered(plain) {
            return Err(format!("{plain} : ce programme n'est pas celui de ce système"));
        }
        let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
        return engine_resolved(engine, variant, &engines, wanted);
    }
    match super::catalog::model_source(id) {
        Some(source) => model_resolved(source, models),
        None => Err(format!("téléchargement inconnu : {id}")),
    }
}

/// Un modèle du catalogue. Épinglé (révision, taille, SHA-256 connus) : l'adresse vise la **révision**, la taille et la somme viennent de
/// la table, rien n'est demandé à l'API. Pas encore épinglé : la taille est lue en direct sur « main », sans somme.
fn model_resolved(source: &super::catalog::ModelSource, models: PathBuf) -> Result<Resolved, String> {
    if let Some((revision, sha256, size)) = source.pinned() {
        return Ok(Resolved {
            name: source.file.to_string(),
            size,
            url: format!("https://huggingface.co/{}/resolve/{revision}/{}", source.repo, source.file),
            dest: models,
            engine: None,
            sha256: Some(sha256),
        });
    }
    hub_resolved(source.repo, source.file, models)
}

fn hub_resolved(repo: &str, file: &str, models: PathBuf) -> Result<Resolved, String> {
    let (name, size, url) = hub_file(repo, file)?;
    Ok(Resolved { name, size, url, dest: models, engine: None, sha256: None })
}

/// Plafond de la taille décompressée d'un zip de moteur (bombe de zip, § 4.2) : bien au-dessus d'un llama.cpp Vulkan (≈ 150 Mo).
pub(crate) const MAX_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

/// Décompresse le zip vérifié d'un moteur géré dans son dossier d'essai (contenu de `root` s'il est donné). Mac : par `ditto`, sans aplatir
/// (liens symboliques et bibliothèques liées par `@rpath` gardés, § 4.5, R16) ; ailleurs, à plat. Dans les deux cas, contrôles d'abord :
/// pas deux entrées de même nom, taille décompressée plafonnée.
pub(crate) fn unpack_engine(bytes: &[u8], dest: &Path, root: Option<&str>) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        unpack_tree(bytes, dest, root, MAX_UNPACKED)
    } else {
        unzip_flat_from(std::io::Cursor::new(bytes), dest, root, MAX_UNPACKED).map(|_| ())
    }
}

/// L'archive d'un auteur (`.zip` ou `.tar.gz`) : le dossier qui contient le programme devient le dossier versionné, sans présumer de son nom.
pub(crate) fn unpack_upstream(bytes: &[u8], dest: &Path, url: &str, program: &str) -> Result<(), String> {
    if url.ends_with(".zip") {
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("zip illisible ({e})"))?;
        let root = (0..archive.len()).find_map(|i| {
            let entry = archive.by_index(i).ok()?;
            let path = entry.enclosed_name()?;
            (path.file_name()?.to_str()? == program).then(|| path.parent().map(|p| p.to_string_lossy().into_owned()))?
        });
        let root = root.ok_or_else(|| format!("{program} absent du zip"))?;
        return unpack_engine(bytes, dest, Some(root.as_str()).filter(|r| !r.is_empty()));
    }
    let raw = dest.join(".scriibe-brut");
    let tar = dest.join(".scriibe-moteur.tar.gz");
    let _ = std::fs::remove_dir_all(&raw);
    std::fs::create_dir_all(&raw).map_err(|e| e.to_string())?;
    let outcome = (|| {
        std::fs::write(&tar, bytes).map_err(|e| format!("écriture impossible dans {} ({e})", dest.display()))?;
        // L'outil `tar` du système refuse de lui-même les chemins qui sortent du dossier.
        super::update::run_tool("tar", &[Path::new("-xzf"), &tar, Path::new("-C"), &raw])?;
        check_extracted(&raw, MAX_UNPACKED)?;
        let source = folder_of(&raw, program, 3).ok_or_else(|| format!("{program} absent de l'archive"))?;
        for entry in std::fs::read_dir(&source).map_err(|e| e.to_string())?.flatten() {
            std::fs::rename(entry.path(), dest.join(entry.file_name())).map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(&tar);
    let _ = std::fs::remove_dir_all(&raw);
    outcome
}

/// Après extraction : liens relatifs qui ne remontent pas, taille totale plafonnée.
fn check_extracted(folder: &Path, max: u64) -> Result<u64, String> {
    let mut total = 0;
    for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            let target = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            if target.is_absolute() || target.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
                return Err(format!("archive refusée : lien vers {} hors du dossier", target.display()));
            }
        } else if kind.is_dir() {
            total += check_extracted(&path, max)?;
        } else {
            total += entry.metadata().map_err(|e| e.to_string())?.len();
        }
        if total > max {
            return Err(too_big(max));
        }
    }
    Ok(total)
}

fn folder_of(folder: &Path, program: &str, depth: u32) -> Option<PathBuf> {
    if folder.join(program).is_file() {
        return Some(folder.to_path_buf());
    }
    let depth = depth.checked_sub(1)?;
    std::fs::read_dir(folder).ok()?.flatten().filter(|e| e.path().is_dir()).find_map(|e| folder_of(&e.path(), program, depth))
}

/// Le chemin d'une entrée sous `root` (`None` : hors de `root`, ou chemin qui sort du dossier).
fn under_root<R: std::io::Read>(entry: &zip::read::ZipFile<'_, R>, root: Option<&Path>) -> Option<PathBuf> {
    let path = entry.enclosed_name()?;
    match root {
        Some(root) => path.strip_prefix(root).ok().filter(|p| !p.as_os_str().is_empty()).map(Path::to_path_buf),
        None => Some(path),
    }
}

/// La clé qui détecte deux entrées qui s'écraseraient (sans la casse : les disques du Mac et de Windows ne la distinguent pas).
fn duplicate_key(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

fn too_big(max: u64) -> String {
    format!("zip refusé : plus de {} Mo une fois décompressé", max / (1024 * 1024))
}

fn unzip_flat_from<R: std::io::Read + std::io::Seek>(reader: R, dest: &Path, root: Option<&str>, max: u64) -> Result<usize, String> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|e| format!("zip illisible ({e})"))?;
    let root = root.map(Path::new);
    // Contrôles avant d'écrire quoi que ce soit : deux entrées de même nom s'écraseraient à l'aplatissement ; taille annoncée plafonnée.
    let mut names = std::collections::HashSet::new();
    let mut announced: u64 = 0;
    let mut chosen = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if !entry.is_file() {
            continue;
        }
        let Some(name) = under_root(&entry, root).and_then(|p| p.file_name().map(PathBuf::from)) else { continue };
        if !names.insert(duplicate_key(&name)) {
            return Err(format!("zip refusé : deux entrées s'appellent {}", name.display()));
        }
        announced = announced.saturating_add(entry.size());
        if announced > max {
            return Err(too_big(max));
        }
        chosen.push((i, name));
    }
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    // La taille annoncée peut mentir : les octets réellement écrits sont comptés aussi.
    let mut left = max;
    for (i, name) in &chosen {
        let entry = archive.by_index(*i).map_err(|e| e.to_string())?;
        let target = dest.join(name);
        let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
        let written = std::io::copy(&mut entry.take(left + 1), &mut out).map_err(|e| e.to_string())?;
        if written > left {
            drop(out);
            let _ = std::fs::remove_file(&target);
            return Err(too_big(max));
        }
        left -= written;
        // Un zip peut perdre le droit d'exécution : les programmes et bibliothèques des moteurs s'exécutent.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
        }
    }
    Ok(chosen.len())
}

const SYMLINK_MODE: u32 = 0o120000;

/// Contrôles d'un zip décompressé sans aplatir (Mac) : chemins enfermés, pas deux entrées de même chemin, taille annoncée plafonnée,
/// liens symboliques relatifs qui ne remontent pas (`libllama.dylib -> libllama.0.dylib`).
fn check_tree(bytes: &[u8], max: u64) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("zip illisible ({e})"))?;
    let mut names = std::collections::HashSet::new();
    let mut announced: u64 = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let path = entry.enclosed_name().ok_or_else(|| format!("zip refusé : chemin interdit ({})", entry.name()))?;
        if !names.insert(duplicate_key(&path)) {
            return Err(format!("zip refusé : deux entrées s'appellent {}", path.display()));
        }
        announced = announced.saturating_add(entry.size());
        if announced > max {
            return Err(too_big(max));
        }
        if entry.unix_mode().is_some_and(|m| m & 0o170000 == SYMLINK_MODE) {
            let mut target = String::new();
            entry.by_ref().take(4096).read_to_string(&mut target).map_err(|e| e.to_string())?;
            let target = Path::new(&target);
            if target.is_absolute() || target.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
                return Err(format!("zip refusé : lien {} vers {} hors du dossier", path.display(), target.display()));
            }
        }
    }
    Ok(())
}

/// Mac : contrôles, puis `ditto` (l'outil de macOS, comme pour l'application) dans un dossier brut, puis le contenu de `root` (ou tout)
/// remonté dans `dest` par renommages : rien n'est aplati, les liens restent des liens.
fn unpack_tree(bytes: &[u8], dest: &Path, root: Option<&str>, max: u64) -> Result<(), String> {
    check_tree(bytes, max)?;
    let raw = dest.join(".scriibe-brut");
    let zip = dest.join(".scriibe-moteur.zip");
    let _ = std::fs::remove_dir_all(&raw);
    std::fs::create_dir_all(&raw).map_err(|e| e.to_string())?;
    let outcome = (|| {
        std::fs::write(&zip, bytes).map_err(|e| format!("écriture impossible dans {} ({e})", dest.display()))?;
        super::update::run_tool("/usr/bin/ditto", &[Path::new("-x"), Path::new("-k"), &zip, &raw])?;
        let source = match root {
            Some(root) => raw.join(root),
            None => raw.clone(),
        };
        if !std::fs::symlink_metadata(&source).is_ok_and(|m| m.is_dir()) {
            return Err(format!("dossier {} absent du zip", root.unwrap_or(".")));
        }
        for entry in std::fs::read_dir(&source).map_err(|e| e.to_string())?.flatten() {
            std::fs::rename(entry.path(), dest.join(entry.file_name())).map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(&zip);
    let _ = std::fs::remove_dir_all(&raw);
    outcome
}

/// Ce qu'une source rend quand on lui demande un fichier à partir d'un octet.
struct Opened {
    reader: Box<dyn Read>,
    /// L'octet où la réponse commence : celui demandé (réponse partielle), ou 0 si la source ignore la reprise et renvoie tout.
    start: u64,
    /// Taille totale du fichier, 0 si inconnue.
    total: u64,
}

/// D'où viennent les octets (le réseau, ou une fausse source dans les tests).
trait Source {
    fn open(&self, from: u64) -> Result<Opened, String>;
}

struct HttpSource {
    url: String,
}

/// « bytes 100-999/1000 » ou « bytes */1000 » : la taille totale.
fn total_from_content_range(header: &str) -> Option<u64> {
    header.rsplit('/').next()?.trim().parse().ok()
}

impl Source for HttpSource {
    fn open(&self, from: u64) -> Result<Opened, String> {
        refuse_if_strict(Outgoing::ModelDownload)?;
        // https seulement, au départ comme à chaque redirection (comme le téléchargement de la mise à jour).
        match super::update::open_https(&self.url, from) {
            Ok(response) => {
                let partial = response.status() == 206;
                let length: u64 = response.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0);
                let total = if partial {
                    response.header("Content-Range").and_then(total_from_content_range).unwrap_or(from + length)
                } else {
                    length
                };
                let reader = StrictReader { inner: response.into_reader(), what: Outgoing::ModelDownload };
                Ok(Opened { reader: Box::new(reader), start: if partial { from } else { 0 }, total })
            }
            // Rien à reprendre : le fichier est déjà entier, ou la reprise n'a pas de sens (fichier changé) : on repart de zéro.
            Err(OpenFailure::Status(416, response)) => {
                let total = response.header("Content-Range").and_then(total_from_content_range).unwrap_or(0);
                if total > 0 && total == from {
                    Ok(Opened { reader: Box::new(std::io::empty()), start: from, total })
                } else {
                    self.open(0)
                }
            }
            Err(OpenFailure::Status(code, _)) => Err(format!("téléchargement refusé (réponse {code})")),
            Err(OpenFailure::Refused(message)) => Err(message),
        }
    }
}

/// Combien de fois une connexion coupée est reprise (là où elle s'est arrêtée) avant d'abandonner.
const RESUME_ATTEMPTS: u32 = 6;

/// Un essai de réception : à reprendre (coupure, réseau) ou à abandonner pour de bon (fichier plus gros que le plafond).
enum Attempt {
    Retry(String),
    Stop(String),
}

impl From<String> for Attempt {
    fn from(message: String) -> Self {
        Attempt::Retry(message)
    }
}

/// Reçoit le fichier dans `part`. Une coupure de connexion reprend toute seule à l'octet où elle s'est produite (en-tête `Range`) ; un
/// fichier `.part` laissé par un échec précédent est repris de même. En cas d'abandon, `part` est gardé pour la prochaine fois.
/// `max` (0 : sans limite) : plafond de la taille du fichier (celle que le manifeste annonce) ; au-delà, ou si la source annonce plus,
/// la réception s'arrête tout de suite, sans reprise, et `part` est supprimé (ce n'est pas le bon fichier).
/// Rend la taille reçue.
fn receive(source: &dyn Source, part: &Path, expected: u64, max: u64, pause: Duration, progress: &dyn Fn(u64, u64)) -> Result<u64, String> {
    let too_big = || format!("fichier plus gros qu'annoncé (plus de {} Mo) : téléchargement arrêté", max / 1_048_576);
    let mut failures = 0;
    loop {
        let have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
        // Un fichier plus gros que la taille annoncée n'est pas le bon : on repart de zéro.
        let from = if expected > 0 && have > expected { 0 } else { have };
        let outcome = (|| -> Result<u64, Attempt> {
            let mut opened = source.open(from)?;
            if max > 0 && opened.total > max {
                return Err(Attempt::Stop(too_big()));
            }
            let total = if opened.total > 0 { opened.total } else { expected };
            let mut out = if opened.start == 0 {
                std::fs::File::create(part).map_err(|e| e.to_string())?
            } else {
                std::fs::OpenOptions::new().append(true).open(part).map_err(|e| e.to_string())?
            };
            let mut done = opened.start;
            let mut buffer = vec![0u8; 256 * 1024];
            loop {
                let n =
                    opened.reader.read(&mut buffer).map_err(|e| format!("connexion interrompue après {} Mo ({e})", done / 1_048_576))?;
                if n == 0 {
                    break;
                }
                done += n as u64;
                if max > 0 && done > max {
                    return Err(Attempt::Stop(too_big()));
                }
                out.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
                progress(done, total);
            }
            out.flush().map_err(|e| e.to_string())?;
            if total > 0 && done < total {
                return Err(Attempt::Retry(format!("fichier incomplet ({} sur {} Mo)", done / 1_048_576, total / 1_048_576)));
            }
            Ok(done)
        })();
        match outcome {
            Ok(done) => return Ok(done),
            Err(Attempt::Stop(e)) => {
                let _ = std::fs::remove_file(part);
                return Err(e);
            }
            Err(Attempt::Retry(e)) => {
                failures += 1;
                if failures > RESUME_ATTEMPTS {
                    return Err(format!("{e} ; ce qui est déjà reçu est gardé : relancer le téléchargement le reprend"));
                }
                std::thread::sleep(pause * failures);
            }
        }
    }
}

fn fetch(resolved: &Resolved, installer: &EngineInstaller, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    if let Some(install) = &resolved.engine {
        return installer(install, progress);
    }
    fetch_file(&HttpSource { url: resolved.url.clone() }, resolved, Duration::from_secs(2), progress)
}

/// Un modèle : reçu dans `<nom>.part`, taille vérifiée, puis SHA-256 s'il est épinglé (P9). Un fichier qui ne correspond pas est
/// **supprimé** (rien n'est gardé pour une reprise : ce n'est pas le bon fichier) et rien n'est rangé sous son vrai nom.
fn fetch_file(source: &dyn Source, resolved: &Resolved, pause: Duration, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    std::fs::create_dir_all(&resolved.dest).map_err(|e| format!("{} : {e}", resolved.dest.display()))?;
    let part = resolved.dest.join(format!("{}.part", resolved.name));
    // Épinglé : la taille de la table est un plafond (un fichier plus gros n'est pas le bon, arrêté en route).
    let max = if resolved.sha256.is_some() { resolved.size } else { 0 };
    let received = receive(source, &part, resolved.size, max, pause, progress)?;
    if resolved.size > 0 && received != resolved.size {
        // Reçu en entier mais pas de la taille annoncée : un fichier changé ou abîmé ne se reprend pas.
        let _ = std::fs::remove_file(&part);
        return Err(format!("taille inattendue ({received} octets au lieu de {})", resolved.size));
    }
    if let Some(expected) = resolved.sha256 {
        let found = sha256_of_file(&part);
        if found.as_ref().ok() != Some(&expected) {
            let _ = std::fs::remove_file(&part);
            return Err(match found {
                Ok(_) => {
                    format!("{} : somme SHA-256 inattendue, fichier supprimé (il n'est pas celui que Scriibe a vérifié)", resolved.name)
                }
                Err(e) => format!("{} : somme SHA-256 illisible ({e}), fichier supprimé", resolved.name),
            });
        }
    }
    std::fs::rename(&part, resolved.dest.join(&resolved.name)).map_err(|e| e.to_string())
}

/// Le SHA-256 d'un fichier, lu par morceaux (un modèle fait plusieurs Go).
fn sha256_of_file(path: &Path) -> Result<[u8; 32], String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(hasher.finalize().into());
        }
        hasher.update(&buffer[..n]);
    }
}

/// Le zip d'un moteur du manifeste, reçu **comme celui de la mise à jour** : https seulement, plafonné à la taille du manifeste, avec reprise
/// du `.part` (dans `folder`, nommé d'après le SHA-256 attendu : jamais le reste d'une autre version). Une coupure garde le `.part` ; il est
/// supprimé dès que le zip est entier, ou s'il est refusé (taille ou SHA-256 du manifeste). Rend les octets, dont `engine_update` revérifie
/// taille et SHA-256 avant toute décompression.
pub(crate) fn fetch_engine_zip(
    url: &str,
    file: &scriibe_engines::managed::EngineFile,
    folder: &Path,
    progress: &dyn Fn(u64, u64),
) -> Result<Vec<u8>, String> {
    // Une adresse qui n'est pas en https est refusée tout de suite (pas de reprises inutiles).
    if !url.starts_with("https://") {
        return Err("adresse non sécurisée : téléchargement refusé".into());
    }
    fetch_zip_from(&HttpSource { url: url.to_string() }, file, folder, Duration::from_secs(2), progress)
}

fn fetch_zip_from(
    source: &dyn Source,
    file: &scriibe_engines::managed::EngineFile,
    folder: &Path,
    pause: Duration,
    progress: &dyn Fn(u64, u64),
) -> Result<Vec<u8>, String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{} : {e}", folder.display()))?;
    let tag: String = file.sha256.iter().take(4).map(|b| format!("{b:02x}")).collect();
    let part = folder.join(format!(".{}.{tag}.part", file.name));
    receive(source, &part, file.size, file.size, pause, progress)?;
    let bytes = std::fs::read(&part).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&part);
    let bytes = bytes?;
    scriibe_engines::engine_update::check_zip(&bytes, file)?;
    Ok(bytes)
}

impl Downloads {
    pub fn progress(&self) -> HashMap<String, Progress> {
        lock(&self.progress).clone()
    }

    /// Lance le téléchargement en arrière-plan. `log` reçoit une ligne au départ et à la fin (nom, taille, source : jamais de clé).
    pub fn start(
        self: &Arc<Self>,
        id: &str,
        resolved: Resolved,
        log: Arc<dyn scriibe_engines::runtime::Log>,
        installer: EngineInstaller,
    ) -> Result<(), String> {
        {
            let mut map = lock(&self.progress);
            if matches!(map.get(id), Some(Progress::Running { .. } | Progress::Queued)) {
                return Err("déjà en cours".into());
            }
            map.insert(id.to_string(), Progress::Running { done: 0, total: resolved.size });
        }
        let (me, id) = (Arc::clone(self), id.to_string());
        std::thread::spawn(move || me.run_one(&id, &resolved, log.as_ref(), &installer));
        Ok(())
    }

    /// L'installation de l'accueil (« Tout installer ») : les éléments **dans l'ordre donné** (programmes, puis modèles), l'un après l'autre
    /// dans un seul fil, chacun suivi sous son identifiant. Un échec n'arrête pas les suivants (« Réessayer » reprend celui qui a échoué).
    /// Refusée sans rien lancer si l'un des éléments est déjà en cours ou en attente.
    pub fn start_sequence(
        self: &Arc<Self>,
        items: Vec<(String, Resolved)>,
        log: Arc<dyn scriibe_engines::runtime::Log>,
        installer: EngineInstaller,
    ) -> Result<(), String> {
        {
            let mut map = lock(&self.progress);
            if items.iter().any(|(id, _)| matches!(map.get(id), Some(Progress::Running { .. } | Progress::Queued))) {
                return Err("déjà en cours".into());
            }
            for (id, _) in &items {
                map.insert(id.clone(), Progress::Queued);
            }
        }
        let me = Arc::clone(self);
        std::thread::spawn(move || {
            for (id, resolved) in &items {
                lock(&me.progress).insert(id.clone(), Progress::Running { done: 0, total: resolved.size });
                me.run_one(id, resolved, log.as_ref(), &installer);
            }
        });
        Ok(())
    }

    /// Un téléchargement, jusqu'au bout, dans le fil appelant : une ligne au journal au départ et à la fin (nom, taille, source : jamais
    /// de clé), la progression sous `id`, puis `Done` ou `Failed`. L'appelant a déjà marqué `id` comme en cours.
    fn run_one(&self, id: &str, resolved: &Resolved, log: &dyn scriibe_engines::runtime::Log, installer: &EngineInstaller) {
        log.write(&format!(
            "téléchargement: {} ({} Mo) depuis {} vers {} — demandé et confirmé dans l'interface",
            resolved.name,
            resolved.size / 1_048_576,
            resolved.url,
            resolved.dest.display()
        ));
        let outcome = fetch(resolved, installer, &|done, total| {
            lock(&self.progress).insert(id.to_string(), Progress::Running { done, total });
        });
        log.write(&format!(
            "téléchargement: {} {}",
            resolved.name,
            outcome.as_ref().map_or_else(|e| format!("échec ({e})"), |()| "terminé".into())
        ));
        lock(&self.progress).insert(id.to_string(), outcome.map_or_else(Progress::Failed, |()| Progress::Done));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unzip_flat(zip_path: &Path, dest: &Path) -> Result<usize, String> {
        unzip_flat_from(std::fs::File::open(zip_path).map_err(|e| e.to_string())?, dest, None, MAX_UNPACKED)
    }

    #[test]
    fn zip_entries_are_flattened_and_cannot_escape() {
        let dir = std::env::temp_dir().join(format!("scriibe-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("a.zip");
        {
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file("Release/whisper-server.exe", options).unwrap();
            writer.write_all(b"exe").unwrap();
            writer.start_file("../evil.txt", options).unwrap();
            writer.write_all(b"x").unwrap();
            writer.start_file("Release/sub/ggml.dll", options).unwrap();
            writer.write_all(b"dll").unwrap();
            writer.finish().unwrap();
        }
        let out = dir.join("out");
        let count = unzip_flat(&archive, &out).unwrap();
        assert_eq!(count, 2, "le chemin qui remonte est ignoré");
        assert!(out.join("whisper-server.exe").exists() && out.join("ggml.dll").exists());
        assert!(!dir.join("evil.txt").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    fn t16_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("scriibe-t16-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for (name, content) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn an_engine_zip_with_two_entries_of_the_same_name_is_refused_before_anything_is_written() {
        let dir = t16_dir("doublon");
        let zip = zip_bytes(&[("a/llama-server", b"bon"), ("b/LLAMA-SERVER", b"autre")]);
        let err = unzip_flat_from(std::io::Cursor::new(&zip), &dir.join("out"), None, MAX_UNPACKED).unwrap_err();
        assert!(err.contains("deux entrées"), "{err}");
        assert!(!dir.join("out").exists(), "rien d'écrit");
        let err = check_tree(&zip_bytes(&[("bin/x", b"1"), ("bin/X", b"2")]), MAX_UNPACKED).unwrap_err();
        assert!(err.contains("deux entrées"), "sans aplatir aussi (Mac) : {err}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_engine_zip_too_big_once_unpacked_is_refused() {
        let dir = t16_dir("bombe");
        let zip = zip_bytes(&[("llama-server", &[0u8; 64]), ("libggml.so", &[0u8; 64])]);
        let err = unzip_flat_from(std::io::Cursor::new(&zip), &dir.join("out"), None, 100).unwrap_err();
        assert!(err.contains("décompressé"), "{err}");
        assert!(check_tree(&zip, 100).is_err(), "Mac aussi");
        assert_eq!(unzip_flat_from(std::io::Cursor::new(&zip), &dir.join("ok"), None, 128), Ok(2), "juste au plafond : accepté");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_the_root_folder_of_an_engine_zip_is_unpacked() {
        let dir = t16_dir("racine");
        let zip = zip_bytes(&[("build/bin/llama-server", b"p"), ("build/bin/libllama.so", b"l"), ("build/LICENSE", b"x")]);
        let out = dir.join("out");
        assert_eq!(unzip_flat_from(std::io::Cursor::new(&zip), &out, Some("build/bin"), MAX_UNPACKED), Ok(2));
        assert!(out.join("llama-server").exists() && out.join("libllama.so").exists() && !out.join("LICENSE").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_link_out_of_the_engine_folder_is_refused() {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        writer.add_symlink("bin/libllama.dylib", "../../../etc/passwd", zip::write::SimpleFileOptions::default()).unwrap();
        let zip = writer.finish().unwrap().into_inner();
        let err = check_tree(&zip, MAX_UNPACKED).unwrap_err();
        assert!(err.contains("hors du dossier"), "{err}");
    }

    /// Le zip `macos-arm64` de llama.cpp : un sous-dossier, des `.dylib` et des liens symboliques. `ditto` le décompresse sans aplatir.
    #[cfg(target_os = "macos")]
    #[test]
    fn on_the_mac_an_engine_zip_is_unpacked_by_ditto_without_flattening() {
        use std::os::unix::fs::PermissionsExt;
        let dir = t16_dir("ditto");
        let bin = dir.join("src/build/bin");
        std::fs::create_dir_all(bin.join("sous")).unwrap();
        std::fs::write(bin.join("llama-server"), b"programme").unwrap();
        std::fs::set_permissions(bin.join("llama-server"), std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(bin.join("libllama.0.dylib"), b"bibliotheque").unwrap();
        std::os::unix::fs::symlink("libllama.0.dylib", bin.join("libllama.dylib")).unwrap();
        std::fs::write(bin.join("sous/ggml-metal.metal"), b"m").unwrap();
        let zip = dir.join("moteur.zip");
        crate::web::update::run_tool("/usr/bin/ditto", &[Path::new("-c"), Path::new("-k"), &dir.join("src"), &zip]).unwrap();
        let out = dir.join("out");
        std::fs::create_dir_all(&out).unwrap();
        unpack_tree(&std::fs::read(&zip).unwrap(), &out, Some("build/bin"), MAX_UNPACKED).unwrap();
        assert_eq!(std::fs::read(out.join("llama-server")).unwrap(), b"programme", "programme à la racine du dossier versionné");
        assert_eq!(std::fs::metadata(out.join("llama-server")).unwrap().permissions().mode() & 0o111, 0o111);
        assert!(std::fs::symlink_metadata(out.join("libllama.dylib")).unwrap().file_type().is_symlink(), "le lien reste un lien");
        assert_eq!(std::fs::read(out.join("libllama.dylib")).unwrap(), b"bibliotheque");
        assert!(out.join("sous/ggml-metal.metal").exists(), "sous-dossier gardé : pas d'aplatissement");
        let left: Vec<_> = std::fs::read_dir(&out).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(left.len(), 4, "ni zip ni dossier brut restés : {left:?}");
        assert!(unpack_tree(&std::fs::read(&zip).unwrap(), &dir.join("out2"), Some("absent"), MAX_UNPACKED).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn unzipped_programs_are_executable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("scriibe-zip-exec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("a.zip");
        {
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            let options = zip::write::SimpleFileOptions::default().unix_permissions(0o644);
            writer.start_file("whisper-server", options).unwrap();
            writer.write_all(b"elf").unwrap();
            writer.finish().unwrap();
        }
        let out = dir.join("out");
        unzip_flat(&archive, &out).unwrap();
        assert_eq!(std::fs::metadata(out.join("whisper-server")).unwrap().permissions().mode() & 0o111, 0o111);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn each_system_is_offered_its_own_engines_only() {
        assert_eq!(offered("whisper-server-linux"), cfg!(target_os = "linux"));
        assert_eq!(offered("llama-vulkan"), cfg!(windows));
        assert_eq!(offered("whisper-cuda"), cfg!(windows));
        assert_eq!(offered("whisper-server-mac"), cfg!(target_os = "macos"));
        assert_eq!(offered("llama-server-mac"), cfg!(target_os = "macos"));
        assert!(offered("whisper-base"));
    }

    #[test]
    fn each_program_button_names_its_engine_and_variant() {
        assert_eq!(engine_of("whisper-server"), Some(("whisper", "cpu")));
        assert_eq!(engine_of("whisper-server-linux"), Some(("whisper", "cpu")));
        assert_eq!(engine_of("llama-server-linux"), Some(("llama", "cpu")));
        assert_eq!(engine_of("llama-vulkan"), Some(("llama", "vulkan")));
        assert_eq!(engine_of("whisper-cuda"), Some(("whisper", "cuda")));
        assert_eq!(engine_of("whisper-base"), None, "un modèle n'est pas un moteur");
        for item in ITEMS.iter().filter(|i| i.kind == "program") {
            assert!(engine_of(item.id).is_some(), "{} : programme sans moteur", item.id);
        }
    }

    /// Une fausse source : `data`, qui coupe la connexion après `cut_after` octets reçus à chaque ouverture (jusqu'à `cuts` fois).
    struct Flaky {
        data: Vec<u8>,
        cut_after: usize,
        cuts: std::cell::Cell<u32>,
        ignore_range: bool,
        opens: std::cell::RefCell<Vec<u64>>,
    }

    struct Cutting {
        data: std::io::Cursor<Vec<u8>>,
        left: usize,
    }

    impl Read for Cutting {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.left == 0 {
                return Err(std::io::Error::other("connexion coupée"));
            }
            let n = buf.len().min(self.left);
            let read = self.data.read(&mut buf[..n])?;
            self.left -= read;
            Ok(read)
        }
    }

    impl Source for Flaky {
        fn open(&self, from: u64) -> Result<Opened, String> {
            self.opens.borrow_mut().push(from);
            let start = if self.ignore_range { 0 } else { from };
            let rest = self.data[start as usize..].to_vec();
            let total = self.data.len() as u64;
            if self.cuts.get() > 0 {
                self.cuts.set(self.cuts.get() - 1);
                return Ok(Opened { reader: Box::new(Cutting { data: std::io::Cursor::new(rest), left: self.cut_after }), start, total });
            }
            Ok(Opened { reader: Box::new(std::io::Cursor::new(rest)), start, total })
        }
    }

    fn flaky(len: usize, cut_after: usize, cuts: u32, ignore_range: bool) -> Flaky {
        let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        Flaky { data, cut_after, cuts: std::cell::Cell::new(cuts), ignore_range, opens: Default::default() }
    }

    fn temp_part(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("scriibe-recv-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("x.part")
    }

    #[test]
    fn a_cut_connection_resumes_where_it_stopped() {
        let part = temp_part("resume");
        let source = flaky(1_000_000, 300_000, 2, false);
        let got = receive(&source, &part, 1_000_000, 0, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!(got, 1_000_000);
        assert_eq!(std::fs::read(&part).unwrap(), source.data, "les octets sont les bons, sans trou ni doublon");
        assert_eq!(*source.opens.borrow(), vec![0, 300_000, 600_000], "chaque reprise part de l'octet atteint");
        let _ = std::fs::remove_dir_all(part.parent().unwrap());
    }

    #[test]
    fn a_part_file_left_by_a_failure_is_resumed_next_time() {
        let part = temp_part("left");
        let source = flaky(500_000, 0, 0, false);
        std::fs::write(&part, &source.data[..200_000]).unwrap();
        let got = receive(&source, &part, 500_000, 0, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!((got, std::fs::read(&part).unwrap()), (500_000, source.data.clone()));
        assert_eq!(*source.opens.borrow(), vec![200_000]);
        let _ = std::fs::remove_dir_all(part.parent().unwrap());
    }

    #[test]
    fn a_source_that_ignores_the_range_restarts_from_zero_without_corrupting_the_file() {
        let part = temp_part("norange");
        let source = flaky(400_000, 150_000, 1, true);
        let got = receive(&source, &part, 400_000, 0, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!((got, std::fs::read(&part).unwrap()), (400_000, source.data.clone()));
        let _ = std::fs::remove_dir_all(part.parent().unwrap());
    }

    #[test]
    fn too_many_cuts_give_up_but_keep_what_was_received() {
        let part = temp_part("giveup");
        let source = flaky(1_000_000, 100_000, 100, false);
        let err = receive(&source, &part, 1_000_000, 0, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("gardé"), "{err}");
        assert!(std::fs::metadata(&part).unwrap().len() >= 100_000);
        let _ = std::fs::remove_dir_all(part.parent().unwrap());
    }

    #[test]
    fn a_part_file_larger_than_the_announced_size_is_dropped() {
        let part = temp_part("toobig");
        let source = flaky(100_000, 0, 0, false);
        std::fs::write(&part, vec![7u8; 150_000]).unwrap();
        let got = receive(&source, &part, 100_000, 0, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!((got, std::fs::read(&part).unwrap()), (100_000, source.data.clone()));
        let _ = std::fs::remove_dir_all(part.parent().unwrap());
    }

    #[test]
    fn the_total_comes_from_the_content_range_header() {
        assert_eq!(total_from_content_range("bytes 100-999/1000"), Some(1000));
        assert_eq!(total_from_content_range("bytes */1000"), Some(1000));
        assert_eq!(total_from_content_range("bytes 0-9/*"), None);
    }

    /// Carte « Modèles recommandés » : Whisper base, small et large-v3-turbo (recommandé), et un seul modèle de mise au propre, Gemma 4
    /// E4B (essayé avec Scriibe) ; les Qwen 2.5 ne restent que pour l'assistant de départ, qui les installe encore.
    #[test]
    fn the_recommended_card_offers_tried_models_only_and_the_assistant_keeps_its_own() {
        let card: Vec<&str> = ITEMS.iter().filter(|i| i.kind != "program" && !ASSISTANT_ONLY.contains(&i.id)).map(|i| i.id).collect();
        assert_eq!(card, ["whisper-base", "whisper-small-q8", "whisper-small", "whisper-turbo", "gemma-4-e4b"]);
        let cleanup: Vec<&super::super::catalog::Item> = ITEMS.iter().filter(|i| card.contains(&i.id) && i.kind == "llama").collect();
        assert_eq!(cleanup.len(), 1);
        assert!(cleanup[0].label.contains("recommandé") && cleanup[0].detail.contains("LM Studio"));
        let item = |id: &str| ITEMS.iter().find(|i| i.id == id).unwrap();
        let tried = scriibe_engines::library::Found {
            path: std::env::temp_dir().join("latouchecarre-gemma-4-E4B-it-qat-UD-Q4_K_XL-fr-en.gguf"),
            size: 3_436_577_312,
            dataless: false,
            split: false,
            whisper: false,
        };
        assert_eq!(scriibe_engines::library::llama_fit(&tried), scriibe_engines::library::Fit::Tried, "le fichier proposé est « essayé »");
        assert!(item("whisper-turbo").label.contains("recommandé"));
        for id in ASSISTANT_ONLY {
            assert_eq!(item(id).kind, "llama", "{id} reste téléchargeable pour l'assistant");
        }
    }

    #[test]
    fn every_item_has_a_distinct_id() {
        let mut ids: Vec<_> = ITEMS.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), ITEMS.len());
    }

    // --- Boutons d'installation : même réception que la mise à jour (relecture du lot 3, M1) ---

    fn zip_file_of(data: &[u8]) -> scriibe_engines::managed::EngineFile {
        use sha2::{Digest, Sha256};
        scriibe_engines::managed::EngineFile {
            name: "moteur.zip".into(),
            size: data.len() as u64,
            sha256: Sha256::digest(data).into(),
            root: None,
            required_options: Vec::new(),
        }
    }

    fn parts_in(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".part")).collect())
            .unwrap_or_default()
    }

    /// Une source qui n'annonce aucune taille et envoie plus que le manifeste.
    struct Unannounced(Vec<u8>);

    impl Source for Unannounced {
        fn open(&self, from: u64) -> Result<Opened, String> {
            Ok(Opened { reader: Box::new(std::io::Cursor::new(self.0[from as usize..].to_vec())), start: from, total: 0 })
        }
    }

    #[test]
    fn a_button_zip_is_received_whole_verified_and_leaves_no_part() {
        let dir = t16_dir("bouton-ok");
        let source = flaky(700_000, 300_000, 1, false);
        let file = zip_file_of(&source.data);
        let bytes = fetch_zip_from(&source, &file, &dir, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!(bytes, source.data, "coupure reprise, zip entier");
        assert!(parts_in(&dir).is_empty(), "plus de .part : {:?}", parts_in(&dir));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_button_zip_bigger_than_the_manifest_says_is_stopped_at_once_without_resume() {
        let dir = t16_dir("bouton-plafond");
        // La source annonce plus que le manifeste : refusé avant de lire un octet, une seule ouverture (pas de reprises), rien gardé.
        let source = flaky(2_000_000, 1_000_000, 0, false);
        let mut file = zip_file_of(&source.data);
        file.size = 1_000_000;
        let err = fetch_zip_from(&source, &file, &dir, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("plus gros qu'annoncé"), "{err}");
        assert_eq!(source.opens.borrow().len(), 1);
        assert!(parts_in(&dir).is_empty());
        // Une source qui ne dit pas sa taille et en envoie trop : arrêtée en route, partie reçue supprimée.
        let liar = Unannounced((0..1_500_000).map(|i| (i % 251) as u8).collect());
        let err = fetch_zip_from(&liar, &file, &dir, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("plus gros qu'annoncé"), "{err}");
        assert!(parts_in(&dir).is_empty(), "le .part d'un mauvais fichier ne reste pas");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_button_zip_cut_for_good_keeps_its_part_and_the_next_click_resumes_it() {
        let dir = t16_dir("bouton-reprise");
        let data = flaky(800_000, 100_000, 100, false).data;
        let file = zip_file_of(&data);
        // 7 essais de 100 000 octets : 700 000 sur 800 000, la réception abandonne.
        let cutting = flaky(800_000, 100_000, 100, false);
        let err = fetch_zip_from(&cutting, &file, &dir, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("gardé"), "{err}");
        let kept = parts_in(&dir);
        assert_eq!(kept.len(), 1, "le .part reste : {kept:?}");
        let have = std::fs::metadata(dir.join(&kept[0])).unwrap().len();
        assert!(have > 0 && have < 800_000);
        // Nouveau clic, réseau revenu : la réception reprend à l'octet où elle s'était arrêtée.
        let healthy = flaky(800_000, 0, 0, false);
        let bytes = fetch_zip_from(&healthy, &file, &dir, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!(bytes, data);
        assert_eq!(healthy.opens.borrow()[0], have, "reprise, pas de départ à zéro");
        assert!(parts_in(&dir).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_button_zip_that_is_not_the_manifest_one_is_refused_and_its_part_removed() {
        let dir = t16_dir("bouton-somme");
        let source = flaky(300_000, 0, 0, false);
        let mut file = zip_file_of(&source.data);
        file.sha256[0] ^= 1;
        let err = fetch_zip_from(&source, &file, &dir, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("SHA-256"), "{err}");
        assert!(parts_in(&dir).is_empty(), "un zip refusé ne reste pas : la prochaine fois repart de zéro");
        let _ = std::fs::remove_dir_all(dir);
    }

    // --- P9 : somme des modèles vérifiée à la réception (source simulée : aucun réseau) ---

    fn model_of(dir: &Path, data: &[u8], sha256: Option<[u8; 32]>) -> Resolved {
        Resolved { name: "m.bin".into(), size: data.len() as u64, url: String::new(), dest: dir.to_path_buf(), engine: None, sha256 }
    }

    fn sum_of(data: &[u8]) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        Sha256::digest(data).into()
    }

    #[test]
    fn a_model_with_the_right_sum_is_kept_under_its_real_name() {
        let dir = t16_dir("somme-ok");
        let source = flaky(600_000, 200_000, 1, false);
        let resolved = model_of(&dir, &source.data, Some(sum_of(&source.data)));
        fetch_file(&source, &resolved, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!(std::fs::read(dir.join("m.bin")).unwrap(), source.data, "coupure reprise, somme bonne");
        assert!(parts_in(&dir).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_model_with_the_wrong_sum_is_deleted_and_never_put_under_its_real_name() {
        let dir = t16_dir("somme-fausse");
        let source = flaky(600_000, 0, 0, false);
        let mut wrong = sum_of(&source.data);
        wrong[0] ^= 1;
        let resolved = model_of(&dir, &source.data, Some(wrong));
        let err = fetch_file(&source, &resolved, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("SHA-256") && err.contains("supprimé"), "{err}");
        assert!(!dir.join("m.bin").exists(), "rien sous le vrai nom");
        assert!(parts_in(&dir).is_empty(), "le fichier fautif est supprimé : la reprise repart de zéro");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_pinned_model_bigger_than_its_size_is_stopped_and_a_model_without_sum_is_not_compared() {
        let dir = t16_dir("somme-plafond");
        let source = flaky(900_000, 0, 0, false);
        let mut resolved = model_of(&dir, &source.data, Some(sum_of(&source.data)));
        resolved.size = 500_000;
        let err = fetch_file(&source, &resolved, Duration::ZERO, &|_, _| {}).unwrap_err();
        assert!(err.contains("plus gros qu'annoncé"), "{err}");
        assert!(parts_in(&dir).is_empty() && !dir.join("m.bin").exists());
        // Un fichier choisi sur Hugging Face (pas de somme) : comme avant, seule la taille compte.
        let plain = model_of(&dir, &source.data, None);
        fetch_file(&source, &plain, Duration::ZERO, &|_, _| {}).unwrap();
        assert_eq!(std::fs::read(dir.join("m.bin")).unwrap(), source.data);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_pinned_catalogue_model_is_fetched_at_its_revision_with_its_sum_and_size() {
        let source = super::super::catalog::ModelSource {
            id: "x",
            repo: "a/b",
            file: "f.bin",
            revision: Some("0123456789abcdef0123456789abcdef01234567"),
            sha256: Some("abababababababababababababababababababababababababababababababab"),
            size: Some(10),
        };
        let resolved = model_resolved(&source, PathBuf::from("m")).unwrap();
        assert_eq!(
            resolved.url, "https://huggingface.co/a/b/resolve/0123456789abcdef0123456789abcdef01234567/f.bin",
            "la révision, pas main"
        );
        assert_eq!((resolved.size, resolved.sha256), (10, Some([0xab; 32])));
    }

    // --- Installation en suite de l'accueil : l'ordre, le suivi par élément, un échec n'arrête pas les suivants ---

    fn engine_item(id: &str, size: u64) -> (String, Resolved) {
        let engine = scriibe_engines::managed::ManagedEngine::new("whisper", scriibe_engines::managed::Lifecycle::Server, "b1", Vec::new());
        let install = EngineInstall {
            id: id.into(),
            folder: "b1-cpu".into(),
            variant: "cpu".into(),
            engine,
            url: "https://exemple.org/x.zip".into(),
            switch: true,
            default: true,
            upstream: false,
        };
        (
            id.to_string(),
            Resolved {
                name: format!("{id}.zip"),
                size,
                url: install.url.clone(),
                dest: PathBuf::new(),
                engine: Some(install),
                sha256: None,
            },
        )
    }

    #[test]
    fn a_sequence_installs_in_the_given_order_one_by_one_and_a_failure_does_not_stop_the_next() {
        let order = Arc::new(Mutex::new(Vec::<String>::new()));
        let seen = Arc::clone(&order);
        let installer: EngineInstaller = Arc::new(move |install, progress| {
            lock(&seen).push(install.id.clone());
            progress(5, 10);
            if install.id == "llama" {
                Err("essai raté".into())
            } else {
                Ok(())
            }
        });
        let downloads = Arc::new(Downloads::default());
        let log: Arc<dyn scriibe_engines::runtime::Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let items = vec![engine_item("whisper", 10), engine_item("llama", 20), engine_item("autre", 30)];
        downloads.start_sequence(items.clone(), log.clone(), installer.clone()).unwrap();
        // Pendant la suite, relancer l'un des éléments est refusé (en attente ou en cours).
        assert_eq!(downloads.start_sequence(items.clone(), log.clone(), installer.clone()).unwrap_err(), "déjà en cours");
        let finished = |d: &Downloads| {
            let map = d.progress();
            map.len() == 3 && map.values().all(|p| matches!(p, Progress::Done | Progress::Failed(_)))
        };
        for _ in 0..500 {
            if finished(&downloads) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(finished(&downloads), "{:?}", downloads.progress());
        assert_eq!(*lock(&order), ["whisper", "llama", "autre"], "l'ordre donné, un seul à la fois");
        let map = downloads.progress();
        assert_eq!(map["whisper"], Progress::Done);
        assert_eq!(map["llama"], Progress::Failed("essai raté".into()));
        assert_eq!(map["autre"], Progress::Done, "l'échec du précédent n'arrête pas la suite");
        // Terminée : on peut relancer (« Réessayer »).
        downloads.start_sequence(items[1..2].to_vec(), log, installer).unwrap();
    }

    #[test]
    fn a_button_zip_from_an_address_that_is_not_https_is_refused_without_trying() {
        let dir = t16_dir("bouton-http");
        let file = zip_file_of(b"zip");
        let err = fetch_engine_zip("http://exemple.org/moteur.zip", &file, &dir, &|_, _| {}).unwrap_err();
        assert!(err.contains("non sécurisée"), "{err}");
        assert!(parts_in(&dir).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(all(test, unix))]
mod upstream_archive_tests {
    use super::*;

    #[test]
    fn an_upstream_tar_gz_is_unpacked_from_the_folder_that_holds_the_program() {
        let base = std::env::temp_dir().join(format!("scriibe-tar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let inner = base.join("src/llama-b1");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(inner.join("llama-server"), b"x").unwrap();
        std::fs::write(inner.join("libllama.0.dylib"), b"y").unwrap();
        std::os::unix::fs::symlink("libllama.0.dylib", inner.join("libllama.dylib")).unwrap();
        let tar = base.join("a.tar.gz");
        super::super::update::run_tool("tar", &[Path::new("-czf"), &tar, Path::new("-C"), &base.join("src"), Path::new("llama-b1")])
            .unwrap();
        let dest = base.join("dest");
        std::fs::create_dir_all(&dest).unwrap();
        unpack_upstream(&std::fs::read(&tar).unwrap(), &dest, "https://x/a.tar.gz", "llama-server").unwrap();
        assert!(dest.join("llama-server").is_file());
        assert!(dest.join("libllama.dylib").is_symlink());
        let _ = std::fs::remove_dir_all(&base);
    }
}
