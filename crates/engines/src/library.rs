//! Les dossiers de modèles : celui de Scriibe (où vont les téléchargements) et, en option, un **dossier choisi** (celui de LM Studio,
//! d'un magasin de modèles), lu sur place : aucune copie, aucune écriture, aucun processus fermé pour lui.
//!
//! Le parcours du dossier choisi ne passe que par `DirReader`, qui n'a aucune méthode d'écriture : nom, taille et type de chaque
//! entrée, jamais son contenu (une simple liste ne déclenche donc pas le téléchargement d'un fichier iCloud ou OneDrive). Il est borné
//! (profondeur, volume, durée) et chaque dossier n'est visité qu'une fois (liens en boucle). Un problème du dossier choisi ne bloque
//! jamais Scriibe : la liste retombe sur son propre dossier, l'état dit pourquoi, et le réglage n'est jamais réécrit.

use crate::fs::FileSystem;
use crate::runtime::Clock;
use crate::{llama, whisper};
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// Profondeur de dossiers parcourue sous le dossier choisi (LM Studio range ses modèles sur 3 niveaux : éditeur/modèle/fichier).
pub const MAX_DEPTH: usize = 4;
/// Entrées lues au plus : au-delà, le dossier choisi est trop grand (le dossier personnel, la racine du disque).
pub const MAX_ENTRIES: usize = 20_000;
/// Durée du parcours au plus : au-delà, le dossier est lent ou injoignable (volume réseau, disque qui se réveille).
pub const SCAN_TIMEOUT: Duration = Duration::from_secs(5);
/// Un parcours reste valable ce temps-là : la liste des modèles est demandée à chaque dictée, le disque n'est pas relu à chaque fois.
pub const FRESH_FOR: Duration = Duration::from_secs(60);

/// Une entrée d'un dossier, sans rien lire du fichier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    /// Un dossier (lien suivi), avec son chemin canonique : il n'est visité qu'une fois.
    Dir { canonical: PathBuf },
    /// Un fichier (lien suivi). `dataless` : rangé dans le nuage (iCloud, OneDrive), pas encore téléchargé sur cet ordinateur.
    File { size: u64, dataless: bool },
    /// Autre chose (lien cassé, périphérique, nom caché non examiné).
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
}

/// Ce qu'est un chemin, sans l'ouvrir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    Missing,
    NotADir,
    Denied,
    Dir,
}

/// La lecture d'un dossier choisi : rien d'autre que regarder. Aucune méthode n'écrit, ne renomme, ne supprime ni n'ouvre un fichier.
pub trait DirReader: Send + Sync {
    fn probe(&self, path: &Path) -> Probe;
    fn canonical(&self, path: &Path) -> Option<PathBuf>;
    fn read_dir(&self, dir: &Path) -> io::Result<Vec<Entry>>;
}

/// Le vrai disque.
pub struct RealDirReader;

impl DirReader for RealDirReader {
    fn probe(&self, path: &Path) -> Probe {
        match std::fs::metadata(path) {
            Ok(m) if m.is_dir() => Probe::Dir,
            Ok(_) => Probe::NotADir,
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Probe::Denied,
            Err(_) => Probe::Missing,
        }
    }

    fn canonical(&self, path: &Path) -> Option<PathBuf> {
        std::fs::canonicalize(path).ok()
    }

    fn read_dir(&self, dir: &Path) -> io::Result<Vec<Entry>> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir)?.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            // Un nom caché n'est même pas examiné (`.git`, `.Trash`, fichiers de service).
            let kind = if name.starts_with('.') {
                EntryKind::Other
            } else {
                match std::fs::metadata(&path) {
                    Ok(m) if m.is_dir() => std::fs::canonicalize(&path).map_or(EntryKind::Other, |canonical| EntryKind::Dir { canonical }),
                    Ok(m) if m.is_file() => EntryKind::File { size: m.len(), dataless: crate::fs::metadata_is_dataless(&m) },
                    _ => EntryKind::Other,
                }
            };
            out.push(Entry { name, kind });
        }
        Ok(out)
    }
}

