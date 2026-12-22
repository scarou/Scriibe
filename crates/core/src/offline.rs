//! Hors ligne strict (chantier menu et hors ligne, D4 à D6) : ce qui est refusé quand le réglage `strictOffline` est coché.
//!
//! Propre à Scriibe : Scribe n'a pas cette option (`docs/ECARTS.md`). Règle : **aucune requête ne part** vers Deepgram, vers OpenRouter,
//! ni vers LM Studio ou Ollama réglés sur une adresse qui n'est pas cet ordinateur (`127.0.0.1`, `localhost`, `[::1]`, lecture stricte de
//! [`crate::rewrite::is_loopback_address`]) ; la dictée est **refusée** avec un message qui dit de passer en local, sans repli sur un
//! autre moteur ni texte collé sans mise au propre. Les moteurs sur cet ordinateur (Whisper, llama.cpp, LM Studio et Ollama en boucle
//! locale) ne sont pas touchés. Réglage décoché : rien ne change.
//!
//! Ces fonctions ne font aucun accès au système : les moteurs (`scriibe_engines::services`), le chef d'orchestre
//! (`scriibe_pipeline::controller`) et la garde du réseau (`scriibe_engines::http::OfflineGuard`) les appellent chacun de leur côté, pour
//! qu'un oubli à un endroit ne laisse pas partir une requête.

use crate::rewrite::is_loopback_address;
use crate::settings::{AppSettings, CleanupEngine};

/// Deepgram choisi pour la transcription, ou « Tester la clé » Deepgram (D4, D5).
pub const DEEPGRAM: &str =
    "Hors ligne strict : Deepgram est un service en ligne. Choisis Whisper (sur cet ordinateur) dans {page:engines}, ou décoche « Hors ligne strict ».";

/// OpenRouter choisi pour la mise au propre ou la traduction, ou « Tester la clé » OpenRouter (D4, D5).
pub const OPENROUTER: &str = "Hors ligne strict : OpenRouter est un service en ligne. Choisis un moteur de mise au propre sur cet ordinateur (llama.cpp, LM Studio ou Ollama) dans {page:engines}, ou décoche « Hors ligne strict ».";

/// LM Studio réglé sur une adresse qui n'est pas cet ordinateur (D6).
pub const LM_STUDIO_ADDRESS: &str = "Hors ligne strict : l'adresse de LM Studio n'est pas sur cet ordinateur. Mets 127.0.0.1 ou localhost dans {page:engines}, ou décoche « Hors ligne strict ».";

/// Ollama réglé sur une adresse qui n'est pas cet ordinateur (D6).
pub const OLLAMA_ADDRESS: &str = "Hors ligne strict : l'adresse d'Ollama n'est pas sur cet ordinateur. Mets 127.0.0.1 ou localhost dans {page:engines}, ou décoche « Hors ligne strict ».";

/// Unsloth Desktop réglé sur une adresse qui n'est pas cet ordinateur : refusé **toujours** (hors ligne strict ou non), car la clé ne
/// part jamais ailleurs.
pub const UNSLOTH_ADDRESS: &str = "L'adresse d'Unsloth Desktop doit être celle de cet ordinateur (127.0.0.1 ou localhost) : la clé n'est jamais envoyée ailleurs. Corrige-la dans {page:engines}.";

/// Télécharger un programme de moteur (Installer, Réinstaller, Mettre en service une version absente) : refusé en hors ligne strict.
pub const ENGINE_DOWNLOAD: &str =
    "Hors ligne strict : télécharger un moteur va sur Internet. Décoche « Hors ligne strict » ({page:engines}) pour le faire.";

/// Une connexion qui sort de l'ordinateur, attrapée au dernier rempart (garde du réseau) : aucun chemin connu n'y mène.
pub const CONNECTION: &str =
    "Hors ligne strict : cette connexion sort de l'ordinateur, elle est refusée. Décoche « Hors ligne strict » pour la permettre.";

/// Télécharger un modèle (recommandé ou choisi sur Hugging Face) : refusé en hors ligne strict, sur clic comme tout le reste (C2, R2).
pub const MODEL_DOWNLOAD: &str = "Hors ligne strict : télécharger un modèle va sur Internet (Hugging Face). Décoche « Hors ligne strict » ({page:engines}) le temps de l'installer, puis recoche-la.";

