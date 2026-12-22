//! Interface commune des moteurs de transcription (`SpeechEngine`) : whisper.cpp et Deepgram aujourd'hui, d'autres ensuite.
//!
//! Le trait remplace le `match` de `Transcriber::transcribe`. Les capacités (`SpeechCaps`) sont ce que le pipeline, la carte de
//! réglages et le hors ligne strict liront au lieu de tester le nom du moteur (tâche 2 du chantier C10 : les autres endroits en dur).
//! Un moteur ne lit que **ses** réglages (`whisper_model_path`, `transcription_model`…) dans `SpeechRequest::settings`.

use crate::file_name;
use crate::http::{Http, HttpRequest, Method, ServiceError};
use crate::runtime::{KeyKind, Secrets};
use crate::services::deepgram;
use crate::whisper::{wav_seconds, Whisper};
use scriibe_core::settings::{AppSettings, DictationLanguage, TranscriptionEngine};
pub use scriibe_core::speech::{Languages, ModelFormat, SpeechCaps, Vocabulary, DEEPGRAM_CAPS, WHISPER_CAPS};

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
    /// Arrête le moteur tout de suite (changement de moteur choisi). Un moteur sans processus n'a rien à arrêter.
    fn stop(&self) {}
}

/// Les capacités d'un moteur, sans l'instancier (voir `TranscriptionEngine::caps`).
pub fn caps_of(engine: TranscriptionEngine) -> SpeechCaps {
    engine.caps()
}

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
        let idle = settings.whisper_idle_minutes;
        self.whisper.set_idle_limit((idle > 0).then(|| std::time::Duration::from_secs(idle as u64 * 60)));
        self.whisper.warm_up(&self.model(settings), settings.language)
    }

    fn release_if_idle(&self) -> bool {
        self.whisper.release_if_idle()
    }

    fn stop(&self) {
        self.whisper.stop();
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

    /// Prépare la connexion (une requête `HEAD`) ; un échec n'est pas une erreur.
    fn warm_up(&self, _settings: &AppSettings) -> Result<(), ServiceError> {
        let mut request = HttpRequest::get("https://api.deepgram.com/v1/listen", std::time::Duration::from_secs(5));
        request.method = Method::Head;
        let _ = self.http.send(request);
        Ok(())
    }
}