/// L'état du dossier choisi, pour la page (code) et le journal (message).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderStatus {
    /// Aucun dossier choisi : seul celui de Scriibe compte (comportement d'avant).
    NotSet,
    /// Des modèles trouvés.
    Ready,
    /// Lu, mais aucun modèle reconnu.
    Empty,
    /// Introuvable : renommé, supprimé, disque débranché, volume réseau absent, chemin non absolu.
    Missing,
    NotADir,
    /// Lecture refusée (droits ; sur Mac, accès refusé à un dossier protégé).
    Denied,
    /// Le parcours a dépassé `SCAN_TIMEOUT`.
    Slow,
    /// Plus de `MAX_ENTRIES` entrées.
    TooBig,
    /// Le dossier de Scriibe ou un dossier dedans : il est déjà lu, et tout ce qui est dedans part à la désinstallation.
    InsideScriibe,
}

impl FolderStatus {
    /// Le code envoyé à la page (qui écrit le message dans la langue de l'interface).
    pub fn code(self) -> &'static str {
        match self {
            FolderStatus::NotSet => "not-set",
            FolderStatus::Ready => "ready",
            FolderStatus::Empty => "empty",
            FolderStatus::Missing => "missing",
            FolderStatus::NotADir => "not-a-folder",
            FolderStatus::Denied => "denied",
            FolderStatus::Slow => "slow",
            FolderStatus::TooBig => "too-big",
            FolderStatus::InsideScriibe => "inside-scriibe",
        }
    }

    /// Le message du journal et du diagnostic (`scriibe check`) ; rien quand tout va bien.
    pub fn message(self) -> Option<&'static str> {
        Some(match self {
            FolderStatus::NotSet | FolderStatus::Ready => return None,
            FolderStatus::Empty => "aucun modèle trouvé dans ce dossier",
            FolderStatus::Missing => "dossier introuvable",
            FolderStatus::NotADir => "ce n'est pas un dossier",
            FolderStatus::Denied => "Scriibe ne peut pas lire ce dossier (droits)",
            FolderStatus::Slow => "dossier lent ou injoignable",
            FolderStatus::TooBig => "dossier trop grand, choisis le dossier des modèles lui-même",
            FolderStatus::InsideScriibe => "c'est déjà le dossier de Scriibe",
        })
    }
}

/// Un fichier de modèle trouvé dans le dossier choisi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub size: u64,
    /// Pas encore téléchargé (iCloud, OneDrive) : listé, jamais lancé (le lancer forcerait un téléchargement de plusieurs Go).
    pub dataless: bool,
    /// Une partie d'un modèle en plusieurs fichiers (`-00001-of-00003.gguf`) : non prise en charge.
    pub split: bool,
    /// Un modèle Whisper (`ggml-*.bin`) ; sinon un modèle de langue (`.gguf`).
    pub whisper: bool,
}

impl Found {
    /// Lançable tel quel.
    pub fn usable(&self) -> bool {
        !self.dataless && !self.split
    }
}

/// Le résultat d'un parcours du dossier choisi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    pub status: FolderStatus,
    pub models: Vec<Found>,
    /// Fichiers d'autres formats (MLX, ONNX, JSON…) passés sans bruit : la page en donne le nombre.
    pub ignored: usize,
}

impl Scan {
    pub fn only(status: FolderStatus) -> Self {
        Scan { status, models: Vec::new(), ignored: 0 }
    }
}

/// « …-00001-of-00003.gguf » : une partie d'un modèle coupé en plusieurs fichiers, qu'il faudrait tous avoir.
pub fn is_split_gguf(name: &str) -> bool {
    let lower = name.to_lowercase();
    let Some(stem) = lower.strip_suffix(".gguf") else { return false };
    let Some((before, after)) = stem.rsplit_once("-of-") else { return false };
    after.chars().all(|c| c.is_ascii_digit())
        && !after.is_empty()
        && before.rsplit('-').next().is_some_and(|n| n.len() >= 3 && n.chars().all(|c| c.is_ascii_digit()))
}

