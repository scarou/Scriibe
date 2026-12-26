//! Réglages de l'application (port de `AppSettings` et des énumérations de `Models.swift`, Scribe).
//!
//! Le format du fichier est celui de Scribe : mêmes clés, mêmes valeurs. La lecture est tolérante : un réglage absent ou illisible
//! garde sa valeur par défaut, pour qu'un fichier ancien, abîmé ou écrit par une version future ne fasse jamais perdre les réglages.

use crate::modes::{self, CustomMode, Fidelity, Gender, ModeProfile, RewriteMode};
use crate::retention;
use crate::spoken_signs::ListBullet;
use crate::translation::TranslationLanguage;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::collections::BTreeMap;

fn menu_ids(custom_modes: &[CustomMode]) -> Vec<String> {
    RewriteMode::MENU_GROUPS
        .iter()
        .flat_map(|group| group.iter())
        .filter(|mode| **mode != RewriteMode::Playful)
        .map(|mode| mode.raw().to_string())
        .chain(custom_modes.iter().map(|m| m.id.clone()))
        .collect()
}

/// Lecture de `hiddenModes` : sans doublon, sans identifiant inconnu (mode supprimé), et jamais tous les modes (liste vidée : tout s'affiche).
fn clean_hidden_modes(raw: Vec<String>, custom_modes: &[CustomMode]) -> Vec<String> {
    let all = menu_ids(custom_modes);
    let mut kept: Vec<String> = Vec::new();
    for id in raw {
        if all.contains(&id) && !kept.contains(&id) {
            kept.push(id);
        }
    }
    if kept.len() >= all.len() {
        kept.clear();
    }
    kept
}

/// Touche à maintenir pour dicter. Les valeurs sont celles de Scribe (macOS), plus Ctrl droit pour Windows et Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Hotkey {
    #[default]
    #[serde(rename = "rightOption")]
    RightOption,
    #[serde(rename = "leftOption")]
    LeftOption,
    #[serde(rename = "rightCommand")]
    RightCommand,
    #[serde(rename = "fn")]
    Fn,
    /// Ctrl droit (Windows et Linux).
    #[serde(rename = "rightControl")]
    RightControl,
}

/// La langue de la dictée : le code d'un pack de langue livré (« fr », « en », « es »…) ou `multi` (plusieurs langues à la fois, celles que leur
/// pack met dans `multi`). Un code sans pack valide est refusé à la lecture, comme l'était une valeur inconnue de l'ancienne énumération ;
/// la valeur écrite dans `settings.json` ne change pas. `Copy` : le code vient du registre des packs ([`crate::packs`]), vivant toute la
/// durée du programme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DictationLanguage(&'static str);

impl Default for DictationLanguage {
    fn default() -> Self {
        Self::FR
    }
}

impl Serialize for DictationLanguage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0)
    }
}

impl<'de> Deserialize<'de> for DictationLanguage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::from_code(&text).ok_or_else(|| serde::de::Error::custom("langue de dictée inconnue"))
    }
}

impl DictationLanguage {
    pub const FR: Self = Self("fr");
    pub const EN: Self = Self("en");
    /// Espagnol (propre à Scriibe : Scribe n'a pas cette langue).
    pub const ES: Self = Self("es");
    pub const MULTI: Self = Self("multi");

    /// `multi` ou le code d'un pack valide ; `None` sinon.
    pub fn from_code(code: &str) -> Option<Self> {
        if code == Self::MULTI.0 {
            Some(Self::MULTI)
        } else {
            crate::packs::get(code).map(|l| Self(l.code))
        }
    }

    /// Valeur écrite dans les réglages et envoyée aux services (« fr », « en », « es », « multi »).
    pub fn raw(self) -> &'static str {
        self.0
    }

    pub fn is_multi(self) -> bool {
        self == Self::MULTI
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionEngine {
    #[default]
    Deepgram,
    Whisper,
}

impl TranscriptionEngine {
    /// Les moteurs de transcription connus, dans l'ordre où la page les liste.
    pub const ALL: [TranscriptionEngine; 2] = [Self::Whisper, Self::Deepgram];

    pub fn is_local(self) -> bool {
        self.caps().local
    }

    /// L'identifiant du moteur : la valeur du réglage `transcriptionEngine`, le nom du moteur géré et le mot du journal.
    pub fn id(self) -> &'static str {
        match self {
            Self::Deepgram => "deepgram",
            Self::Whisper => "whisper",
        }
    }

    /// Le nom du moteur dans les messages.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Deepgram => "Deepgram",
            Self::Whisper => "Whisper",
        }
    }

    /// Le nom du moteur avec où il tourne (`verifier`, `lancer`).
    pub fn label(self) -> &'static str {
        if self.caps().local {
            "Whisper (sur cet ordinateur)"
        } else {
            "Deepgram (cloud)"
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CleanupEngine {
    #[default]
    #[serde(rename = "openRouter")]
    OpenRouter,
    #[serde(rename = "lmStudio")]
    LmStudio,
    /// Unsloth Desktop : serveur local compatible OpenAI, avec une clé (propre à Scriibe, `docs/ECARTS.md`).
    #[serde(rename = "unsloth")]
    Unsloth,
    #[serde(rename = "llamaCpp")]
    LlamaCpp,
    #[serde(rename = "ollama")]
    Ollama,
    /// Aucun moteur : le texte est transcrit tel quel (mode Littéral), les modes et la traduction sont indisponibles.
    #[serde(rename = "none")]
    None,
}

impl CleanupEngine {
    pub const ALL: [CleanupEngine; 6] = [Self::OpenRouter, Self::LmStudio, Self::Unsloth, Self::LlamaCpp, Self::Ollama, Self::None];

    pub fn name(self) -> &'static str {
        match self {
            Self::OpenRouter => "OpenRouter",
            Self::LmStudio => "LM Studio",
            Self::Unsloth => "Unsloth Desktop",
            Self::LlamaCpp => "llama.cpp",
            Self::Ollama => "Ollama",
            Self::None => "Aucun",
        }
    }

    /// L'identifiant que la page et le fichier de réglages emploient (`cleanupEngine`).
    pub fn id(self) -> &'static str {
        match self {
            Self::OpenRouter => "openRouter",
            Self::LmStudio => "lmStudio",
            Self::Unsloth => "unsloth",
            Self::LlamaCpp => "llamaCpp",
            Self::Ollama => "ollama",
            Self::None => "none",
        }
    }

    pub fn is_local(self) -> bool {
        self != Self::OpenRouter
    }

    /// Moteur « avancé » : il passe par une autre appli (LM Studio, Unsloth Desktop, Ollama) qu'on installe et règle à part. llama.cpp,
    /// intégré à Scriibe, suffit à tout le monde ; OpenRouter et « Aucun » restent visibles. Source unique : la page range le groupe
    /// « Avancé » d'après cette marque, et le mode simple (chantier suivant) s'en servira pour masquer.
    pub fn is_advanced(self) -> bool {
        matches!(self, Self::LmStudio | Self::Unsloth | Self::Ollama)
    }

    /// Les moteurs qu'on peut comparer ou essayer (tous sauf « Aucun »).
    pub fn with_model() -> Vec<CleanupEngine> {
        Self::ALL.into_iter().filter(|e| *e != Self::None).collect()
    }

    pub fn label(self) -> String {
        match self {
            Self::None => "Aucun (transcription littérale)".to_string(),
            e if e.is_local() => format!("{} (sur cet ordinateur)", e.name()),
            e => format!("{} (cloud)", e.name()),
        }
    }

    /// Le modèle tel qu'on l'affiche : pour llama.cpp, l'identifiant est le chemin du fichier GGUF, on n'en montre que le nom.
    pub fn display_model(self, id: &str) -> String {
        if self == Self::LlamaCpp {
            id.rsplit(['/', '\\']).next().unwrap_or(id).to_string()
        } else {
            id.to_string()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureStyle {
    #[default]
    Pill,
    Dot,
    Meter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CapturePosition {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureColor {
    #[default]
    Scribe,
    Gray,
    Red,
    Blue,
    Black,
    Orange,
    Green,
    Teal,
    Purple,
    Pink,
    Indigo,
    Brown,
}

/// L'apparence de la fenêtre : claire, sombre, ou celle du système (`Auto`, décidée par la page).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Auto,
    Light,
    Dark,
}

/// L'affichage de la fenêtre (chantier premier contact, P1) : « Essentiel » montre les pages et les cartes du quotidien, « Avancé » montre
/// tout (rien n'est supprimé). Le défaut d'un fichier de réglages **sans** la clé est `Advanced` (un utilisateur existant garde l'interface
/// qu'il connaît) ; seul un tout premier lancement (`first_run_settings`) écrit `Essential`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InterfaceView {
    Essential,
    #[default]
    Advanced,
}

/// Un code de langue d'interface valide : deux ou trois lettres minuscules (« fr », « es », « fil »). Que le pack existe est vérifié ailleurs
/// (`crates/cli/src/langues.rs`) : le cœur ne connaît pas les packs.
pub fn is_language_code(code: &str) -> bool {
    crate::packs::is_language_code(code)
}

/// Le choix de la langue des textes de l'interface (pas celle de la dictée ni de la traduction) : `auto` (celle du système si un pack
/// existe, sinon l'anglais) ou le code d'un pack de langue (`fr`, `en`, `es`…). Un texte qui n'est ni l'un ni l'autre est refusé à la lecture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiLanguage(Cow<'static, str>);

impl Default for UiLanguage {
    fn default() -> Self {
        Self::AUTO
    }
}

impl Serialize for UiLanguage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for UiLanguage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::from_code(&text).ok_or_else(|| serde::de::Error::custom("langue d'interface inconnue"))
    }
}

