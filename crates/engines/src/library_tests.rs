//! Le dossier choisi, cas par cas (tableau « Cas limites » du cadrage du dossier des modèles) : un disque simulé, jamais le vrai.

use super::*;
use crate::testing::FakeWorld;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Un préfixe absolu sur tous les systèmes (sous Windows, « /x » n'est pas absolu) ; rien n'est lu ni écrit dessous.
fn root() -> PathBuf {
    std::env::temp_dir().join("scriibe-faux-disque")
}

fn own() -> PathBuf {
    root().join("data").join("models")
}

fn lms() -> PathBuf {
    root().join("lmstudio").join("models")
}

fn file(name: &str, size: u64) -> Entry {
    Entry { name: name.into(), kind: EntryKind::File { size, dataless: false } }
}

fn cloud(name: &str, size: u64) -> Entry {
    Entry { name: name.into(), kind: EntryKind::File { size, dataless: true } }
}

fn dir(name: &str, canonical: &Path) -> Entry {
    Entry { name: name.into(), kind: EntryKind::Dir { canonical: canonical.to_path_buf() } }
}

/// Un disque simulé : des dossiers et leurs entrées. Il compte ses lectures et peut ne jamais répondre (volume réseau injoignable).
#[derive(Default)]
struct FakeReader {
    dirs: HashMap<PathBuf, Vec<Entry>>,
    probes: HashMap<PathBuf, Probe>,
    denied: HashSet<PathBuf>,
    hang: Option<Arc<(Mutex<bool>, Condvar)>>,
    reads: AtomicUsize,
}

impl FakeReader {
    fn with(mut self, path: PathBuf, entries: Vec<Entry>) -> Self {
        self.dirs.insert(path, entries);
        self
    }
}

impl DirReader for FakeReader {
    fn probe(&self, path: &Path) -> Probe {
        if let Some(p) = self.probes.get(path) {
            return *p;
        }
        if self.dirs.contains_key(path) {
            Probe::Dir
        } else {
            Probe::Missing
        }
    }
    fn canonical(&self, path: &Path) -> Option<PathBuf> {
        Some(path.to_path_buf())
    }
    fn read_dir(&self, dir: &Path) -> io::Result<Vec<Entry>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if let Some(gate) = &self.hang {
            let (lock, cv) = &**gate;
            let _open = cv.wait_while(lock.lock().unwrap(), |open| !*open).unwrap();
        }
        if self.denied.contains(dir) {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        self.dirs.get(dir).cloned().ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }
}

/// Le dossier de Scriibe, simulé : une liste de fichiers.
struct OwnFs(Vec<PathBuf>, Vec<PathBuf>);

impl FileSystem for OwnFs {
    fn exists(&self, path: &Path) -> bool {
        self.0.iter().chain(&self.1).any(|f| f == path)
    }
    fn list_dir(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
    fn walk(&self, root: &Path) -> Vec<PathBuf> {
        self.0.iter().filter(|f| f.starts_with(root)).cloned().collect()
    }
    fn is_dataless(&self, path: &Path) -> bool {
        self.1.iter().any(|f| f == path)
    }
}

fn own_fs() -> Arc<OwnFs> {
    Arc::new(OwnFs(vec![own().join("ggml-small.bin"), own().join("latouchecarre-gemma-4-E4B.gguf")], Vec::new()))
}

fn library(reader: FakeReader, chosen: &str) -> (ModelLibrary, Arc<FakeReader>) {
    let reader = Arc::new(reader);
    let chosen = chosen.to_string();
    let lib =
        ModelLibrary::new(own_fs(), reader.clone(), FakeWorld::new(), own(), vec![root().join("data")], Arc::new(move || chosen.clone()))
            .with_timeout(Duration::from_millis(200));
    (lib, reader)
}

fn s(p: PathBuf) -> String {
    p.to_string_lossy().into_owned()
}

/// LM Studio tel qu'il range ses modèles (éditeur/modèle/fichier), avec ses fichiers d'accompagnement et d'autres formats.
fn lm_studio() -> FakeReader {
    let gemma = lms().join("ggml-org").join("gemma-4-E4B-it-GGUF");
    let mlx = lms().join("mlx-community").join("Qwen3-4B-MLX");
    let whisper = lms().join("ggerganov").join("whisper");
    FakeReader::default()
        .with(
            lms(),
            vec![
                dir("ggml-org", &lms().join("ggml-org")),
                dir("mlx-community", &lms().join("mlx-community")),
                dir("ggerganov", &lms().join("ggerganov")),
                file("silero_vad.onnx", 2_000_000),
                dir(".cache", &lms().join(".cache")),
            ],
        )
        .with(lms().join("ggml-org"), vec![dir("gemma-4-E4B-it-GGUF", &gemma)])
        .with(
            gemma.clone(),
            vec![
                file("gemma-4-E4B-it-Q4_0.gguf", 4_300_000_000),
                file("mmproj-gemma-4-E4B-it-f16.gguf", 900_000_000),
                file("mtp-gemma-4-E4B-it-Q8_0.gguf", 40_000_000),
                file("README.md", 3_000),
            ],
        )
        .with(lms().join("mlx-community"), vec![dir("Qwen3-4B-MLX", &mlx)])
        .with(mlx, vec![file("model.safetensors", 2_000_000_000), file("config.json", 1_000), file("tokenizer.jinja", 500)])
        .with(lms().join("ggerganov"), vec![dir("whisper", &whisper)])
        .with(whisper, vec![file("ggml-large-v3-turbo-q8_0.bin", 874_000_000), file("ggml-silero-v5.1.2.bin", 800_000)])
}

#[test]
fn an_empty_path_changes_nothing() {
    let (lib, reader) = library(lm_studio(), "  ");
    assert_eq!(lib.extra().status, FolderStatus::NotSet);
    assert_eq!(lib.whisper_models(), vec![s(own().join("ggml-small.bin"))]);
    assert_eq!(lib.llama_models(), vec![s(own().join("latouchecarre-gemma-4-E4B.gguf"))]);
    assert_eq!(reader.reads.load(Ordering::SeqCst), 0, "aucun dossier lu");
}

#[test]
fn mixed_formats_go_to_their_list_and_the_rest_is_counted() {
    let (lib, _) = library(lm_studio(), &s(lms()));
    let scan = lib.extra();
    assert_eq!(scan.status, FolderStatus::Ready);
    // onnx, README.md, safetensors, json, jinja : 5 fichiers d'autres formats ; mmproj, mtp et silero passent sans être comptés.
    assert_eq!(scan.ignored, 5);
    let gemma = lms().join("ggml-org").join("gemma-4-E4B-it-GGUF").join("gemma-4-E4B-it-Q4_0.gguf");
    let turbo = lms().join("ggerganov").join("whisper").join("ggml-large-v3-turbo-q8_0.bin");
    assert_eq!(lib.whisper_models(), vec![s(turbo), s(own().join("ggml-small.bin"))]);
    assert_eq!(lib.llama_models(), vec![s(own().join("latouchecarre-gemma-4-E4B.gguf")), s(gemma)]);
}

#[test]
fn a_missing_folder_or_unplugged_disk_falls_back_to_scriibes_folder() {
    for chosen in [s(root().join("disque-debranche").join("models")), "modeles/relatifs".to_string()] {
        let (lib, _) = library(lm_studio(), &chosen);
        assert_eq!(lib.extra().status, FolderStatus::Missing, "{chosen}");
        assert_eq!(lib.whisper_models(), vec![s(own().join("ggml-small.bin"))]);
        assert_eq!(lib.extra().status.message(), Some("dossier introuvable"));
    }
}

#[test]
fn a_file_is_not_a_folder() {
    let mut reader = lm_studio();
    reader.probes.insert(lms().join("README.md"), Probe::NotADir);
    let (lib, _) = library(reader, &s(lms().join("README.md")));
    assert_eq!(lib.extra().status, FolderStatus::NotADir);
}

#[test]
fn a_folder_without_read_rights_says_so() {
    let mut reader = lm_studio();
    reader.probes.insert(root().join("protege"), Probe::Denied);
    let (lib, _) = library(reader, &s(root().join("protege")));
    assert_eq!(lib.extra().status, FolderStatus::Denied);

    // Le dossier se voit, mais sa lecture est refusée (Mac : accès refusé à Documents, Bureau, iCloud Drive).
    let mut reader = lm_studio();
    reader.denied.insert(lms());
    let (lib, _) = library(reader, &s(lms()));
    assert_eq!(lib.extra().status, FolderStatus::Denied);
    assert_eq!(lib.llama_models(), vec![s(own().join("latouchecarre-gemma-4-E4B.gguf"))]);

    // Un sous-dossier illisible est passé, le reste est lu.
    let mut reader = lm_studio();
    reader.denied.insert(lms().join("mlx-community"));
    let (lib, _) = library(reader, &s(lms()));
    assert_eq!(lib.extra().status, FolderStatus::Ready);
}

#[test]
fn an_empty_folder_or_one_without_models_says_so() {
    let empty = root().join("vide");
    let (lib, _) = library(FakeReader::default().with(empty.clone(), Vec::new()), &s(empty.clone()));
    assert_eq!((lib.extra().status, lib.extra().ignored), (FolderStatus::Empty, 0));

    let (lib, _) = library(FakeReader::default().with(empty.clone(), vec![file("model.onnx", 1), file("x.safetensors", 1)]), &s(empty));
    assert_eq!((lib.extra().status, lib.extra().ignored), (FolderStatus::Empty, 2));
}

#[test]
fn a_cloud_file_not_yet_downloaded_is_listed_but_never_chosen() {
    let folder = root().join("icloud");
    let reader = FakeReader::default()
        .with(folder.clone(), vec![cloud("qwen3.5-4b-Q4_K_M.gguf", 2_700_000_000), cloud("ggml-large-v3-turbo.bin", 1_600_000_000)]);
    let (lib, _) = library(reader, &s(folder.clone()));
    let scan = lib.extra();
    assert_eq!(scan.status, FolderStatus::Ready);
    assert!(scan.models.iter().all(|f| f.dataless && !f.usable()));
    assert_eq!(lib.llama_models(), vec![s(own().join("latouchecarre-gemma-4-E4B.gguf"))], "jamais choisi automatiquement");
    assert_eq!(lib.whisper_models(), vec![s(own().join("ggml-small.bin"))]);

    // Choisi à la main, il n'est pas lancé non plus : un autre modèle sert, le réglage reste tel quel.
    let chosen = s(folder.join("qwen3.5-4b-Q4_K_M.gguf"));
    let fs = OwnFs(vec![own().join("a.gguf")], vec![folder.join("qwen3.5-4b-Q4_K_M.gguf")]);
    assert_eq!(llama::resolved_model(&fs, &chosen, &[s(own().join("a.gguf"))]), s(own().join("a.gguf")));
}

#[test]
fn a_model_in_several_files_is_listed_but_never_chosen() {
    let folder = root().join("gros");
    let reader = FakeReader::default().with(folder.clone(), vec![file("big-Q4_K_M-00001-of-00003.gguf", 5_000_000_000)]);
    let (lib, _) = library(reader, &s(folder));
    assert!(lib.extra().models[0].split);
    assert_eq!(lib.llama_models(), vec![s(own().join("latouchecarre-gemma-4-E4B.gguf"))]);
    assert!(is_split_gguf("Model-Q4_K_M-00001-of-00003.gguf") && !is_split_gguf("model-of-the-year.gguf"));
}

#[test]
fn the_same_whisper_model_in_both_folders_is_kept_once_scriibes_copy_first() {
    let folder = root().join("autre");
    // La copie de Scriibe n'a pas de taille lisible ici (faux disque) : les deux restent listées.
    let (lib, _) = library(FakeReader::default().with(folder.clone(), vec![file("ggml-small.bin", 487_601_967)]), &s(folder.clone()));
    assert_eq!(lib.whisper_models().len(), 2);
    // `distinct` (même nom, même taille) garde la première copie ; `whisper_models` met celles de Scriibe devant les autres.
    let copies = [s(own().join("ggml-small.bin")), s(folder.join("ggml-small.bin"))];
    assert_eq!(whisper::distinct(&copies, |_| Some(487_601_967)), vec![s(own().join("ggml-small.bin"))]);
}

#[test]
fn a_chosen_model_that_disappears_is_replaced_without_rewriting_the_setting_and_comes_back() {
    let chosen = s(lms().join("ggml-org").join("gemma-4-E4B-it-GGUF").join("gemma-4-E4B-it-Q4_0.gguf"));
    let fallback = s(own().join("latouchecarre-gemma-4-E4B.gguf"));
    let unplugged = OwnFs(vec![own().join("latouchecarre-gemma-4-E4B.gguf")], Vec::new());
    assert_eq!(llama::resolved_model(&unplugged, &chosen, std::slice::from_ref(&fallback)), fallback);
    let back = OwnFs(vec![own().join("latouchecarre-gemma-4-E4B.gguf"), PathBuf::from(&chosen)], Vec::new());
    assert_eq!(llama::resolved_model(&back, &chosen, std::slice::from_ref(&fallback)), chosen, "le disque revenu, le modèle choisi resert");
    // Whisper : le choix est gardé tel quel (le moteur dit « Fichier introuvable » s'il manque), jamais remplacé dans les réglages.
    assert_eq!(whisper::resolved_model("/disque/ggml-x.bin", &[]), "/disque/ggml-x.bin");
}

#[test]
fn a_link_loop_visits_each_folder_once() {
    let folder = root().join("boucle");
    let sub = folder.join("sous");
    let reader = FakeReader::default()
        .with(folder.clone(), vec![dir("sous", &sub), file("ggml-base.bin", 147_000_000)])
        // « retour » est un lien vers le dossier choisi lui-même, « encore » vers son parent « sous ».
        .with(sub.clone(), vec![dir("retour", &folder), dir("encore", &sub), file("gemma-4-E4B-it-Q4_0.gguf", 4_300_000_000)]);
    let (lib, reader) = library(reader, &s(folder));
    assert_eq!(lib.extra().models.len(), 2);
    assert_eq!(reader.reads.load(Ordering::SeqCst), 2, "chaque dossier lu une fois");
}

#[test]
fn the_walk_stops_at_four_levels() {
    let mut reader = FakeReader::default();
    let mut path = root().join("profond");
    let top = path.clone();
    for level in 1..=6 {
        let next = path.join(format!("n{level}"));
        reader.dirs.insert(path.clone(), vec![dir(&format!("n{level}"), &next), file(&format!("ggml-niveau-{level}.bin"), 1)]);
        path = next;
    }
    let (lib, _) = library(reader, &s(top));
    let names: Vec<String> = lib.extra().models.iter().map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
    // Niveau 1 = le dossier choisi (profondeur 0) ; MAX_DEPTH = 4 sous-dossiers : niveaux 1 à 5.
    assert_eq!(names.len(), MAX_DEPTH + 1, "{names:?}");
    assert!(!names.iter().any(|n| n.contains("niveau-6")));
}

#[test]
fn a_huge_folder_stops_at_the_entry_limit() {
    let home = root().join("maison");
    let entries: Vec<Entry> = (0..=MAX_ENTRIES).map(|i| file(&format!("photo-{i}.jpg"), 10)).collect();
    let (lib, _) = library(FakeReader::default().with(home.clone(), entries), &s(home));
    let scan = lib.extra();
    assert_eq!((scan.status, scan.models.len()), (FolderStatus::TooBig, 0));
    assert_eq!(lib.whisper_models(), vec![s(own().join("ggml-small.bin"))]);
}

#[test]
fn scriibes_own_folder_or_a_folder_inside_is_refused() {
    for chosen in [own(), own().join("sous"), root().join("data")] {
        let reader = FakeReader::default().with(chosen.clone(), vec![file("ggml-base.bin", 1)]);
        let (lib, _) = library(reader, &s(chosen.clone()));
        assert_eq!(lib.extra().status, FolderStatus::InsideScriibe, "{}", chosen.display());
    }
    // Un dossier qui contient celui de Scriibe est accepté, mais le parcours n'y redescend pas.
    let reader = FakeReader::default()
        .with(root(), vec![dir("data", &root().join("data")), file("ggml-tiny.bin", 1)])
        .with(root().join("data"), vec![dir("models", &own())])
        .with(own(), vec![file("ggml-small.bin", 1)]);
    let (lib, reader) = library(reader, &s(root()));
    assert_eq!(lib.extra().models.len(), 1);
    assert_eq!(reader.reads.load(Ordering::SeqCst), 1);
}

#[test]
fn a_slow_folder_gives_up_after_the_delay_and_never_piles_up_walks() {
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let mut reader = lm_studio();
    reader.hang = Some(gate.clone());
    let (lib, reader) = library(reader, &s(lms()));
    assert_eq!(lib.extra().status, FolderStatus::Slow);
    assert_eq!(lib.llama_models(), vec![s(own().join("latouchecarre-gemma-4-E4B.gguf"))]);
    assert_eq!(reader.reads.load(Ordering::SeqCst), 1, "un seul parcours en cours, pas un de plus à chaque demande");
    // Le volume répond enfin : le parcours en cours est ramassé.
    *gate.0.lock().unwrap() = true;
    gate.1.notify_all();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while lib.extra().status == FolderStatus::Slow && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert_eq!(lib.extra().status, FolderStatus::Ready);
}

#[test]
fn a_walk_is_reused_for_a_minute_then_redone() {
    let world = FakeWorld::new();
    let reader = Arc::new(lm_studio());
    let folder = s(lms());
    let lib = ModelLibrary::new(own_fs(), reader.clone(), world.clone(), own(), Vec::new(), Arc::new(move || folder.clone()));
    lib.llama_models();
    lib.whisper_models();
    let once = reader.reads.load(Ordering::SeqCst);
    world.advance(FRESH_FOR);
    lib.llama_models();
    assert_eq!(reader.reads.load(Ordering::SeqCst), once * 2);
    lib.refresh();
    lib.llama_models();
    assert_eq!(reader.reads.load(Ordering::SeqCst), once * 3);
}

#[test]
fn the_app_starts_with_a_valid_invalid_empty_or_absent_path() {
    for chosen in [s(lms()), "pas un chemin\0".to_string(), String::new(), s(root().join("absent"))] {
        let (lib, _) = library(lm_studio(), &chosen);
        assert!(!lib.whisper_models().is_empty() && !lib.llama_models().is_empty(), "{chosen:?}");
    }
}

#[test]
fn the_real_reader_never_follows_a_link_loop_and_reads_no_content() {
    let base = std::env::temp_dir().join(format!("scriibe-library-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let folder = base.join("choisi");
    std::fs::create_dir_all(folder.join("org").join("modele")).unwrap();
    std::fs::write(folder.join("org").join("modele").join("gemma-4-E4B-it-Q4_0.gguf"), b"GGUF").unwrap();
    std::fs::write(folder.join("model.onnx"), b"x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&folder, folder.join("org").join("boucle")).unwrap();
    let scan = scan(&RealDirReader, &folder, &[base.join("data")]);
    assert_eq!(scan.status, FolderStatus::Ready);
    assert_eq!(scan.models.len(), 1);
    assert_eq!((scan.models[0].size, scan.models[0].dataless), (4, false));
    assert_eq!(scan.ignored, 1);
    assert_eq!(RealDirReader.probe(&folder.join("model.onnx")), Probe::NotADir);
    assert_eq!(RealDirReader.probe(&base.join("absent")), Probe::Missing);
    let _ = std::fs::remove_dir_all(&base);
}
