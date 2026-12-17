//! Catalogue des modèles que Scriibe peut faire télécharger puis charger par Unsloth Desktop (chantier C2, tâche 3).
//!
//! **Liste fermée, livrée avec le code** : Scriibe ne demande à Unsloth que les couples (dépôt, variante) d'ici ; la route ne reçoit
//! qu'un **identifiant** de cette table, jamais un dépôt libre. Règles d'entrée : fichier de 6 Go au plus, dépôt de l'organisation
//! `unsloth` sur Hugging Face, famille déjà passée au banc de mise au propre, multilingue (fr, en, es). Une liste en ligne
//! contredirait le hors ligne strict et ouvrirait une source de plus : la liste change avec une version de Scriibe.

/// Un modèle proposé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogEntry {
    /// Identifiant Scriibe (celui que la page envoie).
    pub id: &'static str,
    /// Nom affiché.
    pub name: &'static str,
    /// Dépôt Hugging Face (toujours sous `unsloth/`) et variante de quantification, tels qu'Unsloth les demande.
    pub repo: &'static str,
    pub variant: &'static str,
    /// Fichier et taille en octets (relevés sur Hugging Face le 16/12/2026).
    pub file: &'static str,
    pub bytes: u64,
    /// Mémoire utilisée en service, en Go (≈).
    pub memory_gb: u8,
    /// Repère affiché (clé de texte de l'interface).
    pub hint: &'static str,
    /// Proposé dans la page ? Faux tant que le banc ne l'a pas validé (critère d'entrée du cadrage § 5.1).
    pub offered: bool,
}

/// La taille maximale d'un fichier du catalogue (règle « adapté »).
pub const MAX_BYTES: u64 = 6_000_000_000;

pub const CATALOG: [CatalogEntry; 3] = [
    CatalogEntry {
        id: "gemma-4-e4b-qat",
        name: "Gemma 4 E4B (QAT)",
        repo: "unsloth/gemma-4-E4B-it-qat-GGUF",
        variant: "UD-Q4_K_XL",
        file: "gemma-4-E4B-it-qat-UD-Q4_K_XL.gguf",
        bytes: 4_215_695_776,
        memory_gb: 6,
        hint: "recommandé : le meilleur au banc (titres cités, accords)",
        offered: true,
    },
    CatalogEntry {
        id: "gemma-4-e2b-qat",
        name: "Gemma 4 E2B (QAT)",
        repo: "unsloth/gemma-4-E2B-it-qat-GGUF",
        variant: "UD-Q4_K_XL",
        file: "gemma-4-E2B-it-qat-UD-Q4_K_XL.gguf",
        bytes: 2_620_370_976,
        memory_gb: 4,
        hint: "pour un ordinateur de 8 Go",
        offered: true,
    },
    CatalogEntry {
        id: "qwen3.5-2b",
        name: "Qwen3.5 2B",
        repo: "unsloth/Qwen3.5-2B-GGUF",
        variant: "Q4_K_M",
        file: "Qwen3.5-2B-Q4_K_M.gguf",
        bytes: 1_280_835_840,
        memory_gb: 3,
        hint: "le plus léger ; corrige moins (titres cités, accords)",
        offered: true,
    },
];

/// Un modèle **proposé** de la table, par son identifiant. Un identifiant inconnu, ou pas encore validé au banc : `None`.
pub fn find(id: &str) -> Option<&'static CatalogEntry> {
    CATALOG.iter().find(|e| e.offered && e.id == id)
}

/// Les modèles proposés dans la page.
pub fn offered() -> impl Iterator<Item = &'static CatalogEntry> {
    CATALOG.iter().filter(|e| e.offered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_respects_the_entry_rules() {
        let mut ids = std::collections::HashSet::new();
        for e in CATALOG {
            assert!(ids.insert(e.id), "identifiant en double : {}", e.id);
            assert!(e.repo.starts_with("unsloth/") && e.repo.matches('/').count() == 1, "{}", e.repo);
            assert!(e.bytes <= MAX_BYTES, "{} dépasse 6 Go", e.id);
            assert!(e.file.ends_with(".gguf") && !e.variant.is_empty());
            assert!(e.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'), "{}", e.id);
        }
    }

    #[test]
    fn only_validated_models_are_offered_and_an_unknown_id_is_refused() {
        assert_eq!(offered().map(|e| e.id).collect::<Vec<_>>(), ["gemma-4-e4b-qat", "gemma-4-e2b-qat", "qwen3.5-2b"]);
        for id in ["gemma-4-e4b-qat", "gemma-4-e2b-qat", "qwen3.5-2b"] {
            assert!(find(id).is_some(), "{id}");
        }
        // Un seul « recommandé » (cadrage § 5.1), et c'est le meilleur du banc.
        assert_eq!(offered().filter(|e| e.hint.starts_with("recommandé")).map(|e| e.id).collect::<Vec<_>>(), ["gemma-4-e4b-qat"]);
        for bad in ["", "unsloth/Qwen3.5-2B-GGUF", "../x", "inconnu"] {
            assert!(find(bad).is_none(), "{bad}");
        }
    }
}