/// Un modèle de langue de mise au propre (`.gguf`), hors fichiers d'accompagnement : assistant MTP (`mtp-`), vision (`mmproj-`),
/// « embedding », et modèles de **transcription** au format GGUF (`SPEECH_GGUF`) : un GGUF de Parakeet ne serait sinon pris que pour
/// un modèle de mise au propre, choisi d'office. Même règle pour le dossier de Scriibe, le dossier choisi et la carte « Modèles installés ».
pub fn is_cleanup_gguf(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".gguf")
        && !name.starts_with("mmproj-")
        && !name.starts_with("mtp-")
        && !name.contains("embed")
        && !SPEECH_GGUF.iter().any(|n| name.contains(n))
}

/// Noms (en minuscules) des modèles de transcription distribués en GGUF : par liste de noms, comme `whisper::is_whisper_model`, plutôt
/// que par la lecture de `general.architecture` (un fichier à ouvrir à chaque scan). `lfm3` seul n'y est pas : c'est aussi une famille de
/// modèles de langue, que la mise au propre peut utiliser ; seule sa variante audio est exclue.
pub const SPEECH_GGUF: [&str; 7] = ["parakeet", "canary", "conformer", "qwen3-asr", "lfm2-audio", "lfm3-audio", "whisper"];

enum Seen {
    Whisper,
    Llama,
    /// Un fichier de la famille des modèles qui n'en est pas un à lister (assistant MTP, vision, VAD…) : passé, sans le compter.
    Companion,
    Other,
}

fn classify(name: &str) -> Seen {
    let lower = name.to_lowercase();
    if lower.ends_with(".gguf") {
        if is_cleanup_gguf(&lower) {
            Seen::Llama
        } else {
            Seen::Companion
        }
    } else if lower.starts_with("ggml-") && lower.ends_with(".bin") {
        if whisper::is_whisper_model(&lower) {
            Seen::Whisper
        } else {
            Seen::Companion
        }
    } else {
        Seen::Other
    }
}

/// Parcourt le dossier choisi. `scriibe_roots` : les dossiers de Scriibe (données, moteurs) ; un dossier choisi dedans est refusé, et le
/// parcours ne descend jamais dans l'un d'eux. Bloquant : passer par `scan_bounded` (ou `ModelLibrary`) hors du fil principal.
pub fn scan(reader: &dyn DirReader, folder: &Path, scriibe_roots: &[PathBuf]) -> Scan {
    if !folder.is_absolute() {
        return Scan::only(FolderStatus::Missing);
    }
    match reader.probe(folder) {
        Probe::Dir => {}
        Probe::Missing => return Scan::only(FolderStatus::Missing),
        Probe::NotADir => return Scan::only(FolderStatus::NotADir),
        Probe::Denied => return Scan::only(FolderStatus::Denied),
    }
    let roots: Vec<PathBuf> = scriibe_roots.iter().map(|r| reader.canonical(r).unwrap_or_else(|| r.clone())).collect();
    let canonical = reader.canonical(folder).unwrap_or_else(|| folder.to_path_buf());
    if scriibe_roots.iter().any(|r| folder.starts_with(r)) || roots.iter().any(|r| canonical.starts_with(r)) {
        return Scan::only(FolderStatus::InsideScriibe);
    }

    let mut result = Scan::only(FolderStatus::Empty);
    let mut visited: HashSet<PathBuf> = HashSet::from([canonical]);
    let mut stack: Vec<(PathBuf, usize)> = vec![(folder.to_path_buf(), 0)];
    let mut entries = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        let list = match reader.read_dir(&dir) {
            Ok(list) => list,
            // Le dossier choisi lui-même : son erreur est l'état ; un sous-dossier illisible est passé.
            Err(e) if depth == 0 => {
                // « Droits » seulement pour un vrai refus ; une autre erreur (volume réseau qui répond EIO, ETIMEDOUT…) se lit
                // comme un dossier injoignable (relecture C5, m3).
                let status = if e.kind() == io::ErrorKind::PermissionDenied { FolderStatus::Denied } else { FolderStatus::Missing };
                return Scan::only(status);
            }
            Err(_) => continue,
        };
        entries += list.len();
        if entries > MAX_ENTRIES {
            return Scan::only(FolderStatus::TooBig);
        }
        for entry in list {
            if entry.name.starts_with('.') {
                continue;
            }
            match entry.kind {
                EntryKind::Dir { canonical } => {
                    let inside_scriibe = roots.iter().any(|r| canonical.starts_with(r));
                    if depth < MAX_DEPTH && !inside_scriibe && visited.insert(canonical) {
                        stack.push((dir.join(&entry.name), depth + 1));
                    }
                }
                EntryKind::File { size, dataless } => match classify(&entry.name) {
                    Seen::Whisper | Seen::Llama => {
                        let whisper = matches!(classify(&entry.name), Seen::Whisper);
                        let split = !whisper && is_split_gguf(&entry.name);
                        result.models.push(Found { path: dir.join(&entry.name), size, dataless, split, whisper });
                    }
                    Seen::Companion => {}
                    Seen::Other => result.ignored += 1,
                },
                EntryKind::Other => {}
            }
        }
    }
    result.models.sort_by(|a, b| a.path.cmp(&b.path));
    if !result.models.is_empty() {
        result.status = FolderStatus::Ready;
    }
    result
}

