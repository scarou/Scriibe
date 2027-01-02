//! Ce que l'onglet Installation propose d'office : les programmes des moteurs, **par système**, et quelques modèles recommandés (les
//! autres se choisissent sur Hugging Face, voir `hub`).
//!
//! **Ajouter un programme = ajouter une entrée** au tableau `ITEMS` : son identifiant, ses textes (à traduire dans
//! `langues/*/interface.json`), ses systèmes et le moteur et la variante du manifeste signé qu'il installe. Rien d'autre à toucher :
//! la page, le filtrage par système et la résolution du téléchargement lisent ce tableau.
//!
//! *Pourquoi un tableau Rust et non un fichier JSON* : chaque programme est lié au manifeste signé des moteurs (adresse, SHA-256,
//! dossier versionné) ; un JSON séparé ajouterait un format à lire et à valider sans rien simplifier, et le « hors ligne strict »
//! interdit une liste chargée en ligne. Ici, une faute de frappe dans un système ou un champ manquant ne compile pas.

/// Un système sur lequel Scriibe tourne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Mac,
    Windows,
    Linux,
}

impl System {
    /// Le système de cet exécutable (un autre Unix compte comme Linux : mêmes programmes à compiler soi-même).
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            System::Mac
        } else if cfg!(windows) {
            System::Windows
        } else {
            System::Linux
        }
    }
}

const MAC: &[System] = &[System::Mac];
const WINDOWS: &[System] = &[System::Windows];
const LINUX: &[System] = &[System::Linux];
/// Un modèle : le même fichier sert sur les trois systèmes.
const ALL: &[System] = &[System::Mac, System::Windows, System::Linux];

pub struct Item {
    pub id: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
    /// « program », « whisper » (modèle de transcription) ou « llama » (modèle de mise au propre).
    pub kind: &'static str,
    /// Les systèmes qui voient cette entrée.
    pub systems: &'static [System],
    /// Pour un programme : le moteur et la variante du manifeste signé qu'il installe (zip de la Release de Scriibe, taille et SHA-256
    /// vérifiés avant toute décompression). Rien pour un modèle.
    pub engine: Option<(&'static str, &'static str)>,
}

