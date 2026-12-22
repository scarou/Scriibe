//! Interface commune des moteurs de transcription (`SpeechEngine`) : whisper.cpp et Deepgram aujourd'hui, d'autres ensuite.
//!
//! Le trait remplace le `match` de `Transcriber::transcribe`. Les capacités (`SpeechCaps`) sont ce que le pipeline, la carte de
//! réglages et le hors ligne strict liront au lieu de tester le nom du moteur (tâche 2 du chantier C10 : les autres endroits en dur).
//! Un moteur ne lit que **ses** réglages (`whisper_model_path`, `transcription_model`…) dans `SpeechRequest::settings`.

use crate::file_name;
use crate::http::{Http, ServiceError};
use crate::managed::Lifecycle;
use crate::runtime::{KeyKind, Secrets};
use crate::services::deepgram;
use crate::whisper::{wav_seconds, Whisper};
use scriibe_core::settings::{AppSettings, DictationLanguage, TranscriptionEngine};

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
    /// Le moteur invente des phrases sur le silence et sur les prises courtes : le filtre de phrases connues et la reprise des boucles
    /// lui sont propres (Whisper).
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

/// Une demande de transcription : l'enregistrement et ce qui l'accompagne, partout identique d'un moteur à l'autre.
pub struct SpeechRequest<'a> {
    /// WAV mono 16 kHz.
    pub wav: &'a [u8],
    pub language: DictationLanguage,
    /// La liste « Mes mots ».
    pub vocabulary: &'a [String],
    /// Les réglages en cours : chaque moteur y lit les siens.
    pub settings: &'a AppSettings,
}

impl SpeechRequest<'_> {
    /// Durée de l'enregistrement, si l'en-tête WAV est lisible.
    pub fn seconds(&self) -> Option<f64> {
        wav_seconds(self.wav)
    }
}

/// Ce qu'un moteur rend : le texte brut (déjà nettoyé de ce qui est propre au moteur) et qui l'a produit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechResult {
    pub text: String,
    /// Identifiant du moteur (`whisper`, `deepgram`), celui du réglage `transcriptionEngine`.
    pub engine: &'static str,
    /// Le modèle utilisé : nom du fichier (Whisper) ou nom du modèle du service (Deepgram).
    pub model: String,
}

/// Un moteur de transcription.
pub trait SpeechEngine {
    fn id(&self) -> &'static str;
    fn caps(&self) -> SpeechCaps;
    fn transcribe(&self, request: &SpeechRequest) -> Result<SpeechResult, ServiceError>;
    /// Prépare le moteur avant la dictée. Un moteur sans état n'a rien à faire.
    fn warm_up(&self, _settings: &AppSettings) -> Result<(), ServiceError> {
        Ok(())
    }
    /// Libère le moteur resté inutilisé trop longtemps ; vrai s'il s'est arrêté. Un moteur sans état rend faux.
    fn release_if_idle(&self) -> bool {
        false
    }
}

/// Les capacités d'un moteur, sans l'instancier (ce que lisent le hors ligne strict, la carte et le pipeline).
pub fn caps_of(engine: TranscriptionEngine) -> SpeechCaps {
    match engine {
        TranscriptionEngine::Whisper => WHISPER_CAPS,
        TranscriptionEngine::Deepgram => DEEPGRAM_CAPS,
    }
}

const WHISPER_CAPS: SpeechCaps = SpeechCaps {
    vocabulary: Vocabulary::Prompt,
    hallucination_guard: true,
    languages: Languages::AutoOrFixed,
    punctuation: true,
    local: true,
    model: ModelFormat::Ggml,
    lifecycle: Lifecycle::Server,
};

const DEEPGRAM_CAPS: SpeechCaps = SpeechCaps {
    vocabulary: Vocabulary::Keyterms,
    hallucination_guard: false,
    languages: Languages::AutoOrFixed,
    punctuation: false,
    local: false,
    model: ModelFormat::None,
    lifecycle: Lifecycle::Server,
};

/// whisper.cpp vu comme un moteur : le serveur de `Whisper` et la liste des modèles repérés (pour le choix par défaut).
pub struct WhisperSpeech<'a> {
    pub whisper: &'a Whisper,
    pub detected_models: &'a (dyn Fn() -> Vec<String> + Send + Sync),
}

impl WhisperSpeech<'_> {
    fn model(&self, settings: &AppSettings) -> String {
        self.whisper.resolved(&settings.whisper_model_path, &(self.detected_models)())
    }
}

impl SpeechEngine for WhisperSpeech<'_> {
    fn id(&self) -> &'static str {
        "whisper"
    }

    fn caps(&self) -> SpeechCaps {
        WHISPER_CAPS
    }

    fn transcribe(&self, request: &SpeechRequest) -> Result<SpeechResult, ServiceError> {
        let model = self.model(request.settings);
        let text =
            self.whisper.transcribe(request.wav, &model, request.language, request.vocabulary, request.settings.whisper_idle_minutes)?;
        Ok(SpeechResult { text, engine: self.id(), model: file_name(&model).to_string() })
    }

    fn warm_up(&self, settings: &AppSettings) -> Result<(), ServiceError> {
        self.whisper.warm_up(&self.model(settings), settings.language)
    }

    fn release_if_idle(&self) -> bool {
        self.whisper.release_if_idle()
    }
}

/// Deepgram vu comme un moteur : requête HTTPS, clé lue dans le trousseau à chaque dictée.
pub struct DeepgramSpeech<'a> {
    pub http: &'a dyn Http,
    pub secrets: &'a dyn Secrets,
}

impl SpeechEngine for DeepgramSpeech<'_> {
    fn id(&self) -> &'static str {
        "deepgram"
    }

    fn caps(&self) -> SpeechCaps {
        DEEPGRAM_CAPS
    }

    fn transcribe(&self, request: &SpeechRequest) -> Result<SpeechResult, ServiceError> {
        let key = self.secrets.get(KeyKind::Deepgram).ok_or_else(|| ServiceError::new("Clé Deepgram manquante — voir Profil"))?;
        let model = &request.settings.transcription_model;
        let text = deepgram::transcribe(self.http, request.wav, &key, model, request.language, request.vocabulary)?;
        Ok(SpeechResult { text, engine: self.id(), model: model.clone() })
    }
}