/// Le résultat d'un parcours lancé sur un autre fil : il arrive quand il arrive.
struct Slot {
    result: Mutex<Option<Scan>>,
    done: Condvar,
}

impl Slot {
    fn start(reader: Arc<dyn DirReader>, folder: PathBuf, roots: Vec<PathBuf>) -> Arc<Slot> {
        let slot = Arc::new(Slot { result: Mutex::new(None), done: Condvar::new() });
        let filled = slot.clone();
        std::thread::spawn(move || {
            let found = scan(reader.as_ref(), &folder, &roots);
            *filled.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(found);
            filled.done.notify_all();
        });
        slot
    }

    fn take(&self) -> Option<Scan> {
        self.result.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    fn wait(&self, timeout: Duration) -> Option<Scan> {
        let guard = self.result.lock().unwrap_or_else(|e| e.into_inner());
        let (mut guard, _) = self.done.wait_timeout_while(guard, timeout, |r| r.is_none()).unwrap_or_else(|e| e.into_inner());
        guard.take()
    }
}

/// Parcourt le dossier choisi sur un autre fil, `timeout` au plus ; au-delà, « lent ou injoignable » (le fil finit seul).
pub fn scan_bounded(reader: Arc<dyn DirReader>, folder: &Path, roots: &[PathBuf], timeout: Duration) -> Scan {
    Slot::start(reader, folder.to_path_buf(), roots.to_vec()).wait(timeout).unwrap_or_else(|| Scan::only(FolderStatus::Slow))
}

#[derive(Default)]
struct Cache {
    /// Le dernier parcours terminé : dossier, heure, résultat.
    done: Option<(String, Duration, Arc<Scan>)>,
    /// Un parcours encore en cours (un volume qui ne répond pas) : on n'en lance pas un deuxième sur le même dossier.
    running: Option<(String, Arc<Slot>)>,
}

/// Les modèles de Scriibe : son dossier, plus le dossier choisi (réglage `extraModelsFolder`, relu à chaque appel).
pub struct ModelLibrary {
    fs: Arc<dyn FileSystem>,
    reader: Arc<dyn DirReader>,
    clock: Arc<dyn Clock>,
    own: PathBuf,
    roots: Vec<PathBuf>,
    chosen: Arc<dyn Fn() -> String + Send + Sync>,
    timeout: Duration,
    cache: Mutex<Cache>,
}

impl ModelLibrary {
    /// `own` : le dossier des modèles de Scriibe ; `roots` : les dossiers de Scriibe (données, moteurs), interdits comme dossier choisi.
    /// Ne lit rien : le premier parcours se fait à la première demande, borné.
    pub fn new(
        fs: Arc<dyn FileSystem>,
        reader: Arc<dyn DirReader>,
        clock: Arc<dyn Clock>,
        own: PathBuf,
        roots: Vec<PathBuf>,
        chosen: Arc<dyn Fn() -> String + Send + Sync>,
    ) -> Self {
        Self { fs, reader, clock, own, roots, chosen, timeout: SCAN_TIMEOUT, cache: Mutex::new(Cache::default()) }
    }