pub const ITEMS: [Item; 15] = [
    // --- Programmes du Mac (puce Apple, Metal) ---
    Item {
        id: "whisper-server-mac",
        label: "whisper-server (Mac)",
        detail: "Le programme de transcription (whisper.cpp), compilé pour Mac à puce Apple par la CI de Scriibe (carte graphique Metal intégrée au programme) et vérifié par le manifeste signé.",
        kind: "program",
        systems: MAC,
        engine: Some(("whisper", "metal")),
    },
    Item {
        id: "llama-server-mac",
        label: "llama-server (Mac, Metal)",
        detail: "Le programme de mise au propre (llama.cpp), version Metal pour Mac à puce Apple (fichier officiel de llama.cpp, remballé en zip par la CI de Scriibe) et vérifié par le manifeste signé.",
        kind: "program",
        systems: MAC,
        engine: Some(("llama", "metal")),
    },
    // --- Programmes de Windows (processeur, puis cartes graphiques) ---
    Item {
        id: "whisper-server",
        label: "whisper-server",
        detail: "Le programme de transcription (whisper.cpp), avec ses DLL.",
        kind: "program",
        systems: WINDOWS,
        engine: Some(("whisper", "cpu")),
    },
    Item {
        id: "whisper-cuda",
        label: "whisper-server (carte NVIDIA, CUDA — bêta)",
        detail: "Bêta, pour une carte NVIDIA : la transcription tourne sur la carte graphique (3,5 s de dictée en 1,7 s chez un testeur, contre 7 à 13 s sur le processeur). Téléchargement de ≈ 735 Mo, ≈ 1,3 Go sur le disque. Remplace la version processeur ; pour revenir en arrière, retélécharger la version processeur.",
        kind: "program",
        systems: WINDOWS,
        engine: Some(("whisper", "cuda")),
    },
    Item {
        id: "llama-server",
        label: "llama-server (processeur)",
        detail: "Le programme de mise au propre (llama.cpp), version processeur.",
        kind: "program",
        systems: WINDOWS,
        engine: Some(("llama", "cpu")),
    },
    Item {
        id: "llama-vulkan",
        label: "llama-server (carte graphique Vulkan)",
        detail: "Remplace la version processeur : la mise au propre tourne sur la carte graphique (à comparer aux temps du processeur). Pour revenir en arrière, retélécharger la version processeur.",
        kind: "program",
        systems: WINDOWS,
        engine: Some(("llama", "vulkan")),
    },
    // --- Programmes de Linux (x86-64, processeur) ---
    Item {
        id: "whisper-server-linux",
        label: "whisper-server (Linux)",
        detail: "Le programme de transcription (whisper.cpp), compilé pour Linux x86-64 par la CI de Scriibe (un seul fichier, processeur avec AVX2) et vérifié par le manifeste signé.",
        kind: "program",
        systems: LINUX,
        engine: Some(("whisper", "cpu")),
    },
    Item {
        id: "llama-server-linux",
        label: "llama-server (Linux, processeur)",
        detail: "Le programme de mise au propre (llama.cpp), version processeur pour Linux x86-64 (fichier officiel de llama.cpp, remballé en zip par la CI de Scriibe) et vérifié par le manifeste signé.",
        kind: "program",
        systems: LINUX,
        engine: Some(("llama", "cpu")),
    },
    // --- Modèles (tous les systèmes) ---
    Item {
        id: "whisper-base",
        label: "Modèle Whisper « base »",
        detail: "Le plus rapide ; quelques erreurs sur les mots courts.",
        kind: "whisper",
        systems: ALL,
        engine: None,
    },
    Item {
        id: "whisper-small-q8",
        label: "Modèle Whisper « small » (quantifié q8_0) — conseillé sans carte graphique",
        detail: "Moitié moins d'erreurs que « base » sur le processeur seul, pour 264 Mo : environ 9 s de transcription pour une dictée de 10 à 25 s (mesuré sur un portable à 4 cœurs sans carte graphique).",
        kind: "whisper",
        systems: ALL,
        engine: None,
    },
    Item {
        id: "whisper-small",
        label: "Modèle Whisper « small »",
        detail: "Plus précis, plus lent.",
        kind: "whisper",
        systems: ALL,
        engine: None,
    },
    Item {
        id: "whisper-turbo",
        label: "Modèle Whisper « large-v3-turbo » (quantifié) — recommandé",
        detail: "Le plus précis ; pour une machine puissante (carte graphique, 12 Go de mémoire ou plus). Plus lourd et plus lent sur le processeur seul.",
        kind: "whisper",
        systems: ALL,
        engine: None,
    },
    Item {
        id: "gemma-4-e4b",
        label: "Modèle de mise au propre « Gemma 4 E4B » (français-anglais) — recommandé",
        detail: "Essayé avec Scriibe : la famille Gemma 4 E4B met au propre une dictée en 0,5 s environ sur un Mac à 32 Go (banc de mise au propre). Cette version (LaToucheCarre, ≈ 3,4 Go) est réglée pour le français et l'anglais. Tu as déjà LM Studio ? Choisis plutôt son dossier dans « Dossier des modèles » : rien n'est copié.",
        kind: "llama",
        systems: ALL,
        engine: None,
    },
    Item {
        id: "qwen-1.5b",
        label: "Modèle de mise au propre « Qwen 2.5 1,5 B »",
        detail: "Petit modèle d'instructions (licence Apache 2.0), ≈ 1 Go.",
        kind: "llama",
        systems: ALL,
        engine: None,
    },
    Item {
        id: "qwen-3b",
        label: "Modèle de mise au propre « Qwen 2.5 3 B »",
        detail: "Deux fois plus gros, meilleur, plus lent.",
        kind: "llama",
        systems: ALL,
        engine: None,
    },
];

