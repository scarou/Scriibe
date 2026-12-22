//! Capacités des moteurs de transcription, lisibles sans dépendre de `crates/engines` (hors ligne strict, réglages, pipeline, interface).
//! Le trait `SpeechEngine` et les moteurs sont dans `scriibe_engines::speech`, qui les reprend.

use crate::settings::TranscriptionEngine;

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

/// Comment un moteur reçoit la liste « Mes mots ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vocabulary {
    /// Champ `prompt` (Whisper) : le texte « déjà dit » que le décodeur continue.
    Prompt,
    /// Termes clés de la requête (Deepgram).
    Keyterms,
    /// Contexte de reconnaissance fourni au moteur (Apple).
    Contextual,
    /// Le moteur ignore la liste.
    None,
}

/// Ce qu'un moteur sait faire de la langue de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Languages {
    /// « Plusieurs langues » possible (le moteur devine) ou langue imposée.
    AutoOrFixed,
    /// Une langue précise est obligatoire (« Plusieurs langues » n'est pas offert).
    FixedOnly,
}

/// Le format du modèle que le moteur charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFormat {
    /// `ggml-*.bin` (whisper.cpp).
    Ggml,
    /// GGUF.
    Gguf,
    /// Pas de fichier modèle choisi par l'utilisateur (service en ligne, moteur du système).
    None,
}

/// Les capacités d'un moteur de transcription.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechCaps {
    pub vocabulary: Vocabulary,
    /// Le moteur boucle ou n'invente que des chiffres sur une prise courte : la reprise en plein contexte lui est propre (Whisper). Le
    /// filtre de phrases connues, lui, vaut pour **tous** les moteurs (D5, `docs/ECARTS.md`) et ne passe plus par cette capacité.
    pub hallucination_guard: bool,
    pub languages: Languages,
    /// Le texte rendu est assez ponctué pour que « Sauter si déjà propre » s'y fie (sinon la mise au propre le fait). Comportement de
    /// Scribe : vrai pour Whisper seulement, Deepgram compris faux alors qu'il ponctue (`punctuate=true`) ; la tâche 2 y branche
    /// `AppSettings::skip_applies`, sans changer ce comportement.
    pub punctuation: bool,
    /// Vrai : la voix ne quitte pas l'ordinateur.
    pub local: bool,
    pub model: ModelFormat,
    pub lifecycle: Lifecycle,
}

impl TranscriptionEngine {
    /// Les capacités du moteur, sans l'instancier : ce que le pipeline, le hors ligne strict et la carte lisent au lieu du nom du moteur.
    pub fn caps(self) -> SpeechCaps {
        match self {
            TranscriptionEngine::Whisper => WHISPER_CAPS,
            TranscriptionEngine::Deepgram => DEEPGRAM_CAPS,
        }
    }
}

pub const WHISPER_CAPS: SpeechCaps = SpeechCaps {
    vocabulary: Vocabulary::Prompt,
    hallucination_guard: true,
    languages: Languages::AutoOrFixed,
    punctuation: true,
    local: true,
    model: ModelFormat::Ggml,
    lifecycle: Lifecycle::Server,
};

pub const DEEPGRAM_CAPS: SpeechCaps = SpeechCaps {
    vocabulary: Vocabulary::Keyterms,
    hallucination_guard: false,
    languages: Languages::AutoOrFixed,
    punctuation: false,
    local: false,
    model: ModelFormat::None,
    lifecycle: Lifecycle::Server,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offline;
    use crate::settings::AppSettings;

    /// Le hors ligne strict refuse un moteur qui sort de l'ordinateur d'après la capacité `local` : Deepgram refusé, Whisper non.
    #[test]
    fn strict_offline_refuses_an_engine_that_is_not_local() {
        for engine in [TranscriptionEngine::Whisper, TranscriptionEngine::Deepgram] {
            let settings = AppSettings { strict_offline: true, transcription_engine: engine, ..AppSettings::default() };
            assert_eq!(offline::transcription_refusal(&settings).is_some(), !engine.caps().local, "{engine:?}");
            let open = AppSettings { strict_offline: false, ..settings };
            assert_eq!(offline::transcription_refusal(&open), None);
        }
        let deepgram = AppSettings { strict_offline: true, transcription_engine: TranscriptionEngine::Deepgram, ..AppSettings::default() };
        assert_eq!(offline::transcription_refusal(&deepgram), Some(offline::DEEPGRAM));
    }

    #[test]
    fn the_names_of_an_engine_follow_its_setting() {
        assert_eq!((TranscriptionEngine::Whisper.id(), TranscriptionEngine::Whisper.display_name()), ("whisper", "Whisper"));
        assert_eq!((TranscriptionEngine::Deepgram.id(), TranscriptionEngine::Deepgram.display_name()), ("deepgram", "Deepgram"));
        assert_eq!(TranscriptionEngine::Whisper.label(), "Whisper (sur cet ordinateur)");
        assert_eq!(TranscriptionEngine::Deepgram.label(), "Deepgram (cloud)");
    }

    /// Lecture tolérante de `transcriptionEngine` (`docs/ECARTS.md`) : absente → défaut de Scribe ; inconnue → Whisper, jamais Deepgram.
    #[test]
    fn transcription_engine_is_read_tolerantly() {
        let read = |json: &str| AppSettings::from_json(json).unwrap().transcription_engine;
        assert_eq!(read("{}"), TranscriptionEngine::Deepgram, "clé absente : le défaut de Scribe");
        assert_eq!(read(r#"{"transcriptionEngine": null}"#), TranscriptionEngine::Deepgram);
        assert_eq!(read(r#"{"transcriptionEngine": "whisper"}"#), TranscriptionEngine::Whisper);
        assert_eq!(read(r#"{"transcriptionEngine": "deepgram"}"#), TranscriptionEngine::Deepgram);
        for unknown in [r#""appleSpeech""#, r#""parakeet""#, "42", "[]"] {
            assert_eq!(read(&format!(r#"{{"transcriptionEngine": {unknown}}}"#)), TranscriptionEngine::Whisper, "{unknown}");
        }
    }
}