    /// Délai du parcours (les essais le raccourcissent).
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn own_folder(&self) -> &Path {
        &self.own
    }

    /// Le dossier choisi tel que réglé (sans espaces autour), ou rien.
    pub fn chosen_folder(&self) -> Option<PathBuf> {
        let text = (self.chosen)();
        let text = text.trim();
        (!text.is_empty()).then(|| PathBuf::from(text))
    }

    fn lock(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Oublie le dernier parcours : le prochain appel relit le dossier choisi (la page, après un changement de réglage).
    pub fn refresh(&self) {
        self.lock().done = None;
    }

    /// Le parcours du dossier choisi : celui en cache s'il a moins de `FRESH_FOR`, sinon un nouveau, borné par le délai.
    pub fn extra(&self) -> Arc<Scan> {
        let Some(folder) = self.chosen_folder() else { return Arc::new(Scan::only(FolderStatus::NotSet)) };
        let key = folder.to_string_lossy().into_owned();
        let now = self.clock.now();
        let slot = {
            let mut cache = self.lock();
            if let Some((running_key, slot)) = cache.running.clone() {
                if let Some(found) = slot.take() {
                    cache.running = None;
                    cache.done = Some((running_key, now, Arc::new(found)));
                } else if running_key == key {
                    return Arc::new(Scan::only(FolderStatus::Slow));
                }
            }
            if let Some((done_key, at, found)) = &cache.done {
                if *done_key == key && now.saturating_sub(*at) < FRESH_FOR {
                    return found.clone();
                }
            }
            let slot = Slot::start(self.reader.clone(), folder, self.roots.clone());
            cache.running = Some((key.clone(), slot.clone()));
            slot
        };
        let Some(found) = slot.wait(self.timeout) else {
            // Un autre appel a pu ramasser ce résultat pendant l'attente.
            let cache = self.lock();
            return match &cache.done {
                Some((done_key, _, found)) if *done_key == key && cache.running.is_none() => found.clone(),
                _ => Arc::new(Scan::only(FolderStatus::Slow)),
            };
        };
        let found = Arc::new(found);
        let mut cache = self.lock();
        if cache.running.as_ref().is_some_and(|(_, s)| Arc::ptr_eq(s, &slot)) {
            cache.running = None;
        }
        cache.done = Some((key, self.clock.now(), found.clone()));
        found
    }

    /// Les modèles Whisper : ceux de Scriibe, puis ceux du dossier choisi qui se lancent tels quels ; une seule copie par modèle (celle de
    /// Scriibe d'abord), le meilleur d'abord.
    pub fn whisper_models(&self) -> Vec<String> {
        let extra = self.extra();
        let sizes: HashMap<String, u64> = extra.models.iter().map(|f| (f.path.to_string_lossy().into_owned(), f.size)).collect();
        let mut found: Vec<String> = self
            .fs
            .walk(&self.own)
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|p| whisper::is_whisper_model(p))
            .collect();
        found.extend(extra.models.iter().filter(|f| f.whisper && f.usable()).map(|f| f.path.to_string_lossy().into_owned()));
        let size = |p: &str| sizes.get(p).copied().or_else(|| std::fs::metadata(p).ok().map(|m| m.len()));
        let mut models = whisper::distinct(&found, size);
        models.sort_by(|a, b| whisper::score(b, None).cmp(&whisper::score(a, None)).then_with(|| a.cmp(b)));
        models
    }