impl UiLanguage {
    pub const AUTO: Self = Self(Cow::Borrowed("auto"));
    pub const FR: Self = Self(Cow::Borrowed("fr"));
    pub const EN: Self = Self(Cow::Borrowed("en"));

    /// `auto` ou un code de langue valide ; `None` sinon.
    pub fn from_code(code: &str) -> Option<Self> {
        if code == "auto" {
            Some(Self::AUTO)
        } else if is_language_code(code) {
            Some(Self(Cow::Owned(code.to_string())))
        } else {
            None
        }
    }

    pub fn code(&self) -> &str {
        &self.0
    }

    /// La langue réellement affichée : le choix s'il a un pack (`available` : les codes des packs), ou (en automatique) celle du système
    /// si elle a un pack, sinon l'anglais. `system` : le nom de la langue du système (« fr-FR », « es_MX.UTF-8 »…).
    pub fn resolve(&self, system: &str, available: &[String]) -> UiLang {
        let has = |code: &str| available.iter().any(|a| a == code);
        if *self != Self::AUTO {
            return if has(self.code()) { UiLang(self.0.clone()) } else { UiLang::EN };
        }
        let base: String = system.trim().to_lowercase().chars().take_while(char::is_ascii_lowercase).collect();
        if is_language_code(&base) && has(&base) {
            UiLang(Cow::Owned(base))
        } else {
            UiLang::EN
        }
    }
}

/// La langue des textes de l'interface, une fois le choix « automatique » résolu : le code d'un pack existant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiLang(Cow<'static, str>);

impl UiLang {
    pub const FR: Self = Self(Cow::Borrowed("fr"));
    pub const EN: Self = Self(Cow::Borrowed("en"));
    pub const ES: Self = Self(Cow::Borrowed("es"));

    pub fn code(&self) -> &str {
        &self.0
    }
}

/// Un modèle à comparer dans le banc d'essai de la mise au propre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialCandidate {
    pub id: String,
    pub engine: CleanupEngine,
    pub model: String,
}

impl TrialCandidate {
    fn new(engine: CleanupEngine, model: &str) -> Self {
        Self { id: modes::new_id(), engine, model: model.into() }
    }

    pub fn from_value(v: &Value) -> Option<Self> {
        let o = v.as_object()?;
        Some(Self {
            id: modes::parse_id(o.get("id")).unwrap_or_else(modes::new_id),
            engine: serde_json::from_value(o.get("engine")?.clone()).ok()?,
            model: o.get("model").and_then(Value::as_str).unwrap_or("").to_string(),
        })
    }
}

/// La version du fichier de réglages que cette version de Scriibe sait lire et écrire. Un fichier plus récent est refusé (jamais
/// réécrit : la sauvegarde suivante lui ferait perdre ce que Scriibe ne comprend pas) ; un fichier sans numéro est de la version 1.
///
/// **Version 2 (étape 4b des profils)** : les données sont rangées par utilisateur
/// (`utilisateurs/<id>/`). `schemaVersion >= 2` est **la** marque « migré » ; seule la migration (`scriibe_platform::migration`)
/// l'écrit. Un fichier sans numéro, ou les réglages par défaut, restent en version 1 : rien d'autre ne peut faire croire à une migration.
/// L'adresse d'Unsloth Desktop sur cet ordinateur.
pub const DEFAULT_UNSLOTH_URL: &str = "http://localhost:8888";

pub const SETTINGS_SCHEMA: u64 = 2;

/// La version d'un fichier de réglages sans numéro (ancien rangement, tout à la racine du dossier de données).
pub const LEGACY_SCHEMA: u64 = 1;