/// Chercher sur Hugging Face (liste des dépôts, liste des fichiers d'un dépôt) : refusé en hors ligne strict.
pub const HUB_SEARCH: &str = "Hors ligne strict : chercher sur Hugging Face va sur Internet. Décoche « Hors ligne strict » ({page:engines}) le temps de chercher et d'installer, puis recoche-la.";

/// Chercher ou installer une mise à jour de Scriibe (liste des versions, vérifier, réinstaller, télécharger) : refusé en hors ligne strict.
pub const SCRIIBE_UPDATE: &str = "Hors ligne strict : chercher ou installer une mise à jour de Scriibe va sur Internet. Décoche « Hors ligne strict » ({page:engines}) le temps de la mise à jour, puis recoche-la.";

/// Faire télécharger et charger un modèle par Unsloth Desktop : refusé en hors ligne strict, même pour un modèle déjà téléchargé (Unsloth
/// peut consulter Hugging Face au chargement, Scriibe ne peut pas le garantir). Utilisé par le catalogue Unsloth (tâche suivante).
pub const UNSLOTH_LOAD: &str = "Hors ligne strict : Unsloth Desktop peut aller chercher le modèle sur Internet. Charge-le dans Unsloth Desktop, ou décoche « Hors ligne strict » ({page:engines}) le temps de l'installer.";

/// Ce qui sort de l'ordinateur sur un geste de l'utilisateur (le reste est refusé par les fonctions de ce fichier, moteur par moteur).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outgoing {
    ModelDownload,
    HubSearch,
    ScriibeUpdate,
    UnslothLoad,
}

/// Le message de refus d'un envoi hors de l'ordinateur, ou rien si l'option est décochée. Appelé **à la route** (réponse 403 avant tout
/// travail) **et** à l'entrée des fonctions réseau (second rempart, voir [`set_strict`]).
pub fn outgoing_refusal(strict: bool, what: Outgoing) -> Option<&'static str> {
    strict.then_some(match what {
        Outgoing::ModelDownload => MODEL_DOWNLOAD,
        Outgoing::HubSearch => HUB_SEARCH,
        Outgoing::ScriibeUpdate => SCRIIBE_UPDATE,
        Outgoing::UnslothLoad => UNSLOTH_LOAD,
    })
}

static STRICT_NOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// L'état de l'option, tel que le serveur local le tient à jour (à chaque requête de la page et à chaque enregistrement des réglages).
/// Les fonctions qui parlent à Internet sans passer par les réglages (téléchargements, mise à jour de Scriibe) le relisent à l'instant
/// de se connecter et à chaque morceau reçu : cocher la case arrête donc un téléchargement en cours.
pub fn set_strict(strict: bool) {
    STRICT_NOW.store(strict, std::sync::atomic::Ordering::SeqCst);
}

/// Comme [`outgoing_refusal`], d'après l'état tenu par [`set_strict`] (second rempart des fonctions réseau).
pub fn network_refusal(what: Outgoing) -> Option<&'static str> {
    outgoing_refusal(STRICT_NOW.load(std::sync::atomic::Ordering::SeqCst), what)
}

/// La transcription demandée par ces réglages sort-elle de l'ordinateur ? `Some(message)` : refusée, rien n'est envoyé.
pub fn transcription_refusal(settings: &AppSettings) -> Option<&'static str> {
    (settings.strict_offline && !settings.transcription_engine.caps().local).then_some(DEEPGRAM)
}

/// Le moteur de mise au propre choisi sort-il de l'ordinateur ? Indépendant du mode : c'est l'adresse du moteur qui compte (le mode
/// Littéral n'appelle pas le moteur, mais la traduction, elle, l'appelle même en Littéral).
pub fn cleanup_refusal(settings: &AppSettings) -> Option<&'static str> {
    if !settings.strict_offline {
        return None;
    }
    engine_refusal(settings, settings.cleanup_engine)
}