    /// Les modèles de mise au propre (GGUF) qui se lancent tels quels, le meilleur d'abord : essayés, adaptés, puis trop gros (choisis
    /// automatiquement seulement s'il n'y a rien d'autre).
    pub fn llama_models(&self) -> Vec<String> {
        self.llama_choices().into_iter().filter(|c| c.fit.launchable()).map(|c| c.path).collect()
    }

    /// Tous les modèles de mise au propre, pour le sélecteur : ceux de Scriibe et ceux du dossier choisi, avec leur classement (§ 5 du
    /// cadrage) ; essayés, puis adaptés, puis non adaptés, et dans chaque groupe l'ordre de `llama::sort_models`.
    pub fn llama_choices(&self) -> Vec<Choice> {
        let mut paths = llama::detect_models(self.fs.as_ref(), std::slice::from_ref(&self.own), Some(&self.own));
        let extra = self.extra();
        paths.extend(extra.models.iter().filter(|f| !f.whisper).map(|f| f.path.to_string_lossy().into_owned()));
        llama::sort_models(&mut paths, Some(&self.own));
        let mut choices: Vec<Choice> = paths
            .into_iter()
            .map(|path| match extra.models.iter().find(|f| f.path.to_string_lossy() == path) {
                Some(f) => Choice { fit: llama_fit(f), size: Some(f.size), own: false, path },
                None => {
                    let size = std::fs::metadata(&path).ok().map(|m| m.len());
                    let found = Found {
                        path: PathBuf::from(&path),
                        size: size.unwrap_or(0),
                        dataless: self.fs.is_dataless(Path::new(&path)),
                        split: is_split_gguf(crate::file_name(&path)),
                        whisper: false,
                    };
                    Choice { fit: llama_fit(&found), size, own: true, path }
                }
            })
            .collect();
        // Tri stable : l'ordre de `sort_models` reste dans chaque groupe.
        choices.sort_by_key(|c| c.fit.rank());
        choices
    }
}

/// Plafond d'un modèle de mise au propre adapté à une dictée : 6 Go (10⁹ octets). Banc de mise au propre du 25/11/2026 (Mac 32 Go) :
/// Gemma 4 E4B (3,4 à 5,2 Go) 0,5 s et Ministral 3 3B 0,4 s par dictée ; Gemma 4 12B (6,5 Go et plus) 35 s et 26B-A4B 11 s. Le seuil
/// laisse passer les modèles de 2 à 4 milliards de paramètres effectifs en Q4 et écarte les 12 B et plus. La taille du fichier se lit sans
/// l'ouvrir ; le nombre de paramètres de l'en-tête (« 7.5B » pour Gemma E4B) tromperait.
pub const MAX_CLEANUP_BYTES: u64 = 6_000_000_000;

/// Modèles de mise au propre passés au banc du 25/11/2026 avec un bon résultat (copie LaToucheCarre comprise) : un morceau du nom.
pub const TRIED_LLAMA: [&str; 1] = ["gemma-4-e4b"];
/// Modèles Whisper en service chez l'auteur (q5_0, q8_0) : un morceau du nom.
pub const TRIED_WHISPER: [&str; 1] = ["large-v3-turbo"];

/// Le classement d'un modèle pour Scriibe (§ 5 du cadrage).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// Passé au banc avec un bon résultat.
    Tried,
    /// Adapté : assez petit pour une dictée.
    Fits,
    /// Plus de `MAX_CLEANUP_BYTES` : trop lent pour une dictée (sélectionnable quand même, avec avertissement).
    TooBig,
    /// Modèle en plusieurs fichiers : non pris en charge.
    Split,
    /// Pas encore téléchargé (iCloud, OneDrive) : jamais lancé.
    NotDownloaded,
}