/// Un identifiant d'utilisateur (nom de son dossier `utilisateurs/<id>/`) : 1 à 64 caractères ASCII, lettres, chiffres et « - ».
/// Rien d'autre : un identifiant lu dans un fichier ne peut ni remonter d'un dossier, ni désigner un dossier caché (`.migration-…`).
pub fn is_profile_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') && !id.starts_with('-')
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AppSettings {
    /// Version du format du fichier (voir [`SETTINGS_SCHEMA`]) : lue et réécrite telle quelle, la page ne la change jamais.
    #[serde(rename = "schemaVersion")]
    pub schema_version: u64,
    pub hotkey: Hotkey,
    pub language: DictationLanguage,
    #[serde(rename = "transcriptionEngine")]
    pub transcription_engine: TranscriptionEngine,
    #[serde(rename = "transcriptionModel")]
    pub transcription_model: String,
    #[serde(rename = "whisperModelPath")]
    pub whisper_model_path: String,
    #[serde(rename = "startSoundName")]
    pub start_sound_name: String,
    #[serde(rename = "endSoundName")]
    pub end_sound_name: String,
    #[serde(rename = "soundVolume")]
    pub sound_volume: f64,
    #[serde(rename = "restoreClipboard")]
    pub restore_clipboard: bool,
    /// Met en pause le média qui joue (YouTube, Musique…) pendant la dictée et le relance ensuite.
    #[serde(rename = "pauseMedia")]
    pub pause_media: bool,
    /// Mode mains libres : un appui court sur la touche de dictée lance l'écoute, un second appui l'arrête (Échap l'annule) ; l'appui
    /// maintenu garde son comportement. Désactivé par défaut. Propre à Scriibe (`docs/ECARTS.md`, 02/12/2026).
    #[serde(rename = "handsFree")]
    pub hands_free: bool,
    #[serde(rename = "trialText")]
    pub trial_text: String,
    #[serde(rename = "trialCandidates")]
    pub trial_candidates: Vec<TrialCandidate>,
    #[serde(rename = "cleanupEnabled")]
    pub cleanup_enabled: bool,
    #[serde(rename = "rewriteMode")]
    pub rewrite_mode: RewriteMode,
    /// Cran de fidélité du mode Simple : Littéral, Léger (par défaut) ou Libre (voir `Fidelity`). Les autres modes livrés ont le leur, fixe.
    #[serde(rename = "simpleFidelity")]
    pub simple_fidelity: Fidelity,
    /// Genre de la personne qui dicte (propre à Scriibe) : accorde ce qui la concerne dans les modes qui réécrivent ; « Non précisé » (par défaut) n'ajoute rien au prompt.
    #[serde(rename = "speakerGender")]
    pub speaker_gender: Gender,
    /// Prénom de la salutation du Tableau de bord (propre à Scriibe). Vide (par défaut) : le prénom du compte de l'ordinateur. Rangé à côté du genre : ce sont deux réglages « de la personne », faits pour passer plus tard dans un profil.
    #[serde(rename = "firstName")]
    pub first_name: String,
    /// Phrase de style modifiée, par mode livré (vide : celle d'origine).
    #[serde(rename = "styleOverrides")]
    pub style_overrides: BTreeMap<String, String>,
    /// Modes créés dans Réglages → Les modes.
    #[serde(rename = "customModes")]
    pub custom_modes: Vec<CustomMode>,
    /// Mode personnel choisi (`None` : le mode livré `rewrite_mode`).
    #[serde(rename = "customModeID", skip_serializing_if = "Option::is_none")]
    pub custom_mode_id: Option<String>,
    /// Modes décochés dans Réglages → Les modes : absents du menu de l'icône (`raw()` d'un mode livré, UUID d'un mode personnel).
    /// Vide : tous sont affichés. Jamais tous les modes (voir `clean_hidden_modes`).
    #[serde(rename = "hiddenModes")]
    pub hidden_modes: Vec<String>,
    /// Simple et Amusant : texte de Whisper déjà propre collé sans modèle.
    #[serde(rename = "skipWhenClean")]
    pub skip_when_clean: bool,
    /// Secondes de prise au-delà desquelles la mise au propre est sautée (le texte suit le chemin du mode Littéral) ; 0 : jamais.
    /// Propre à Scriibe (`docs/ECARTS.md`, 02/12/2026). Jamais pour la traduction.
    #[serde(rename = "cleanupMaxSeconds")]
    pub cleanup_max_seconds: i64,
    /// Micro choisi (vide : celui du système).
    #[serde(rename = "microphoneUID")]
    pub microphone_uid: String,
    /// Son nom, pour l'afficher quand il est débranché.
    #[serde(rename = "microphoneName")]
    pub microphone_name: String,
    #[serde(rename = "translationLanguage")]
    pub translation_language: TranslationLanguage,
    #[serde(rename = "captureStyle")]
    pub capture_style: CaptureStyle,
    #[serde(rename = "capturePosition")]
    pub capture_position: CapturePosition,
    #[serde(rename = "captureColor")]
    pub capture_color: CaptureColor,
    /// Couleur de la pastille pendant une dictée de commande (carnet du 23/11). Propre à Scriibe.
    #[serde(rename = "captureCommandColor")]
    pub capture_command_color: CaptureColor,
    /// Couleur de la pastille pendant une traduction (carnet du 23/11). Propre à Scriibe.
    #[serde(rename = "captureTranslationColor")]
    pub capture_translation_color: CaptureColor,
    /// De 0,3 à 1.
    #[serde(rename = "captureOpacity")]
    pub capture_opacity: f64,
    /// Secondes pendant lesquelles la pastille garde un message à lire (copie sans collage, refus, conseil) ; de 3 à 60, 10 par défaut.
    /// Les erreurs de commande ou de dictée, elles, restent jusqu'à la croix. Propre à Scriibe, à l'ordinateur.
    #[serde(rename = "messageSeconds")]
    pub message_seconds: f64,
    #[serde(rename = "cleanupEngine")]
    pub cleanup_engine: CleanupEngine,
    /// Modèle OpenRouter.
    #[serde(rename = "cleanupModel")]
    pub cleanup_model: String,
    #[serde(rename = "lmStudioModel")]
    pub lm_studio_model: String,
    #[serde(rename = "ollamaModel")]
    pub ollama_model: String,
    /// Modèle d'Unsloth Desktop ; vide : celui qui est chargé dans Unsloth.
    #[serde(rename = "unslothModel")]
    pub unsloth_model: String,
    /// Chemin du fichier GGUF du moteur llama.cpp intégré (vide : le premier modèle repéré).
    #[serde(rename = "llamaCppModel")]
    pub llama_cpp_model: String,
    /// Dossier de modèles lu en plus de celui de Scriibe, sur place et sans jamais y écrire (celui de LM Studio) ; vide : aucun.
    #[serde(rename = "extraModelsFolder")]
    pub extra_models_folder: String,
    #[serde(rename = "lmStudioURL")]
    pub lm_studio_url: String,
    #[serde(rename = "ollamaURL")]
    pub ollama_url: String,
    /// Adresse d'Unsloth Desktop : celle de cet ordinateur seulement (la clé n'est jamais envoyée ailleurs).
    #[serde(rename = "unslothUrl")]
    pub unsloth_url: String,
    #[serde(rename = "typingWPM")]
    pub typing_wpm: i64,
    /// Garder le texte des dictées dans l'historique ; faux : seule la fiche chiffrée est gardée (confidentialité).
    #[serde(rename = "keepDictationText")]
    pub keep_dictation_text: bool,
    /// Garder la phrase entendue des commandes vocales (reconnues, refusées ou non reconnues) dans l'historique ; faux (par défaut) :
    /// l'entrée garde seulement l'identifiant et le résultat, jamais la phrase. Indépendant de `keepDictationText`.
    #[serde(rename = "keepCommandText")]
    pub keep_command_text: bool,
    /// Minutes sans dictée avant que `whisper-server` s'arrête ; 0 : jamais. Il revient à l'appui de la touche.
    #[serde(rename = "whisperIdleMinutes")]
    pub whisper_idle_minutes: i64,
    /// Caractère mis devant un élément de liste dicté (« tiret du lait »).
    #[serde(rename = "listBullet")]
    pub list_bullet: ListBullet,
    /// Commandes vocales sur du texte sélectionné : interrupteur général, actif par défaut. Propre à Scriibe.
    #[serde(rename = "voiceCommandsEnabled")]
    pub voice_commands_enabled: bool,
    /// Phrases de commande choisies par la personne (elles remplacent celles par défaut). Propre à Scriibe.
    #[serde(rename = "voiceCommands")]
    pub voice_commands: crate::commands::VoicePhrases,
    /// Identifiants des commandes vocales **désactivées** une à une (`["format.gras", "perso.2"]`), sous l'interrupteur général. Une liste
    /// de désactivées, pas d'actives : un profil sans la clé a toutes ses commandes actives. Propre à Scriibe.
    #[serde(rename = "disabledCommands", default)]
    pub disabled_commands: Vec<String>,
    /// Raccourcis de l'appli appuyés par les commandes gras, italique et souligné (« Mod+B » : ⌘B sur Mac, Ctrl+B ailleurs). Propre à Scriibe.
    #[serde(rename = "formatShortcuts")]
    pub format_shortcuts: crate::commands::FormatShortcuts,
    /// Commandes créées par la personne : un titre, une phrase, un raccourci de l'appli à appuyer. Propre à Scriibe.
    #[serde(rename = "customCommands")]
    pub custom_commands: Vec<crate::commands::CustomCommand>,
    /// Sites de recherche de la personne (« nouvelle recherche <site> … » sous la touche de commande, chantier 6) : un nom, un modèle
    /// d'adresse `https://…{q}…` à hôte fixe, des phrases. Contrôlés à la lecture. Propre à Scriibe.
    #[serde(rename = "webSearches")]
    pub web_searches: Vec<crate::web_search::WebSearch>,
    /// Extraits vocaux de la personne (une phrase dite sous la touche de commande colle un texte, chantier 6 étape 2) : un nom, des
    /// phrases, un texte de 5 000 signes au plus. Contrôlés à la lecture. Propre à Scriibe.
    pub snippets: Vec<crate::snippet::Snippet>,
    /// Applications ouvertes à la voix (liste autorisée, sous la touche de commande, chantier 6 étape 3) : un nom, l'identifiant système
    /// choisi dans la liste des applications installées, des phrases. **Propre à l'ordinateur** (les identifiants ne valent que sur ce
    /// système) : jamais exporté. Contrôlé à la lecture ; le lancement relit la liste fraîche des applications installées.
    #[serde(rename = "voiceApps")]
    pub voice_apps: Vec<crate::voice_app::VoiceApp>,
    /// Les mots d'ouverture communs des applications (« ouvre », « lance »…), multipliés par les noms de chaque application pour calculer
    /// leurs phrases (C11, tâche 2). `None` : ceux des packs de langue. **Propre à l'ordinateur**, comme `voiceApps`.
    #[serde(rename = "voiceAppOpeners")]
    pub voice_app_openers: Option<crate::voice_app::Openers>,
    /// Accord pour envoyer la sélection à reformuler (chantier 6, étape 4) à un moteur qui n'est **pas** sur cet ordinateur : lié au
    /// moteur, au modèle et à l'adresse (`crate::rewrite::RewriteConsent`), il tombe à la lecture dès que l'un des trois change. `None`
    /// (par défaut) : la sélection ne part que vers un moteur sur cet ordinateur. **Propre à l'ordinateur** : jamais exporté avec
    /// l'utilisateur, jamais restauré depuis un autre système. La page ne l'écrit qu'avec `true` ou `false` (`merge_settings`).
    #[serde(rename = "rewriteConsent")]
    pub rewrite_consent: Option<crate::rewrite::RewriteConsent>,
    /// Nombre de jours d'historique gardés (aujourd'hui compris) ; `None` : tout garder.
    #[serde(rename = "historyKeepDays", skip_serializing_if = "Option::is_none")]
    pub history_keep_days: Option<i64>,
    /// Appareil imposé à `llama-server` (« Vulkan1 », « none ») ; vide : automatique. Propre à Scriibe (Scribe ignore ce champ).
    #[serde(rename = "llamaDevice")]
    pub llama_device: String,
    /// Minutes sans dictée avant de libérer `llama-server` ; 0 : tant que le programme tourne. Propre à Scriibe.
    #[serde(rename = "llamaIdleMinutes")]
    pub llama_idle_minutes: i64,
    /// L'assistant de premier lancement a été passé (appliqué ou écarté). Propre à Scriibe.
    #[serde(rename = "setupDone")]
    pub setup_done: bool,
    /// Afficher la pastille d'écoute à l'écran (en plus de l'icône de la zone de notification). Propre à Scriibe ; active par défaut depuis S05
    /// (essayée sur le PC de test : trois styles, traduction, focus conservé).
    #[serde(rename = "overlayEnabled")]
    pub overlay_enabled: bool,
    /// Touche ou combinaison de dictée choisie (identifiants de `scriibe_platform::keys`, par exemple `["left_control", "f9"]`) ; vide : la
    /// touche par défaut du système (`hotkey`). Propre à Scriibe.
    #[serde(rename = "dictationKeys")]
    pub dictation_keys: Vec<String>,
    /// Touche tenue en plus pour traduire (une seule, ou « Maj, l'une ou l'autre ») ; vide : celle par défaut (Maj). Propre à Scriibe.
    #[serde(rename = "translateKeys")]
    pub translate_keys: Vec<String>,
    /// Touche tenue en plus pour passer en commande (chantier 6 : sous cette touche, la dictée est une commande, jamais du texte collé) :
    /// une seule ; vide : celle par défaut du système (`scriibe_platform::keys::default_command_label`). Propre à Scriibe, à l'ordinateur.
    #[serde(rename = "commandKeys")]
    pub command_keys: Vec<String>,
    /// Langue de l'interface (S08) : automatique (celle du système), français ou anglais. Propre à Scriibe.
    #[serde(rename = "uiLanguage")]
    pub ui_language: UiLanguage,
    /// Apparence de la fenêtre : celle du système (par défaut), claire ou sombre. Propre à Scriibe.
    pub theme: Theme,
    /// Affichage de la fenêtre : « Essentiel » (pages et cartes du quotidien) ou « Avancé » (tout). Absent d'un fichier existant : Avancé.
    /// Propre à Scriibe, à l'ordinateur.
    #[serde(rename = "interfaceView")]
    pub interface_view: InterfaceView,
    /// Mac et Linux : le nom court du mode actif s'écrit à côté de l'icône (barre des menus, barre du haut). Faux par défaut. Sous
    /// Windows le texte à côté de l'icône n'existe pas : le mode est toujours dans l'infobulle, sans réglage. Propre à Scriibe,
    /// à l'ordinateur (`docs/ECARTS.md`).
    #[serde(rename = "menuBarMode")]
    pub menu_bar_mode: bool,
    /// Chercher toutes les 6 heures s'il existe une nouvelle version (S12) ; faux (par défaut, décision de l'auteur en S13) : seulement le bouton de l'onglet « Mise à jour ». Propre à Scriibe.
    #[serde(rename = "checkUpdates")]
    pub check_updates: bool,
    /// Hors ligne strict (chantier menu et hors ligne, D4 à D6) : rien ne part de l'ordinateur sans geste de la personne. Deepgram et
    /// OpenRouter sont refusés avec un message (jamais de repli silencieux), LM Studio et Ollama aussi s'ils sont réglés sur une adresse
    /// qui n'est pas cet ordinateur. Faux (par défaut) ; absent d'un fichier de Scribe, qui n'a pas cette option (`docs/ECARTS.md`).
    /// Propre à Scriibe, à l'ordinateur.
    #[serde(rename = "strictOffline")]
    pub strict_offline: bool,
    /// Réglage avancé « moteurs du système » (lot 3 des mises à jour) : `whisper-server` et
    /// `llama-server` installés hors de Scriibe (Homebrew, `/usr/bin`, `PATH`) passent avant les moteurs gérés, pour qui les installe ou
    /// les compile lui-même. Faux (par défaut) : le moteur géré d'abord. Pris en compte au lancement de Scriibe. Propre à Scriibe, à
    /// l'ordinateur.
    #[serde(rename = "useSystemEngines")]
    pub use_system_engines: bool,
    /// Logo de la barre latérale : le curseur clignote lentement (vrai, par défaut) ou reste fixe (chantier 8). Propre à Scriibe.
    #[serde(rename = "animatedLogo")]
    pub animated_logo: bool,
    /// Onde du bandeau de l'Accueil : elle ondule doucement (vrai, par défaut) ou reste fixe. Réglage à part du logo. Propre à Scriibe.
    #[serde(rename = "animatedWave")]
    pub animated_wave: bool,
    /// Identifiant de l'utilisateur actif (dossier `utilisateurs/<id>/`), écrit par la migration et, plus tard, par la route de
    /// changement d'utilisateur ; jamais par la page (`merge_settings`). Propre à l'ordinateur. `None` : ancien rangement.
    #[serde(rename = "activeProfile", skip_serializing_if = "Option::is_none")]
    pub active_profile: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: LEGACY_SCHEMA,
            hotkey: Hotkey::default(),
            language: DictationLanguage::default(),
            transcription_engine: TranscriptionEngine::default(),
            transcription_model: "nova-3".into(),
            whisper_model_path: String::new(),
            start_sound_name: "Tink".into(),
            end_sound_name: "Pop".into(),
            sound_volume: 0.5,
            restore_clipboard: true,
            pause_media: false,
            hands_free: false,
            trial_text: "euh donc je voulais te dire que euh le rendez-vous avec le client c'est à 5h non pardon à 6h et faudrait que tu prépares le devis".into(),
            trial_candidates: vec![
                TrialCandidate::new(CleanupEngine::LmStudio, "google/gemma-4-e4b"),
                TrialCandidate::new(CleanupEngine::OpenRouter, "anthropic/claude-haiku-4.5"),
            ],
            cleanup_enabled: true,
            rewrite_mode: RewriteMode::Simple,
            simple_fidelity: Fidelity::Light,
            speaker_gender: Gender::Unspecified,
            first_name: String::new(),
            style_overrides: BTreeMap::new(),
            custom_modes: Vec::new(),
            custom_mode_id: None,
            hidden_modes: Vec::new(),
            skip_when_clean: false,
            cleanup_max_seconds: 0,
            microphone_uid: String::new(),
            microphone_name: String::new(),
            translation_language: TranslationLanguage::En,
            capture_style: CaptureStyle::default(),
            capture_position: CapturePosition::default(),
            capture_color: CaptureColor::default(),
            capture_command_color: CaptureColor::Pink,
            capture_translation_color: CaptureColor::Orange,
            capture_opacity: 1.0,
            message_seconds: MESSAGE_SECONDS_DEFAULT,
            cleanup_engine: CleanupEngine::OpenRouter,
            cleanup_model: "anthropic/claude-haiku-4.5".into(),
            lm_studio_model: "google/gemma-4-e4b".into(),
            ollama_model: String::new(),
            unsloth_model: String::new(),
            llama_cpp_model: String::new(),
            extra_models_folder: String::new(),
            lm_studio_url: "http://127.0.0.1:1234".into(),
            ollama_url: "http://127.0.0.1:11434".into(),
            unsloth_url: DEFAULT_UNSLOTH_URL.into(),
            typing_wpm: 40,
            keep_dictation_text: true,
            keep_command_text: false,
            whisper_idle_minutes: 10,
            list_bullet: ListBullet::Dash,
            voice_commands_enabled: true,
            voice_commands: Default::default(),
            disabled_commands: Vec::new(),
            format_shortcuts: Default::default(),
            custom_commands: Vec::new(),
            web_searches: Vec::new(),
            snippets: Vec::new(),
            voice_apps: Vec::new(),
            voice_app_openers: None,
            rewrite_consent: None,
            history_keep_days: None,
            llama_device: String::new(),
            llama_idle_minutes: LLAMA_IDLE_DEFAULT,
            setup_done: false,
            overlay_enabled: true,
            dictation_keys: Vec::new(),
            translate_keys: Vec::new(),
            command_keys: Vec::new(),
            ui_language: UiLanguage::default(),
            theme: Theme::default(),
            interface_view: InterfaceView::default(),
            menu_bar_mode: false,
            check_updates: false,
            strict_offline: false,
            use_system_engines: false,
            animated_logo: true,
            animated_wave: true,
            active_profile: None,
        }
    }
}