/// Comme [`cleanup_refusal`] pour un moteur donné (liste des modèles d'un serveur local, essais), avec les adresses de ces réglages.
pub fn engine_refusal(settings: &AppSettings, engine: CleanupEngine) -> Option<&'static str> {
    // Unsloth : l'adresse de cet ordinateur est obligatoire même hors du hors ligne strict (la clé ne part jamais ailleurs).
    if engine == CleanupEngine::Unsloth {
        return (!is_loopback_address(&settings.unsloth_url)).then_some(UNSLOTH_ADDRESS);
    }
    if !settings.strict_offline {
        return None;
    }
    match engine {
        CleanupEngine::OpenRouter => Some(OPENROUTER),
        CleanupEngine::LmStudio => (!is_loopback_address(&settings.lm_studio_url)).then_some(LM_STUDIO_ADDRESS),
        CleanupEngine::Ollama => (!is_loopback_address(&settings.ollama_url)).then_some(OLLAMA_ADDRESS),
        CleanupEngine::LlamaCpp | CleanupEngine::Unsloth | CleanupEngine::None => None,
    }
}

/// Une dictée avec ces réglages est-elle refusée ? Transcription d'abord, puis le moteur de mise au propre **s'il sera appelé** : modèle
/// de mise au propre en marche, ou traduction (`translating`, qui appelle le moteur même en mode Littéral).
pub fn dictation_refusal(settings: &AppSettings, translating: bool) -> Option<&'static str> {
    transcription_refusal(settings).or_else(|| {
        let engine_called = settings.uses_cleanup_model() || (translating && settings.has_cleanup_engine());
        if engine_called {
            cleanup_refusal(settings)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::TranscriptionEngine;

    fn strict() -> AppSettings {
        // Le moteur de transcription par défaut est Deepgram (comme Scribe) : ces tests partent de Whisper, sur cet ordinateur.
        AppSettings { strict_offline: true, transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() }
    }

    #[test]
    fn unchecked_option_refuses_nothing() {
        let s = AppSettings {
            transcription_engine: TranscriptionEngine::Deepgram,
            cleanup_engine: CleanupEngine::OpenRouter,
            lm_studio_url: "http://192.168.1.20:1234".into(),
            ..AppSettings::default()
        };
        assert!(!s.strict_offline);
        assert_eq!(transcription_refusal(&s), None);
        assert_eq!(cleanup_refusal(&s), None);
        assert_eq!(dictation_refusal(&s, true), None);
        for engine in CleanupEngine::ALL {
            assert_eq!(engine_refusal(&s, engine), None);
        }
    }

    #[test]
    fn deepgram_and_openrouter_are_refused() {
        let mut s = strict();
        s.transcription_engine = TranscriptionEngine::Deepgram;
        assert_eq!(transcription_refusal(&s), Some(DEEPGRAM));
        s.transcription_engine = TranscriptionEngine::Whisper;
        assert_eq!(transcription_refusal(&s), None);
        s.cleanup_engine = CleanupEngine::OpenRouter;
        assert_eq!(cleanup_refusal(&s), Some(OPENROUTER));
    }

    #[test]
    fn a_local_server_is_allowed_and_a_remote_address_is_refused() {
        for url in ["http://127.0.0.1:1234", "http://localhost:1234", "http://[::1]:1234", "http://localhost", "https://127.0.0.1:8443/"] {
            let mut s = strict();
            s.lm_studio_url = url.into();
            s.ollama_url = url.into();
            assert_eq!(engine_refusal(&s, CleanupEngine::LmStudio), None, "{url}");
            assert_eq!(engine_refusal(&s, CleanupEngine::Ollama), None, "{url}");
        }
        for url in [
            "http://192.168.1.20:1234",
            "http://exemple.org:1234",
            "http://127.0.0.1.exemple.org:1234",
            "http://127.0.0.2:1234",
            "http://localhost@exemple.org:1234",
            "http://[0:0:0:0:0:0:0:1]:1234",
            "127.0.0.1:1234",
            "",
        ] {
            let mut s = strict();
            s.lm_studio_url = url.into();
            s.ollama_url = url.into();
            assert_eq!(engine_refusal(&s, CleanupEngine::LmStudio), Some(LM_STUDIO_ADDRESS), "{url}");
            assert_eq!(engine_refusal(&s, CleanupEngine::Ollama), Some(OLLAMA_ADDRESS), "{url}");
        }
    }

    #[test]
    fn unsloth_needs_this_computer_s_address_even_without_strict_offline() {
        for strict_offline in [true, false] {
            for url in ["http://localhost:8888", "http://127.0.0.1:8888", "http://[::1]:8888"] {
                let s = AppSettings { strict_offline, unsloth_url: url.into(), ..AppSettings::default() };
                assert_eq!(engine_refusal(&s, CleanupEngine::Unsloth), None, "{url}");
            }
            for url in ["http://192.168.1.20:8888", "http://exemple.org:8888", "http://localhost@exemple.org:8888", "localhost:8888", ""] {
                let s = AppSettings { strict_offline, unsloth_url: url.into(), ..AppSettings::default() };
                assert_eq!(engine_refusal(&s, CleanupEngine::Unsloth), Some(UNSLOTH_ADDRESS), "{url} (strict : {strict_offline})");
            }
        }
        assert_eq!(AppSettings::default().unsloth_url, "http://localhost:8888", "l'adresse par défaut est celle de cet ordinateur");
    }

    #[test]
    fn llama_cpp_and_no_engine_are_never_refused() {
        let s = strict();
        assert_eq!(engine_refusal(&s, CleanupEngine::LlamaCpp), None);
        assert_eq!(engine_refusal(&s, CleanupEngine::None), None);
    }

    #[test]
    fn the_cleanup_engine_counts_only_when_it_will_be_called() {
        let mut s = strict();
        s.cleanup_engine = CleanupEngine::OpenRouter;
        s.cleanup_enabled = true;
        s.rewrite_mode = crate::modes::RewriteMode::Literal;
        assert_eq!(dictation_refusal(&s, false), None, "Littéral : le moteur n'est pas appelé");
        assert_eq!(dictation_refusal(&s, true), Some(OPENROUTER), "la traduction l'appelle même en Littéral");
        s.rewrite_mode = crate::modes::RewriteMode::Simple;
        assert_eq!(dictation_refusal(&s, false), Some(OPENROUTER));
        s.cleanup_engine = CleanupEngine::None;
        assert_eq!(dictation_refusal(&s, true), None, "sans moteur, rien n'est appelé");
    }

    #[test]
    fn outgoing_gestures_are_refused_only_in_strict_offline_and_name_the_checkbox() {
        for what in [Outgoing::ModelDownload, Outgoing::HubSearch, Outgoing::ScriibeUpdate, Outgoing::UnslothLoad] {
            assert_eq!(outgoing_refusal(false, what), None);
            let message = outgoing_refusal(true, what).expect("refusé");
            assert!(message.contains("Hors ligne strict") && message.contains("{page:engines}"), "{message}");
            assert!(message.contains("décoche") || message.contains("Décoche"), "{message}");
        }
        assert!(outgoing_refusal(true, Outgoing::ModelDownload).unwrap().contains("recoche"));
        assert!(outgoing_refusal(true, Outgoing::UnslothLoad).unwrap().contains("Unsloth Desktop"));
    }

    #[test]
    fn advanced_engines_are_the_apps_installed_apart() {
        let advanced: Vec<_> = CleanupEngine::ALL.into_iter().filter(|e| e.is_advanced()).collect();
        assert_eq!(advanced, [CleanupEngine::LmStudio, CleanupEngine::Unsloth, CleanupEngine::Ollama]);
        for e in [CleanupEngine::LlamaCpp, CleanupEngine::OpenRouter, CleanupEngine::None] {
            assert!(!e.is_advanced(), "{e:?}");
        }
    }

    #[test]
    fn transcription_is_refused_before_the_cleanup_engine() {
        let mut s = strict();
        s.transcription_engine = TranscriptionEngine::Deepgram;
        s.cleanup_engine = CleanupEngine::OpenRouter;
        s.cleanup_enabled = true;
        assert_eq!(dictation_refusal(&s, false), Some(DEEPGRAM));
    }
}
