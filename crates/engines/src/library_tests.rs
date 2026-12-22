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
    /// Lecture qui échoue autrement qu'un refus (volume réseau : EIO, délai dépassé).
    broken: HashSet<PathBuf>,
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
        if self.broken.contains(dir) {
            return Err(io::Error::other("Input/output error"));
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

    // Une autre erreur qu'un refus (volume réseau qui répond EIO) n'est pas « droits » : le dossier est injoignable.
    let mut reader = lm_studio();
    reader.broken.insert(lms());
    let (lib, _) = library(reader, &s(lms()));
    assert_eq!(lib.extra().status, FolderStatus::Missing);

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
    // Whisper : même règle (relecture C5, M1). Disque débranché : le modèle de Scriibe sert ; revenu : le choisi resert ; sans autre
    // modèle, le choix est gardé tel quel (le moteur dit « Fichier introuvable »). Le réglage n'est jamais réécrit.
    let w_chosen = s(lms().join("ggml-large-v3-turbo-q8_0.bin"));
    let w_fallback = s(own().join("ggml-small.bin"));
    let w_unplugged = OwnFs(vec![own().join("ggml-small.bin")], Vec::new());
    assert_eq!(whisper::resolved_model(&w_unplugged, &w_chosen, std::slice::from_ref(&w_fallback)), w_fallback);
    let w_back = OwnFs(vec![own().join("ggml-small.bin"), PathBuf::from(&w_chosen)], Vec::new());
    assert_eq!(whisper::resolved_model(&w_back, &w_chosen, std::slice::from_ref(&w_fallback)), w_chosen);
    assert_eq!(whisper::resolved_model(&w_unplugged, &w_chosen, &[]), w_chosen, "rien d'autre : le choix est gardé");
    let w_cloud = OwnFs(vec![own().join("ggml-small.bin")], vec![PathBuf::from(&w_chosen)]);
    assert_eq!(whisper::resolved_model(&w_cloud, &w_chosen, std::slice::from_ref(&w_fallback)), w_fallback, "resté dans le nuage");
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

/// Les modèles de mise au propre du dossier de LM Studio de l'auteur (relevé du 08/12/2026, § 5 du cadrage) : noms réels, tailles
/// arrondies (le relevé exact n'a pas pu être refait depuis la session) ; le classement ne dépend que du seuil de 6 Go.
const LM_STUDIO_08_12: [(&str, u64, bool); 18] = [
    ("gemma-4-E4B-it-Q4_0.gguf", 4_300_000_000, true),
    ("LaToucheCarre-Texte-XL-Gemma-4-E4B-QAT-UD-Q4_K_XL-FR-EN.gguf", 3_436_577_312, true),
    ("Qwen3.5-2B-Q4_K_M.gguf", 1_300_000_000, true),
    ("Qwen3.5-4B-Q4_K_M.gguf", 2_700_000_000, true),
    ("granite-4.1-3b-Q4_K_M.gguf", 2_000_000_000, true),
    ("Ministral-3-3B-Instruct-2512-Q4_K_M.gguf", 2_100_000_000, true),
    ("SmolLM3-3B-Q4_K_M.gguf", 1_900_000_000, true),
    ("Qwen2.5-VL-7B-Instruct-Q4_K_M.gguf", 4_400_000_000, true),
    ("gemma-4-12B-it-Q4_0.gguf", 6_900_000_000, false),
    ("gemma-4-12B-it-Q4_K_M.gguf", 7_300_000_000, false),
    ("gemma-4-12B-it-Q5_K_M.gguf", 8_400_000_000, false),
    ("gemma-4-12B-it-Q6_K.gguf", 9_700_000_000, false),
    ("gemma-4-12B-it-Q8_0.gguf", 12_500_000_000, false),
    ("gemma-4-26B-A4B-it-Q4_K_M.gguf", 15_000_000_000, false),
    ("Mistral-Small-3.2-24B-Instruct-2506-Q4_K_M.gguf", 14_300_000_000, false),
    ("Qwen3.8-27B-Q4_K_M.gguf", 16_500_000_000, false),
    ("Qwen3.6-35B-A3B-Q4_K_M.gguf", 21_000_000_000, false),
    ("Qwen3-Coder-30B-A3B-Instruct-Q4_K_M.gguf", 18_600_000_000, false),
];

#[test]
fn lm_studio_models_are_sorted_into_adapted_and_not_adapted() {
    let folder = root().join("lms-relevé");
    let entries: Vec<Entry> = LM_STUDIO_08_12.iter().map(|(n, s, _)| file(n, *s)).collect();
    let (lib, _) = library(FakeReader::default().with(folder.clone(), entries), &s(folder.clone()));
    let choices = lib.llama_choices();
    let name = |c: &Choice| crate::file_name(&c.path).to_string();
    for (n, _, adapted) in LM_STUDIO_08_12 {
        let c = choices.iter().find(|c| name(c) == n).unwrap_or_else(|| panic!("{n} absent"));
        assert_eq!(c.fit.adapted(), adapted, "{n} : {:?}", c.fit);
        assert!(!c.own);
    }
    // Essayés : les deux Gemma 4 E4B de LM Studio et la copie de Scriibe ; en tête du sélecteur.
    let tried: Vec<String> = choices.iter().filter(|c| c.fit == Fit::Tried).map(name).collect();
    assert_eq!(tried.len(), 3, "{tried:?}");
    let ranks: Vec<Fit> = choices.iter().map(|c| c.fit).collect();
    let first_fits = ranks.iter().position(|f| *f == Fit::Fits).unwrap();
    let first_big = ranks.iter().position(|f| *f == Fit::TooBig).unwrap();
    assert!(ranks[..first_fits].iter().all(|f| *f == Fit::Tried) && ranks[first_fits..first_big].iter().all(|f| *f == Fit::Fits));
    assert!(ranks[first_big..].iter().all(|f| *f == Fit::TooBig));
    assert_eq!(choices.first().map(|c| c.own), Some(true), "à égalité, la copie de Scriibe d'abord");
    // Choix automatique : jamais un trop gros tant qu'un adapté existe ; un trop gros reste lançable si on le choisit.
    assert!(lib.llama_models().first().is_some_and(|m| m.contains("atouche")));
    assert_eq!(lib.llama_models().len(), choices.len());
    let big = choices.iter().find(|c| name(c) == "gemma-4-12B-it-Q4_0.gguf").unwrap();
    assert_eq!(big.fit.reason(big.size.unwrap()).as_deref(), Some("trop gros (6,9 Go) : trop lent pour une dictée"));
}

#[test]
fn the_six_gigabyte_limit_and_the_other_reasons() {
    let at = |name: &str, size: u64, dataless: bool| Found { path: root().join(name), size, dataless, split: false, whisper: false };
    assert_eq!(llama_fit(&at("x.gguf", MAX_CLEANUP_BYTES, false)), Fit::Fits, "6 Go pile : adapté");
    assert_eq!(llama_fit(&at("x.gguf", MAX_CLEANUP_BYTES + 1, false)), Fit::TooBig);
    assert_eq!(llama_fit(&at("gemma-4-e4b-big.gguf", MAX_CLEANUP_BYTES + 1, false)), Fit::TooBig, "trop gros, même essayé");
    assert_eq!(llama_fit(&at("big-Q4-00001-of-00002.gguf", 1, false)), Fit::Split);
    assert_eq!(llama_fit(&at("gemma-4-E4B-it-Q4_0.gguf", 1, true)), Fit::NotDownloaded);
    assert!(!Fit::Split.launchable() && !Fit::NotDownloaded.launchable() && Fit::TooBig.launchable());
    assert_eq!(Fit::Split.reason(0).as_deref(), Some("modèle en plusieurs fichiers, non pris en charge"));
    assert_eq!(Fit::NotDownloaded.reason(0).as_deref(), Some("pas encore téléchargé (iCloud ou OneDrive)"));
    // Whisper : tous adaptés, sans seuil ; large-v3-turbo essayé.
    let w = |name: &str, size: u64| Found { path: root().join(name), size, dataless: false, split: false, whisper: true };
    assert_eq!(whisper_fit(&w("ggml-large-v3-turbo-q5_0.bin", 574_000_000)), Fit::Tried);
    assert_eq!(whisper_fit(&w("ggml-large-v3.bin", 3_100_000_000)), Fit::Fits);
    assert_eq!(whisper_fit(&w("ggml-base.bin", 147_000_000)), Fit::Fits);
}

#[test]
fn not_adapted_models_of_the_chosen_folder_stay_visible_in_the_selector() {
    let folder = root().join("divers");
    let reader = FakeReader::default()
        .with(folder.clone(), vec![cloud("Qwen3.5-4B-Q4_K_M.gguf", 2_700_000_000), file("big-Q4_K_M-00001-of-00003.gguf", 5_000_000_000)]);
    let (lib, _) = library(reader, &s(folder));
    let fits: Vec<Fit> = lib.llama_choices().iter().map(|c| c.fit).collect();
    assert_eq!(fits, [Fit::Tried, Fit::Split, Fit::NotDownloaded]);
    assert_eq!(lib.llama_models().len(), 1, "ni l'un ni l'autre n'est lancé");
}

#[test]
fn the_lm_studio_folder_is_read_from_its_settings_then_guessed_and_only_proposed_if_it_exists() {
    let home = root().join("maison");
    let moved = root().join("disque").join("modeles-lms");
    let lms_default = home.join(".lmstudio").join("models");
    let settings = serde_json::json!({ "downloadsFolder": moved.to_string_lossy() }).to_string();
    let read_ok = |p: &Path| (p == home.join(".lmstudio").join("settings.json")).then(|| settings.clone());
    let nothing = |_: &Path| None;
    let dirs = |list: Vec<PathBuf>| move |p: &Path| list.iter().any(|d| d == p);
    // Le dossier réglé dans LM Studio d'abord, s'il existe.
    assert_eq!(lm_studio_folder(&home, false, read_ok, dirs(vec![moved.clone(), lms_default.clone()])), Some(moved.clone()));
    // Réglé mais absent (disque débranché) : l'emplacement par défaut.
    assert_eq!(lm_studio_folder(&home, false, read_ok, dirs(vec![lms_default.clone()])), Some(lms_default.clone()));
    // Réglages illisibles ou chemin relatif : ignorés.
    let broken = |_: &Path| Some("{".to_string());
    assert_eq!(lm_studio_folder(&home, false, broken, dirs(vec![lms_default.clone()])), Some(lms_default.clone()));
    let relative = |_: &Path| Some(serde_json::json!({ "downloadsFolder": "modeles" }).to_string());
    assert_eq!(lm_studio_folder(&home, false, relative, dirs(vec![PathBuf::from("modeles")])), None);
    // Linux : l'ancien emplacement, seulement sous Linux.
    let old = home.join(".cache").join("lm-studio").join("models");
    assert_eq!(lm_studio_folder(&home, true, nothing, dirs(vec![old.clone()])), Some(old.clone()));
    assert_eq!(lm_studio_folder(&home, false, nothing, dirs(vec![old])), None);
    // Pas de LM Studio : rien n'est proposé.
    assert_eq!(lm_studio_folder(&home, true, nothing, dirs(vec![])), None);
}

/// D7 : un GGUF de transcription (Parakeet, Canary, Qwen3-ASR…) n'est ni listé ni choisi d'office comme modèle de mise au propre.
#[test]
fn a_transcription_gguf_is_neither_listed_nor_automatic() {
    let folder = lms().join("nvidia").join("voix");
    let reader = FakeReader::default()
        .with(lms(), vec![dir("nvidia", &lms().join("nvidia"))])
        .with(lms().join("nvidia"), vec![dir("voix", &folder)])
        .with(
            folder,
            vec![
                file("parakeet-tdt-0.6b-v3-Q8_0.gguf", 700_000_000),
                file("Canary-1B-Q4_K_M.gguf", 600_000_000),
                file("qwen3-asr-0.6b-f16.gguf", 1_200_000_000),
                file("gemma-4-E2B-it-Q4_0.gguf", 3_000_000_000),
            ],
        );
    let (lib, _) = library(reader, &s(lms()));
    let listed = lib.llama_models();
    assert!(
        listed.iter().all(|p| !p.to_lowercase().contains("parakeet") && !p.to_lowercase().contains("canary") && !p.contains("asr")),
        "{listed:?}"
    );
    assert!(listed.iter().any(|p| p.contains("gemma-4-E2B")), "un vrai modèle de langue reste listé : {listed:?}");
    let first = listed.first().unwrap();
    assert!(!first.to_lowercase().contains("parakeet"), "le choix automatique ne tombe pas sur un modèle de transcription");
    for name in ["parakeet-tdt-0.6b-v3-Q8_0.gguf", "Canary-1B-Q4_K_M.gguf", "qwen3-asr-0.6b-f16.gguf", "LFM3-Audio-1.5B-Q8_0.gguf"] {
        assert!(!is_cleanup_gguf(name), "{name}");
    }
    assert!(is_cleanup_gguf("LFM3-2.6B-Q4_K_M.gguf"), "lfm3 seul est un modèle de langue");
}