/// À qui appartient un réglage : à la personne qui dicte (elle le retrouve d'un ordinateur
/// à l'autre) ou à l'ordinateur (partagé par tous ses utilisateurs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    User,
    Computer,
}

/// Les clés d'`AppSettings` qui suivent l'utilisateur (`profile.json`). Les clés d'API ne sont jamais dans les fichiers.
/// `hiddenModes` n'est pas dans le tableau du cadrage : il porte des identifiants de modes personnels, il suit donc `customModes`.
pub const USER_KEYS: &[&str] = &[
    "firstName",
    "speakerGender",
    "language",
    "translationLanguage",
    "customModes",
    "customModeID",
    "hiddenModes",
    "rewriteMode",
    "simpleFidelity",
    "styleOverrides",
    "customCommands",
    "webSearches",
    "snippets",
    "voiceCommandsEnabled",
    "voiceCommands",
    "disabledCommands",
    "listBullet",
    "keepDictationText",
    "keepCommandText",
    "historyKeepDays",
    "typingWPM",
];

/// Durée d'un message de la pastille : 10 s par défaut (4 s avant : trop court pour lire une phrase qui cite un chemin de menus).
pub const MESSAGE_SECONDS_DEFAULT: f64 = 10.0;
pub const MESSAGE_SECONDS_MIN: f64 = 3.0;
pub const MESSAGE_SECONDS_MAX: f64 = 60.0;