/// D'où vient un modèle du catalogue sur Hugging Face, et ce qu'on en a **vérifié** une fois (P9, premier contact) : la révision (le
/// commit) du dépôt, la taille et le SHA-256 du fichier (`lfs.oid` de l'API, lecture seule). Avec ces trois valeurs, le téléchargement
/// vise la révision, pas « main », et `downloads::fetch` compare la somme à la réception ; un fichier qui ne correspond pas est supprimé.
/// Les trois valeurs sont lues par `tools/hf_sums.py` (qui imprime ces lignes) : jamais écrites à la main ni copiées d'ailleurs.
/// Tant qu'une valeur manque (`None`), le modèle se télécharge comme avant (page Installation, taille lue en direct) mais **l'accueil
/// refuse de l'installer** : « Tout installer » ne lance que des fichiers vérifiés.
pub struct ModelSource {
    pub id: &'static str,
    pub repo: &'static str,
    pub file: &'static str,
    /// Commit du dépôt (40 caractères hexadécimaux).
    pub revision: Option<&'static str>,
    /// SHA-256 du fichier (64 caractères hexadécimaux).
    pub sha256: Option<&'static str>,
    pub size: Option<u64>,
}

impl ModelSource {
    /// Révision, somme et taille toutes connues : le fichier est épinglé.
    pub fn pinned(&self) -> Option<(&'static str, [u8; 32], u64)> {
        Some((self.revision?, parse_sha256(self.sha256?)?, self.size?))
    }
}

/// Les sept modèles du catalogue (les mêmes que `ITEMS` de genre « whisper » et « llama »).
pub const MODEL_SOURCES: [ModelSource; 7] = [
    ModelSource {
        id: "whisper-base",
        repo: "ggerganov/whisper.cpp",
        file: "ggml-base.bin",
        revision: Some("5359861c739e955e79d9a303bcbc70fb988958b1"),
        sha256: Some("60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe"),
        size: Some(147951465),
    },
    ModelSource {
        id: "whisper-small-q8",
        repo: "ggerganov/whisper.cpp",
        file: "ggml-small-q8_0.bin",
        revision: Some("5359861c739e955e79d9a303bcbc70fb988958b1"),
        sha256: Some("49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f"),
        size: Some(264464607),
    },
    ModelSource {
        id: "whisper-small",
        repo: "ggerganov/whisper.cpp",
        file: "ggml-small.bin",
        revision: Some("5359861c739e955e79d9a303bcbc70fb988958b1"),
        sha256: Some("1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b"),
        size: Some(487601967),
    },
    ModelSource {
        id: "whisper-turbo",
        repo: "ggerganov/whisper.cpp",
        file: "ggml-large-v3-turbo-q5_0.bin",
        revision: Some("5359861c739e955e79d9a303bcbc70fb988958b1"),
        sha256: Some("394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2"),
        size: Some(574041195),
    },
    ModelSource {
        id: "gemma-4-e4b",
        repo: "LaToucheCarre/LaToucheCarre-Texte-XL-Gemma-4-E4B-QAT-UD-Q4_K_XL-FR-EN-GGUF",
        file: "latouchecarre-gemma-4-E4B-it-qat-UD-Q4_K_XL-fr-en.gguf",
        revision: Some("1446397c839c03a597fd70d9366e65a58ee48a92"),
        sha256: Some("5ceeccdcdd2d644706824f140548264de1d6d95fc875c47d0b235152890772ed"),
        size: Some(3436577312),
    },
    ModelSource {
        id: "qwen-1.5b",
        repo: "Qwen/Qwen2.5-1.5B-Instruct-GGUF",
        file: "qwen2.5-1.5b-instruct-q4_k_m.gguf",
        revision: Some("91cad51170dc346986eccefdc2dd33a9da36ead9"),
        sha256: Some("6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e"),
        size: Some(1117320736),
    },
    ModelSource {
        id: "qwen-3b",
        repo: "Qwen/Qwen2.5-3B-Instruct-GGUF",
        file: "qwen2.5-3b-instruct-q4_k_m.gguf",
        revision: Some("7dabda4d13d513e3e842b20f0d435c732f172cbe"),
        sha256: Some("626b4a6678b86442240e33df819e00132d3ba7dddfe1cdc4fbb18e0a9615c62d"),
        size: Some(2104932768),
    },
];

pub fn model_source(id: &str) -> Option<&'static ModelSource> {
    MODEL_SOURCES.iter().find(|m| m.id == id)
}

