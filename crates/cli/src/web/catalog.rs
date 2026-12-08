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

pub const ITEMS: [Item; 14] = [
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
    Item { id: "whisper-small", label: "Modèle Whisper « small »", detail: "Plus précis, plus lent.", kind: "whisper", systems: ALL, engine: None },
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