/// Ramène la durée choisie dans la plage permise (une valeur absurde ou non numérique redonne le défaut).
pub fn clamped_message_seconds(seconds: f64) -> f64 {
    if seconds.is_finite() {
        seconds.clamp(MESSAGE_SECONDS_MIN, MESSAGE_SECONDS_MAX)
    } else {
        MESSAGE_SECONDS_DEFAULT
    }
}

/// Les clés d'`AppSettings` qui restent à l'ordinateur (`settings.json`). `soundVolume` (avec les sons) et `animatedLogo` (avec
/// l'apparence) ne sont pas dans le tableau du cadrage : ils vont avec leur groupe.
pub const COMPUTER_KEYS: &[&str] = &[
    "schemaVersion",
    "hotkey",
    "dictationKeys",
    "translateKeys",
    "commandKeys",
    "formatShortcuts",
    "microphoneUID",
    "microphoneName",
    "startSoundName",
    "endSoundName",
    "soundVolume",
    "transcriptionEngine",
    "transcriptionModel",
    "whisperModelPath",
    "cleanupEngine",
    "cleanupModel",
    "lmStudioModel",
    "ollamaModel",
    "unslothModel",
    "llamaCppModel",
    "extraModelsFolder",
    "llamaDevice",
    "lmStudioURL",
    "ollamaURL",
    "unslothUrl",
    "whisperIdleMinutes",
    "llamaIdleMinutes",
    "cleanupEnabled",
    "skipWhenClean",
    "cleanupMaxSeconds",
    "restoreClipboard",
    "pauseMedia",
    "handsFree",
    "uiLanguage",
    "theme",
    "interfaceView",
    "menuBarMode",
    "overlayEnabled",
    "captureStyle",
    "capturePosition",
    "captureColor",
    "captureCommandColor",
    "captureTranslationColor",
    "captureOpacity",
    "messageSeconds",
    "animatedLogo",
    "animatedWave",
    "trialCandidates",
    "trialText",
    "checkUpdates",
    "strictOffline",
    "useSystemEngines",
    "setupDone",
    "activeProfile",
    "voiceApps",
    "voiceAppOpeners",
    "rewriteConsent",
];

/// Le propriétaire d'une clé de réglage ; `None` pour une clé inconnue (refusée par la page, voir `merge_settings`).
pub fn owner_of(key: &str) -> Option<Owner> {
    if USER_KEYS.contains(&key) {
        Some(Owner::User)
    } else if COMPUTER_KEYS.contains(&key) {
        Some(Owner::Computer)
    } else {
        None
    }
}