impl Fit {
    pub fn code(self) -> &'static str {
        match self {
            Fit::Tried => "tried",
            Fit::Fits => "fits",
            Fit::TooBig => "too-big",
            Fit::Split => "split",
            Fit::NotDownloaded => "not-downloaded",
        }
    }

    /// Adapté à Scriibe (essayé ou non).
    pub fn adapted(self) -> bool {
        matches!(self, Fit::Tried | Fit::Fits)
    }

    /// Peut être lancé (un modèle trop gros l'est, lentement ; un fichier absent ou en morceaux, non).
    pub fn launchable(self) -> bool {
        !matches!(self, Fit::Split | Fit::NotDownloaded)
    }

    fn rank(self) -> u8 {
        match self {
            Fit::Tried => 0,
            Fit::Fits => 1,
            Fit::TooBig => 2,
            Fit::Split => 3,
            Fit::NotDownloaded => 4,
        }
    }

    /// La raison d'un « non adapté », en une ligne (journal, diagnostic ; la page écrit la sienne à partir du code).
    pub fn reason(self, size: u64) -> Option<String> {
        match self {
            Fit::Tried | Fit::Fits => None,
            Fit::TooBig => Some(format!("trop gros ({:.1} Go) : trop lent pour une dictée", size as f64 / 1e9).replace('.', ",")),
            Fit::Split => Some("modèle en plusieurs fichiers, non pris en charge".into()),
            Fit::NotDownloaded => Some("pas encore téléchargé (iCloud ou OneDrive)".into()),
        }
    }
}

fn tried(name: &str, marks: &[&str]) -> bool {
    let name = name.to_lowercase();
    marks.iter().any(|m| name.contains(m))
}

/// Le classement d'un modèle de mise au propre : pas téléchargé, en plusieurs fichiers, trop gros, essayé, adapté (dans cet ordre).
pub fn llama_fit(found: &Found) -> Fit {
    let name = found.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if found.dataless {
        Fit::NotDownloaded
    } else if found.split || is_split_gguf(&name) {
        Fit::Split
    } else if found.size > MAX_CLEANUP_BYTES {
        Fit::TooBig
    } else if tried(&name, &TRIED_LLAMA) {
        Fit::Tried
    } else {
        Fit::Fits
    }
}

/// Un modèle Whisper : tous adaptés (de 75 Mo à 3 Go, tous assez rapides), sans seuil ; « essayé » pour large-v3-turbo.
pub fn whisper_fit(found: &Found) -> Fit {
    let name = found.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if found.dataless {
        Fit::NotDownloaded
    } else if tried(&name, &TRIED_WHISPER) {
        Fit::Tried
    } else {
        Fit::Fits
    }
}

/// Une entrée du sélecteur de modèle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub path: String,
    /// Taille du fichier, si elle se lit.
    pub size: Option<u64>,
    pub fit: Fit,
    /// Dans le dossier de Scriibe (sinon : dossier choisi, lecture seule).
    pub own: bool,
}

/// Le dossier des modèles de LM Studio, proposé par le bouton « Dossier de LM Studio » (`.lmstudio` est caché : invisible dans la
/// boîte de choix du Mac et de Linux). Dans l'ordre : `downloadsFolder` de `<home>/.lmstudio/settings.json` (**lu**, jamais écrit),
/// puis `<home>/.lmstudio/models`, puis, sous Linux, l'ancien emplacement `<home>/.cache/lm-studio/models`. Seul un dossier qui existe
/// est proposé. `read` rend le texte d'un fichier, `is_dir` dit si un chemin est un dossier (les essais les simulent).
pub fn lm_studio_folder(
    home: &Path,
    linux: bool,
    read: impl Fn(&Path) -> Option<String>,
    is_dir: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let base = home.join(".lmstudio");
    let chosen = read(&base.join("settings.json"))
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|json| json["downloadsFolder"].as_str().map(str::trim).map(PathBuf::from))
        .filter(|p| p.is_absolute());
    let mut candidates: Vec<PathBuf> = chosen.into_iter().collect();
    candidates.push(base.join("models"));
    if linux {
        candidates.push(home.join(".cache").join("lm-studio").join("models"));
    }
    candidates.into_iter().find(|p| is_dir(p))
}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