/// 64 caractères hexadécimaux → 32 octets.
pub fn parse_sha256(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// L'entrée d'un identifiant, s'il est au catalogue.
pub fn item(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|i| i.id == id)
}

/// Ce système voit-il cette entrée ? Un identifiant hors catalogue (fichier choisi sur Hugging Face, `hf:…`) vaut pour tous.
pub fn offered_on(id: &str, system: System) -> bool {
    item(id).is_none_or(|i| i.systems.contains(&system))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn programs_of(system: System) -> Vec<&'static str> {
        ITEMS.iter().filter(|i| i.kind == "program" && offered_on(i.id, system)).map(|i| i.id).collect()
    }

    /// Chaque système ne voit que ses programmes ; les trois sont vérifiés ici, quel que soit le système qui compile.
    #[test]
    fn each_system_sees_its_own_programs_only() {
        assert_eq!(programs_of(System::Mac), ["whisper-server-mac", "llama-server-mac"]);
        assert_eq!(programs_of(System::Windows), ["whisper-server", "whisper-cuda", "llama-server", "llama-vulkan"]);
        assert_eq!(programs_of(System::Linux), ["whisper-server-linux", "llama-server-linux"]);
        // Chaque système a au moins un programme de transcription et un de mise au propre, en version processeur ou Metal.
        for system in [System::Mac, System::Windows, System::Linux] {
            let engines: Vec<&str> = programs_of(system).iter().filter_map(|id| item(id)?.engine).map(|(e, _)| e).collect();
            assert!(engines.contains(&"whisper") && engines.contains(&"llama"), "{system:?}");
        }
    }

    /// Chaque modèle du catalogue a sa source, une seule ; ce qui est renseigné est bien formé (révision de 40 caractères, somme de 64).
    #[test]
    fn every_catalog_model_has_one_source_and_filled_values_are_well_formed() {
        let models: Vec<&str> = ITEMS.iter().filter(|i| i.kind != "program").map(|i| i.id).collect();
        let sources: Vec<&str> = MODEL_SOURCES.iter().map(|m| m.id).collect();
        assert_eq!(models, sources);
        for m in &MODEL_SOURCES {
            if let Some(revision) = m.revision {
                assert!(revision.len() == 40 && revision.chars().all(|c| c.is_ascii_hexdigit()), "{} : révision {revision}", m.id);
            }
            if let Some(sum) = m.sha256 {
                assert!(parse_sha256(sum).is_some(), "{} : somme {sum}", m.id);
            }
            let filled = [m.revision.is_some(), m.sha256.is_some(), m.size.is_some()];
            assert!(filled.iter().all(|f| *f) || filled.iter().all(|f| !*f), "{} : révision, somme et taille vont ensemble", m.id);
        }
    }

    /// Table remplie par `tools/hf_sums.py` (P9) : chaque modèle du catalogue a révision, somme et taille.
    #[test]
    fn every_catalog_model_is_pinned() {
        for m in &MODEL_SOURCES {
            assert!(m.pinned().is_some(), "{} : révision, somme et taille manquent", m.id);
        }
    }

    #[test]
    fn a_sum_is_read_from_hexadecimal() {
        assert_eq!(parse_sha256(&"ab".repeat(32)), Some([0xab; 32]));
        assert_eq!(parse_sha256("ab"), None);
        assert_eq!(parse_sha256(&"zz".repeat(32)), None);
    }

    #[test]
    fn models_are_seen_everywhere_and_programs_carry_their_engine() {
        for i in &ITEMS {
            if i.kind == "program" {
                assert!(i.engine.is_some(), "{} : programme sans moteur", i.id);
                assert_eq!(i.systems.len(), 1, "{} : un programme est compilé pour un seul système", i.id);
            } else {
                assert!(i.engine.is_none(), "{} : un modèle n'est pas un moteur", i.id);
                assert_eq!(i.systems, ALL, "{} : un modèle sert partout", i.id);
            }
        }
        assert!(offered_on("hf:Qwen/Qwen3-4B-GGUF/x.gguf", System::Linux), "hors catalogue : pour tous");
    }
}