/// Range un objet de réglages **brut** (tel qu'il est dans le fichier) selon la décision 1 : `(ordinateur, utilisateur)`. Contrairement à
/// [`AppSettings::split`], rien n'est relu ni normalisé : une valeur que Scriibe lirait mal, ou une clé inconnue (venue de Scribe),
/// est gardée telle quelle (du côté de l'ordinateur pour une clé inconnue). Sert à la migration et à la sauvegarde complète.
pub fn split_object(object: &Map<String, Value>) -> (Map<String, Value>, Map<String, Value>) {
    let (mut computer, mut user) = (Map::new(), Map::new());
    for (key, value) in object {
        if owner_of(key) == Some(Owner::User) {
            user.insert(key.clone(), value.clone());
        } else {
            computer.insert(key.clone(), value.clone());
        }
    }
    (computer, user)
}

/// 30 minutes, comme Scribe.
pub const LLAMA_IDLE_DEFAULT: i64 = 30;

/// Un nom d'appareil de llama.cpp (« Vulkan1 », « none ») : lettres, chiffres, « _ » ; rien d'autre ne part en option au moteur.
pub fn is_device_name(name: &str) -> bool {
    name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Durées proposées (minutes) pour libérer un moteur au repos, Whisper comme llama.cpp (0 : jamais, le moteur reste en mémoire).
pub const IDLE_CHOICES: [i64; 8] = [1, 2, 5, 10, 15, 30, 60, 0];
/// Les durées de Scribe (le cas `settings-020` de `fixtures/` les prend pour référence) : une valeur écrite à la main hors de `IDLE_CHOICES`
/// devient la plus proche d'entre elles.
pub const SCRIBE_IDLE_CHOICES: [i64; 5] = [0, 5, 10, 30, 60];

/// Durées de prise (secondes) proposées pour « Sauter la mise au propre au-delà de » ; 0 : jamais.
pub const CLEANUP_MAX_CHOICES: [i64; 5] = [0, 20, 30, 45, 60];

fn get<T: DeserializeOwned>(o: &Map<String, Value>, key: &str) -> Option<T> {
    o.get(key).and_then(|v| serde_json::from_value(v.clone()).ok())
}

/// Lecture de `transcriptionEngine` : clé absente (ou `null`) → le défaut de Scribe ; valeur présente mais inconnue (réglage d'une version
/// plus récente, après un retour en arrière) → Whisper, qui ne sort pas de l'ordinateur (jamais Deepgram par défaut : la voix partirait
/// vers le cloud si une clé est rangée). La valeur d'origine reste dans le fichier tant que la personne ne change pas le moteur : le
/// réglage lu vaut ce que la page a reçu, donc `overlay_object` ne la réécrit pas.
fn read_transcription_engine(o: &Map<String, Value>, default: TranscriptionEngine) -> TranscriptionEngine {
    match o.get("transcriptionEngine") {
        None | Some(Value::Null) => default,
        Some(v) => serde_json::from_value(v.clone()).unwrap_or(TranscriptionEngine::Whisper),
    }
}

impl AppSettings {
    /// Lit des réglages écrits en JSON. Échoue seulement si le texte n'est pas un objet JSON.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let value: Value = serde_json::from_str(json)?;
        Self::from_value(&value).ok_or_else(|| serde::de::Error::custom("les réglages ne sont pas un objet JSON"))
    }

    /// Lecture tolérante : un réglage absent ou illisible garde sa valeur par défaut. `None` si ce n'est pas un objet.
    pub fn from_value(value: &Value) -> Option<Self> {
        let o = value.as_object()?;
        let d = Self::default();
        // Anciennes versions : de simples interrupteurs « son au début / à la fin ».
        let legacy_start: Option<bool> = get(o, "startSound");
        let legacy_end: Option<bool> = get(o, "endSound");
        let none = NO_SOUND.to_string();
        let custom_modes: Vec<CustomMode> = o
            .get("customModes")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(CustomMode::from_value).collect())
            .unwrap_or_default();
        // Un mode personnel supprimé ou illisible : retour au mode livré. Choisi, il s'appuie sur Simple.
        let custom_mode_id = modes::parse_id(o.get("customModeID")).filter(|id| custom_modes.iter().any(|m| &m.id == id));
        let rewrite_mode = if custom_mode_id.is_some() { RewriteMode::Simple } else { get(o, "rewriteMode").unwrap_or(d.rewrite_mode) };
        let hidden_modes = clean_hidden_modes(get::<Vec<String>>(o, "hiddenModes").unwrap_or_default(), &custom_modes);
        let mut settings =
            Self {
                schema_version: get(o, "schemaVersion").unwrap_or(d.schema_version),
                hotkey: get(o, "hotkey").unwrap_or(d.hotkey),
                language: get(o, "language").unwrap_or(d.language),
                transcription_engine: read_transcription_engine(o, d.transcription_engine),
                transcription_model: get(o, "transcriptionModel").unwrap_or(d.transcription_model),
                whisper_model_path: get(o, "whisperModelPath").unwrap_or(d.whisper_model_path),
                start_sound_name: get(o, "startSoundName").unwrap_or(if legacy_start == Some(false) {
                    none.clone()
                } else {
                    d.start_sound_name
                }),
                end_sound_name: get(o, "endSoundName").unwrap_or(if legacy_end == Some(false) { none } else { d.end_sound_name }),
                sound_volume: get(o, "soundVolume").unwrap_or(d.sound_volume),
                restore_clipboard: get(o, "restoreClipboard").unwrap_or(d.restore_clipboard),
                pause_media: get(o, "pauseMedia").unwrap_or(d.pause_media),
                hands_free: get(o, "handsFree").unwrap_or(d.hands_free),
                trial_text: get(o, "trialText").unwrap_or(d.trial_text),
                trial_candidates: o
                    .get("trialCandidates")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(TrialCandidate::from_value).collect())
                    .unwrap_or(d.trial_candidates),
                cleanup_enabled: get(o, "cleanupEnabled").unwrap_or(d.cleanup_enabled),
                rewrite_mode,
                simple_fidelity: get(o, "simpleFidelity").unwrap_or(d.simple_fidelity),
                speaker_gender: get(o, "speakerGender").unwrap_or(d.speaker_gender),
                first_name: get::<String>(o, "firstName").map(|n| n.trim().to_string()).unwrap_or(d.first_name),
                style_overrides: get(o, "styleOverrides").unwrap_or(d.style_overrides),
                custom_modes,
                custom_mode_id,
                hidden_modes,
                skip_when_clean: get(o, "skipWhenClean").unwrap_or(d.skip_when_clean),
                // Une valeur hors liste (écrite à la main) devient le choix le plus proche : le menu la connaît toujours.
                cleanup_max_seconds: get::<i64>(o, "cleanupMaxSeconds")
                    .map(|v| CLEANUP_MAX_CHOICES.into_iter().min_by_key(|c| (c - v).abs()).unwrap_or(v))
                    .unwrap_or(d.cleanup_max_seconds),
                microphone_uid: get(o, "microphoneUID").unwrap_or(d.microphone_uid),
                microphone_name: get(o, "microphoneName").unwrap_or(d.microphone_name),
                translation_language: get(o, "translationLanguage").unwrap_or(d.translation_language),
                capture_style: get(o, "captureStyle").unwrap_or(d.capture_style),
                capture_position: get(o, "capturePosition").unwrap_or(d.capture_position),
                capture_color: get(o, "captureColor").unwrap_or(d.capture_color),
                capture_command_color: get(o, "captureCommandColor").unwrap_or(d.capture_command_color),
                capture_translation_color: get(o, "captureTranslationColor").unwrap_or(d.capture_translation_color),
                capture_opacity: get::<f64>(o, "captureOpacity").unwrap_or(d.capture_opacity).clamp(0.3, 1.0),
                message_seconds: clamped_message_seconds(get::<f64>(o, "messageSeconds").unwrap_or(d.message_seconds)),
                cleanup_engine: get(o, "cleanupEngine").unwrap_or(d.cleanup_engine),
                cleanup_model: get(o, "cleanupModel").unwrap_or(d.cleanup_model),
                lm_studio_model: get(o, "lmStudioModel").unwrap_or(d.lm_studio_model),
                ollama_model: get(o, "ollamaModel").unwrap_or(d.ollama_model),
                unsloth_model: get(o, "unslothModel").unwrap_or(d.unsloth_model),
                llama_cpp_model: get(o, "llamaCppModel").unwrap_or(d.llama_cpp_model),
                extra_models_folder: get(o, "extraModelsFolder").unwrap_or(d.extra_models_folder),
                lm_studio_url: get(o, "lmStudioURL").unwrap_or(d.lm_studio_url),
                ollama_url: get(o, "ollamaURL").unwrap_or(d.ollama_url),
                unsloth_url: get(o, "unslothUrl").unwrap_or(d.unsloth_url),
                typing_wpm: get(o, "typingWPM").unwrap_or(d.typing_wpm),
                keep_dictation_text: get(o, "keepDictationText").unwrap_or(d.keep_dictation_text),
                keep_command_text: get(o, "keepCommandText").unwrap_or(d.keep_command_text),
                // Une durée proposée est lue telle quelle ; une valeur écrite à la main (14, -5) devient la plus proche de celles de Scribe : le menu la connaît toujours.
                whisper_idle_minutes: get::<i64>(o, "whisperIdleMinutes")
                    .map(|v| {
                        if IDLE_CHOICES.contains(&v) {
                            v
                        } else {
                            SCRIBE_IDLE_CHOICES.into_iter().min_by_key(|c| (c - v).abs()).unwrap_or(v)
                        }
                    })
                    .unwrap_or(d.whisper_idle_minutes),
                list_bullet: get(o, "listBullet").unwrap_or(d.list_bullet),
                voice_commands_enabled: get(o, "voiceCommandsEnabled").unwrap_or(d.voice_commands_enabled),
                voice_commands: get::<crate::commands::VoicePhrases>(o, "voiceCommands").map_or(d.voice_commands, |v| v.cleaned()),
                // Pas une liste de textes : tout est actif (jamais une erreur de lecture). Les identifiants inconnus sont gardés ici.
                disabled_commands: get::<Vec<String>>(o, "disabledCommands").map_or(d.disabled_commands, crate::commands::clean_disabled),
                format_shortcuts: get::<crate::commands::FormatShortcuts>(o, "formatShortcuts").map_or(d.format_shortcuts, |v| v.cleaned()),
                // Une commande mal écrite est écartée seule : les autres sont gardées.
                custom_commands: o.get("customCommands").and_then(Value::as_array).map_or(d.custom_commands, |list| {
                    crate::commands::CustomCommand::cleaned(list.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
                }),
                // Un site mal écrit (adresse refusée, aucune phrase…) est écarté seul : les autres sont gardés.
                web_searches: o.get("webSearches").and_then(Value::as_array).map_or(d.web_searches, |list| {
                    crate::web_search::WebSearch::cleaned(list.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
                }),
                // Un extrait mal écrit (texte vide ou trop long, aucune phrase…) est écarté seul : les autres sont gardés.
                snippets: o.get("snippets").and_then(Value::as_array).map_or(d.snippets, |list| {
                    crate::snippet::Snippet::cleaned(list.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
                }),
                // Une application mal écrite (identifiant illisible, aucune phrase…) est écartée seule : les autres sont gardées.
                voice_apps: o.get("voiceApps").and_then(Value::as_array).map_or(d.voice_apps, |list| {
                    crate::voice_app::VoiceApp::cleaned(list.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
                }),
                // Une liste vidée exprès reste vide ; une liste dont aucun mot n'est valable reprend les mots proposés (`None`).
                voice_app_openers: o.get("voiceAppOpeners").and_then(Value::as_array).and_then(|list| {
                    let cleaned = crate::voice_app::clean_openers(list.iter().filter_map(|v| v.as_str().map(str::to_string)).collect());
                    (!cleaned.0.is_empty() || list.is_empty()).then_some(cleaned)
                }),
                history_keep_days: get::<i64>(o, "historyKeepDays").map(retention::clamped),
                llama_device: get::<String>(o, "llamaDevice").filter(|d| is_device_name(d)).unwrap_or(d.llama_device),
                llama_idle_minutes: get::<i64>(o, "llamaIdleMinutes").map_or(d.llama_idle_minutes, |m| m.clamp(0, 24 * 60)),
                setup_done: get(o, "setupDone").unwrap_or(d.setup_done),
                overlay_enabled: get(o, "overlayEnabled").unwrap_or(d.overlay_enabled),
                dictation_keys: get(o, "dictationKeys").unwrap_or(d.dictation_keys),
                translate_keys: get(o, "translateKeys").unwrap_or(d.translate_keys),
                command_keys: get(o, "commandKeys").unwrap_or(d.command_keys),
                ui_language: get(o, "uiLanguage").unwrap_or(d.ui_language),
                theme: get(o, "theme").unwrap_or(d.theme),
                interface_view: get(o, "interfaceView").unwrap_or(d.interface_view),
                menu_bar_mode: get(o, "menuBarMode").unwrap_or(d.menu_bar_mode),
                check_updates: get(o, "checkUpdates").unwrap_or(d.check_updates),
                strict_offline: get(o, "strictOffline").unwrap_or(d.strict_offline),
                use_system_engines: get(o, "useSystemEngines").unwrap_or(d.use_system_engines),
                animated_logo: get(o, "animatedLogo").unwrap_or(d.animated_logo),
                animated_wave: get(o, "animatedWave").unwrap_or(d.animated_wave),
                active_profile: get::<String>(o, "activeProfile").filter(|id| is_profile_id(id)),
                rewrite_consent: get(o, "rewriteConsent"),
            };
        // L'accord tombe dès que le moteur, le modèle ou l'adresse a changé depuis qu'il a été donné (décision 2 du cadrage des commandes).
        if !crate::rewrite::consent_matches(&settings) {
            settings.rewrite_consent = None;
        }
        Some(settings)
    }

    /// Range les réglages selon la décision 1 : `(ordinateur, utilisateur)`, deux objets JSON. Une clé sans propriétaire (le test de
    /// classement l'interdit) reste du côté de l'ordinateur plutôt que de se perdre.
    pub fn split(&self) -> (Map<String, Value>, Map<String, Value>) {
        let Ok(Value::Object(all)) = serde_json::to_value(self) else { return Default::default() };
        let (mut computer, mut user) = (Map::new(), Map::new());
        for (key, value) in all {
            if owner_of(&key) == Some(Owner::User) {
                user.insert(key, value);
            } else {
                computer.insert(key, value);
            }
        }
        (computer, user)
    }

    /// La vue unique des réglages. `user` vaut `None` tant que rien n'est rangé par utilisateur : les clés de l'utilisateur sont alors lues
    /// dans `computer` (le `settings.json` d'origine). Avec `Some`, il fait foi pour toutes les clés de l'utilisateur : celles qu'il n'a pas
    /// prennent leur valeur par défaut, et celles qui traînent dans `computer` sont ignorées. Lecture tolérante, comme [`Self::from_value`].
    pub fn from_parts(computer: &Value, user: Option<&Value>) -> Option<Self> {
        let Some(user) = user else { return Self::from_value(computer) };
        let mut merged = computer.as_object()?.clone();
        for key in USER_KEYS {
            merged.remove(*key);
        }
        for (key, value) in user.as_object()? {
            if owner_of(key) == Some(Owner::User) {
                merged.insert(key.clone(), value.clone());
            }
        }
        Self::from_value(&Value::Object(merged))
    }

    /// Le modèle de mise au propre du moteur choisi.
    pub fn active_cleanup_model(&self) -> &str {
        match self.cleanup_engine {
            CleanupEngine::OpenRouter => &self.cleanup_model,
            CleanupEngine::LmStudio => &self.lm_studio_model,
            CleanupEngine::Ollama => &self.ollama_model,
            CleanupEngine::Unsloth => &self.unsloth_model,
            CleanupEngine::LlamaCpp => &self.llama_cpp_model,
            CleanupEngine::None => "",
        }
    }

    pub fn set_active_cleanup_model(&mut self, model: &str) {
        match self.cleanup_engine {
            CleanupEngine::OpenRouter => self.cleanup_model = model.into(),
            CleanupEngine::LmStudio => self.lm_studio_model = model.into(),
            CleanupEngine::Ollama => self.ollama_model = model.into(),
            CleanupEngine::Unsloth => self.unsloth_model = model.into(),
            CleanupEngine::LlamaCpp => self.llama_cpp_model = model.into(),
            CleanupEngine::None => {}
        }
    }

    /// Les listes dictées (« tiret », « point 2 »…) sont du français : pas en dictée anglaise (« Point 2 is… ») ni espagnole.
    pub fn lists_on(&self) -> bool {
        // Les listes dictées sont un paramètre du pack (`listesDictees`) ; en `multi`, il suffit qu'une des langues de `multi` les ait.
        if self.language.is_multi() {
            crate::packs::all().iter().any(|l| l.multi && l.lists)
        } else {
            crate::packs::get(self.language.raw()).is_some_and(|l| l.lists)
        }
    }

    /// Un moteur de mise au propre est choisi (sinon : transcription littérale, modes et traduction indisponibles).
    pub fn has_cleanup_engine(&self) -> bool {
        self.cleanup_engine != CleanupEngine::None
    }

    /// La reformulation est en marche : activée par l'interrupteur « Reformuler le texte » et un moteur choisi.
    pub fn rewriting_on(&self) -> bool {
        self.cleanup_enabled && self.has_cleanup_engine()
    }

    /// Un modèle de mise au propre est appelé : reformulation activée et mode autre que Littéral.
    pub fn uses_cleanup_model(&self) -> bool {
        self.rewriting_on() && self.rewrite_mode != RewriteMode::Literal
    }

    /// L'option « Sauter si déjà propre » a un effet avec ces réglages : modèle appelé, mode Simple ou Amusant, Whisper.
    pub fn skip_applies(&self) -> bool {
        self.uses_cleanup_model() && self.active_profile().is_plain_simple() && self.transcription_engine.caps().punctuation
    }

    pub fn everything_local(&self) -> bool {
        self.transcription_engine.caps().local && (!self.uses_cleanup_model() || self.cleanup_engine.is_local())
    }

    // MARK: Modes (extension de `Modes.swift`)

    /// Les identifiants des modes que le menu de l'icône peut proposer : les modes livrés (sans Amusant, abandonné), puis les modes personnels.
    pub fn menu_mode_ids(&self) -> Vec<String> {
        menu_ids(&self.custom_modes)
    }

    /// Ce mode est-il masqué du menu de l'icône ? Jamais quand tous les modes le seraient (un mode personnel supprimé après coup).
    pub fn is_hidden_in_menu(&self, id: &str) -> bool {
        let all = self.menu_mode_ids();
        let hidden = all.iter().filter(|m| self.hidden_modes.contains(m)).count();
        hidden < all.len() && self.hidden_modes.iter().any(|h| h == id)
    }

    /// Le mode personnel choisi, s'il existe encore.
    pub fn active_custom_mode(&self) -> Option<&CustomMode> {
        let id = self.custom_mode_id.as_ref()?;
        self.custom_modes.iter().find(|m| &m.id == id)
    }

    /// La phrase de style d'un mode livré telle qu'envoyée : modifiée (une ligne, finie par un point), ou d'origine si elle est vide.
    pub fn style_for(&self, mode: RewriteMode) -> Option<String> {
        if !mode.has_style() {
            return None;
        }
        self.style_overrides.get(mode.raw()).and_then(|s| ModeProfile::sentence(s)).or_else(|| mode.style().map(str::to_string))
    }

    /// La phrase de style telle que tapée (pour l'éditer sans perdre une espace ou un retour à la ligne en cours de frappe).
    pub fn typed_style(&self, mode: RewriteMode) -> String {
        self.style_overrides.get(mode.raw()).cloned().unwrap_or_else(|| mode.style().unwrap_or("").to_string())
    }

    pub fn is_style_modified(&self, mode: RewriteMode) -> bool {
        self.style_for(mode).as_deref() != mode.style()
    }

    /// Un mode livré avec sa phrase de style telle que réglée.
    pub fn profile_for(&self, mode: RewriteMode) -> ModeProfile {
        let mut p = mode.profile();
        if mode == RewriteMode::Simple {
            p.fidelity = self.simple_fidelity;
        }
        p.style = self.style_for(mode);
        p.speaker = self.speaker_gender;
        p
    }

    /// Prénom de la salutation : celui des réglages s'il est rempli, sinon celui du compte de l'ordinateur (`system`).
    pub fn greeting_name<'a>(&'a self, system: &'a str) -> &'a str {
        let own = self.first_name.trim();
        if own.is_empty() {
            system
        } else {
            own
        }
    }

    /// Ce qu'envoie la mise au propre : le mode personnel choisi, sinon le mode livré.
    pub fn active_profile(&self) -> ModeProfile {
        let mut profile = self.active_custom_mode().map(CustomMode::profile).unwrap_or_else(|| self.profile_for(self.rewrite_mode));
        profile.speaker = self.speaker_gender;
        profile
    }

    /// Nom du mode en cours, « (consigne modifiée) » pour un mode livré dont la phrase de style a changé.
    pub fn active_mode_label(&self) -> String {
        if let Some(custom) = self.active_custom_mode() {
            return custom.label();
        }
        if self.is_style_modified(self.rewrite_mode) {
            format!("{} (consigne modifiée)", self.rewrite_mode.label())
        } else {
            self.rewrite_mode.label().to_string()
        }
    }

    /// Le choix du mode dans un menu : valeur d'un mode livré, ou identifiant d'un mode personnel.
    pub fn mode_choice(&self) -> String {
        self.active_custom_mode().map(|m| m.id.clone()).unwrap_or_else(|| self.rewrite_mode.raw().to_string())
    }

    /// Change le mode. Un mode personnel s'appuie sur Simple : ni Littéral ni Amusant ne s'appliquent alors.
    /// Un identifiant inconnu est ignoré.
    pub fn set_mode_choice(&mut self, choice: &str) {
        if let Some(mode) = RewriteMode::from_raw(choice) {
            self.rewrite_mode = mode;
            self.custom_mode_id = None;
        } else if let Some(id) = modes::parse_id(Some(&Value::String(choice.to_string()))) {
            if self.custom_modes.iter().any(|m| m.id == id) {
                self.rewrite_mode = RewriteMode::Simple;
                self.custom_mode_id = Some(id);
            }
        }
    }

    /// Le mode choisi par l'utilisateur, dans la page comme dans le menu de l'icône : change le mode et rallume la mise au propre
    /// (comme `selectMode` et « Utiliser ce mode » dans Scribe). Faux, sans rien changer, pour un identifiant inconnu.
    pub fn pick_mode(&mut self, choice: &str) -> bool {
        let mut next = self.clone();
        next.set_mode_choice(choice);
        if next.mode_choice() != choice {
            return false;
        }
        next.cleanup_enabled = true;
        *self = next;
        true
    }
}

/// Valeur du son « aucun » dans les réglages.
pub const NO_SOUND: &str = "Aucun";
