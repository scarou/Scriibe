//! L'assistant de premier lancement : d'après la machine mesurée, il propose la chaîne (transcription, mise au propre) et dit ce qu'il
//! faut installer. Les temps annoncés sont ceux **mesurés** sur le portable de test (S03, petits échantillons) ; ce qui n'a pas été
//! mesuré est dit tel quel.

use scriibe_core::offline;
use scriibe_core::settings::{AppSettings, CleanupEngine, DictationLanguage, TranscriptionEngine};
use scriibe_platform::machine::MachineInfo;
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    /// Temps après le relâchement, tel que mesuré (ou « pas encore mesuré »).
    pub timing: &'static str,
    pub measured: bool,
    pub transcription: TranscriptionEngine,
    pub cleanup: CleanupEngine,
    /// Les éléments de la page Installation dont la chaîne a besoin.
    pub needs: &'static [&'static str],
    /// Une clé d'API est nécessaire.
    pub needs_key: Option<&'static str>,
}

const CHAINS: [Chain; 5] = [
    Chain {
        id: "mac-apple",
        title: "Tout sur ce Mac, avec la mise au propre",
        detail: "Whisper + un petit modèle de mise au propre (llama.cpp, sur la puce du Mac). Ta voix et ton texte restent sur ce Mac, rien n'est envoyé sur Internet.",
        timing: "pas encore mesuré sur une puce Apple",
        measured: false,
        transcription: TranscriptionEngine::Whisper,
        cleanup: CleanupEngine::LlamaCpp,
        // Les modèles dépendent de la mémoire du Mac : voir `needs_for`.
        needs: &["whisper-server", "whisper-base", "llama-server", "qwen-1.5b"],
        needs_key: None,
    },
    Chain {
        id: "gpu",
        title: "Tout sur cet ordinateur, avec sa carte graphique",
        detail: "Whisper « small » + Qwen 2.5 3 B sur la carte graphique (llama.cpp). Sans doute plus rapide et plus juste que sur le processeur.",
        timing: "pas encore mesuré sur une carte de cette classe",
        measured: false,
        transcription: TranscriptionEngine::Whisper,
        cleanup: CleanupEngine::LlamaCpp,
        needs: &["whisper-server", "whisper-small", "llama-vulkan", "qwen-3b"],
        needs_key: None,
    },
    Chain {
        id: "local-raw",
        title: "Tout sur cet ordinateur, sans mise au propre",
        detail: "Whisper seul : le texte est collé tel que transcrit (signes dictés, dictionnaire et typographie appliqués). Aucun compte ; ta voix et ton texte restent sur l'ordinateur.",
        timing: "2,3 à 3,1 s (mesuré sur un portable à 4 cœurs sans carte graphique)",
        measured: true,
        transcription: TranscriptionEngine::Whisper,
        cleanup: CleanupEngine::None,
        needs: &["whisper-server", "whisper-base"],
        needs_key: None,
    },
    Chain {
        id: "local-small-model",
        title: "Tout sur cet ordinateur, avec un petit modèle de mise au propre",
        detail: "Whisper + Qwen 2.5 1,5 B (llama.cpp). Ta voix et ton texte restent sur l'ordinateur, mais un petit modèle garde parfois les « euh » et peut changer un mot.",
        timing: "4 à 6 s (mesuré sur un portable à 4 cœurs sans carte graphique) ; 15 à 45 s pour la première dictée après une libération du modèle",
        measured: true,
        transcription: TranscriptionEngine::Whisper,
        cleanup: CleanupEngine::LlamaCpp,
        needs: &["whisper-server", "whisper-base", "llama-server", "qwen-1.5b"],
        needs_key: None,
    },
    Chain {
        id: "cloud-cleanup",
        title: "En dépannage : Whisper sur cet ordinateur + mise au propre OpenRouter (cloud)",
        detail: "Pour un ordinateur trop lent pour la mise au propre locale. La voix reste sur l'ordinateur ; seul le texte transcrit part au cloud pour être mis au propre (service payant, clé nécessaire).",
        timing: "3,2 à 3,9 s après le relâchement (mesuré sur un portable à 4 cœurs sans carte graphique)",
        measured: true,
        transcription: TranscriptionEngine::Whisper,
        cleanup: CleanupEngine::OpenRouter,
        needs: &["whisper-server", "whisper-base"],
        needs_key: Some("openrouter"),
    },
];

impl Chain {
    /// La chaîne envoie-t-elle quelque chose hors de l'ordinateur (Deepgram, OpenRouter) ?
    pub fn online(&self) -> bool {
        !self.transcription.caps().local || self.cleanup == CleanupEngine::OpenRouter
    }
}

/// Hors ligne strict coché : une chaîne en ligne est refusée, avec le même message que dans Réglages → Moteurs (décision de l'auteur du
/// 03/12 : griser aussi les chaînes en ligne de l'assistant).
pub fn offline_refusal(chain: &Chain, settings: &AppSettings) -> Option<&'static str> {
    if !settings.strict_offline {
        None
    } else if !chain.transcription.caps().local {
        Some(offline::DEEPGRAM)
    } else if chain.cleanup == CleanupEngine::OpenRouter {
        Some(offline::OPENROUTER)
    } else {
        None
    }
}

pub fn chain(id: &str) -> Option<&'static Chain> {
    CHAINS.iter().find(|c| c.id == id)
}

/// La chaîne conseillée : le local d'abord. Une vraie carte graphique → la chaîne locale accélérée ; sinon Whisper `base` sans mise au
/// propre (les mesures de S03). La mise au propre en ligne n'est jamais conseillée d'office : c'est un dépannage, qu'on choisit.
pub fn recommended(machine: &MachineInfo) -> &'static str {
    recommended_on(machine, apple_silicon())
}

/// Un Mac à puce Apple ? (Les cartes graphiques ne sont pas mesurées sur Mac : sans cette règle, il serait traité comme un PC sans carte
/// et perdrait la mise au propre, alors que Metal fait tourner un petit modèle vite.)
pub fn apple_silicon() -> bool {
    cfg!(all(target_os = "macos", target_arch = "aarch64"))
}

/// [`recommended`], la puce Apple étant donnée (testable sur n'importe quel système).
pub fn recommended_on(machine: &MachineInfo, apple: bool) -> &'static str {
    if apple {
        "mac-apple"
    } else if machine.has_capable_gpu() {
        "gpu"
    } else {
        "local-raw"
    }
}

/// Les chaînes à montrer : sans vraie carte graphique, celle qui l'exige n'est pas proposée ; la chaîne du Mac n'est que pour la puce Apple.
pub fn offered(machine: &MachineInfo) -> Vec<&'static Chain> {
    offered_on(machine, apple_silicon())
}

pub fn offered_on(machine: &MachineInfo, apple: bool) -> Vec<&'static Chain> {
    let mut chains: Vec<&'static Chain> =
        CHAINS.iter().filter(|c| (c.id != "gpu" || machine.has_capable_gpu()) && (c.id != "mac-apple" || apple)).collect();
    // Sur un Mac à puce Apple, la chaîne du Mac passe d'abord et celle « sans mise au propre » n'est plus qu'un choix parmi les autres.
    chains.sort_by_key(|c| c.id != recommended_on(machine, apple));
    chains
}

/// Mémoire à partir de laquelle un Mac prend Gemma 4 E4B (≈ 6 Go relevés à l'écran) et Whisper `turbo` : en dessous, avec le navigateur
/// ouvert, c'est trop juste.
pub const MAC_BIG_MODELS_MIN_RAM_GB: f64 = 16.0;

pub fn machine_json(machine: &MachineInfo) -> Value {
    json!({
        "physical_cores": machine.physical_cores,
        "logical_cores": machine.logical_cores,
        "ram_gb": (machine.ram_gb() * 10.0).round() / 10.0,
        "gpus_known": machine.gpus_known,
        "gpus": machine.gpus.iter().map(|g| json!({
            "name": g.name,
            "vram_gb": g.vram_bytes.map(|v| (v as f64 / 1_073_741_824.0 * 10.0).round() / 10.0),
            "integrated": g.is_integrated(),
            "capable": g.is_capable(),
        })).collect::<Vec<_>>(),
        "capable_gpu": machine.has_capable_gpu(),
    })
}

/// Titre et détail montrés. Sous Linux, aucun llama.cpp pour carte graphique n'est proposé (version processeur seulement) : la chaîne
/// « gpu » ne doit pas promettre une carte graphique qui ne servira pas.
fn texts(chain: &Chain, linux: bool) -> (&'static str, &'static str) {
    if linux && chain.id == "gpu" {
        return (LINUX_GPU_TITLE, LINUX_GPU_DETAIL);
    }
    (chain.title, chain.detail)
}

const LINUX_GPU_TITLE: &str = "Tout sur cet ordinateur, avec un modèle de mise au propre plus gros";
const LINUX_GPU_DETAIL: &str = "Whisper « small » + Qwen 2.5 3 B sur le processeur (llama.cpp : sous Linux, la carte graphique n'est pas utilisée). Sans doute plus juste que le petit modèle, mais plus lent.";

/// Le modèle Whisper à installer selon le niveau de la machine (les chaînes disent « base » ou « small » ; ce niveau les remplace) :
/// « turbo » quand la machine suit (vraie carte graphique, 12 Go de mémoire, 6 cœurs physiques : le cas du bêta-testeur, i7 à 8 cœurs,
/// 16 Go, GTX 1650 4 Go), « small » pour la chaîne à carte graphique sur une machine plus juste, « small q8_0 » pour un PC **sans**
/// vraie carte graphique (C15 : 9,3 s en médiane pour 10 à 25 s sur le portable de test, moitié moins d'erreurs que « base »), « base »
/// sinon : le Mac et le PC à carte graphique ne changent pas (mesures de S03 pour base).
///
/// `mac` est donné (testable sur n'importe quel système) : sur un Mac, les cartes graphiques ne sont pas détectées, « sans carte
/// graphique » n'y veut rien dire, quelle que soit la chaîne.
fn whisper_model_need_on(machine: &MachineInfo, chain: &Chain, mac: bool) -> &'static str {
    if chain.id == "mac-apple" {
        return if machine.ram_gb() >= MAC_BIG_MODELS_MIN_RAM_GB { "whisper-turbo" } else { "whisper-base" };
    }
    if machine.has_capable_gpu() && machine.ram_gb() >= TURBO_MIN_RAM_GB && machine.physical_cores >= TURBO_MIN_CORES {
        "whisper-turbo"
    } else if chain.id == "gpu" {
        "whisper-small"
    } else if !mac && !machine.has_capable_gpu() {
        "whisper-small-q8"
    } else {
        "whisper-base"
    }
}

/// Le délai annoncé : celui de la chaîne, sauf quand la machine reçoit « small q8_0 » (C15) : le délai de la chaîne a été mesuré avec
/// « base ». Seule la transcription est mesurée avec ce modèle ; le reste est dit « pas encore remesuré ». Des textes entiers (un par
/// chaîne), pour que chacun ait sa traduction.
pub fn timing_for(machine: &MachineInfo, chain: &Chain) -> &'static str {
    timing_for_on(machine, chain, cfg!(target_os = "macos"))
}

fn timing_for_on(machine: &MachineInfo, chain: &Chain, mac: bool) -> &'static str {
    if whisper_model_need_on(machine, chain, mac) != "whisper-small-q8" {
        return chain.timing;
    }
    match chain.cleanup {
        CleanupEngine::None => TIMING_SMALL_Q8_RAW,
        CleanupEngine::LlamaCpp => TIMING_SMALL_Q8_LOCAL,
        _ => TIMING_SMALL_Q8_CLOUD,
    }
}

const TIMING_SMALL_Q8_RAW: &str = "transcription seule : 9,3 s en médiane pour une dictée de 10 à 25 s (mesuré sur un portable à 4 cœurs sans carte graphique, Whisper « small » quantifié)";
const TIMING_SMALL_Q8_LOCAL: &str = "transcription : 9,3 s en médiane pour une dictée de 10 à 25 s (mesuré sur un portable à 4 cœurs sans carte graphique, Whisper « small » quantifié), plus la mise au propre locale (pas encore remesurée avec ce modèle) ; 15 à 45 s pour la première dictée après une libération du modèle";
const TIMING_SMALL_Q8_CLOUD: &str = "transcription : 9,3 s en médiane pour une dictée de 10 à 25 s (mesuré sur un portable à 4 cœurs sans carte graphique, Whisper « small » quantifié), plus la mise au propre en ligne (pas encore remesurée avec ce modèle)";

const TURBO_MIN_RAM_GB: f64 = 12.0;
const TURBO_MIN_CORES: usize = 6;

/// Les éléments à installer pour cette chaîne sur cette machine (le modèle Whisper suit le niveau de la machine).
pub fn needs_for(machine: &MachineInfo, chain: &Chain) -> Vec<&'static str> {
    needs_for_on(machine, chain, cfg!(target_os = "macos"))
}

fn needs_for_on(machine: &MachineInfo, chain: &Chain, mac: bool) -> Vec<&'static str> {
    chain
        .needs
        .iter()
        .map(|n| {
            if n.starts_with("whisper-") && !n.starts_with("whisper-server") {
                whisper_model_need_on(machine, chain, mac)
            } else if chain.id == "mac-apple" && *n == "qwen-1.5b" && machine.ram_gb() >= MAC_BIG_MODELS_MIN_RAM_GB {
                "gemma-4-e4b"
            } else {
                n
            }
        })
        .collect()
}

pub fn chain_json(chain: &Chain, machine: &MachineInfo) -> Value {
    let (title, detail) = texts(chain, cfg!(target_os = "linux"));
    json!({
        "id": chain.id, "title": title, "detail": detail, "timing": timing_for(machine, chain), "measured": chain.measured,
        "needs": needs_for(machine, chain).into_iter().map(for_this_system).collect::<Vec<_>>(), "needs_key": chain.needs_key,
        "online": chain.online(),
    })
}

/// La langue de dictée d'un premier lancement : « es » quand la langue du système est l'espagnol (Windows en espagnol : « fr »
/// donnait des transcriptions en français d'une voix espagnole ; consignes et signes espagnols sans rien régler), « multi » quand elle
/// n'est ni le français, ni l'anglais, ni l'espagnol. `None` : on ne change rien (langue inconnue, « C »).
pub fn first_launch_language(system: &str) -> Option<DictationLanguage> {
    let code: String = system.trim().to_lowercase().chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    match code.as_str() {
        "" | "c" | "posix" | "fr" | "en" => None,
        "es" => Some(DictationLanguage::ES),
        _ => Some(DictationLanguage::MULTI),
    }
}

/// Ce que l'ordinateur a déjà pour transcrire.
#[derive(Debug, Clone, Copy)]
pub struct Installed {
    pub whisper_binary: bool,
    pub whisper_model: bool,
    pub deepgram_key: bool,
}

/// Ce qui empêche de terminer l'assistant : pas de moteur de transcription utilisable (décision de l'auteur du 02/12). Un moteur en ligne
/// avec sa clé suffit ; sinon Whisper doit avoir son programme et un modèle.
pub fn unfinished(settings: &AppSettings, have: Installed) -> Option<&'static str> {
    // Hors ligne strict : Deepgram, même avec sa clé, ne transcrira pas ; l'assistant ne se termine pas dessus.
    if let Some(refusal) = offline::transcription_refusal(settings) {
        return Some(refusal);
    }
    if !settings.transcription_engine.caps().local {
        return if have.deepgram_key {
            None
        } else {
            Some("Il manque la clé du moteur en ligne (Deepgram) : enregistre-la dans Profil, ou choisis une chaîne Whisper sur cet ordinateur.")
        };
    }
    match (have.whisper_binary, have.whisper_model) {
        (true, true) => None,
        (false, true) => Some("Il manque le moteur de transcription (whisper-server) : installe-le dans {page:engines}."),
        (true, false) => Some("Il manque un modèle de transcription : installe-en un dans {page:engines}."),
        (false, false) => Some("Il manque le moteur et un modèle de transcription : installe-les dans {page:engines}."),
    }
}

/// Pourquoi ce moteur de transcription n'est pas utilisable maintenant (une phrase simple, traduite par la page), ou `None` : prêt. Se lit
/// sur les capacités : un moteur hors de l'ordinateur est refusé en hors ligne strict, sinon il lui faut sa clé ; un moteur local, son
/// programme et un modèle. Ne contient jamais la clé, ni une partie de la clé.
pub fn engine_unavailable(settings: &AppSettings, engine: TranscriptionEngine, have: Installed) -> Option<&'static str> {
    let caps = engine.caps();
    if settings.strict_offline && !caps.local {
        return Some(offline::DEEPGRAM);
    }
    if !caps.local {
        return (!have.deepgram_key).then_some("Il manque la clé de ce moteur en ligne : enregistre-la dans Profil.");
    }
    match (have.whisper_binary, have.whisper_model) {
        (true, true) => None,
        (false, true) => Some("Il manque le moteur de transcription (whisper-server) : installe-le dans {page:engines}."),
        (true, false) => Some("Il manque un modèle de transcription : installe-en un dans {page:engines}."),
        (false, false) => Some("Il manque le moteur et un modèle de transcription : installe-les dans {page:engines}."),
    }
}

/// Les programmes des chaînes sont nommés comme sous Windows ; chaque système a les siens au catalogue (`downloads::offered`). Pas de
/// llama.cpp Vulkan hors de Windows : la version processeur sous Linux, Metal sur Mac (programmes du Mac au catalogue depuis le lot 3,
/// plus de Homebrew).
fn for_this_system(need: &'static str) -> &'static str {
    for_system(need, crate::web::catalog::System::current())
}

fn for_system(need: &'static str, system: crate::web::catalog::System) -> &'static str {
    use crate::web::catalog::System;
    match (system, need) {
        (System::Mac, "whisper-server") => "whisper-server-mac",
        (System::Mac, "llama-server" | "llama-vulkan") => "llama-server-mac",
        (System::Linux, "whisper-server") => "whisper-server-linux",
        (System::Linux, "llama-server" | "llama-vulkan") => "llama-server-linux",
        _ => need,
    }
}

/// Les éléments à installer pour cette chaîne, nommés comme au catalogue de **ce** système, programmes d'abord puis modèles (l'accueil
/// les installe dans cet ordre : « Tout installer »).
pub fn catalog_needs(machine: &MachineInfo, chain: &Chain) -> Vec<&'static str> {
    catalog_needs_on(machine, chain, crate::web::catalog::System::current())
}

pub fn catalog_needs_on(machine: &MachineInfo, chain: &Chain, system: crate::web::catalog::System) -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = needs_for(machine, chain).into_iter().map(|n| for_system(n, system)).collect();
    // Tri stable : les programmes (« whisper-server… », « llama-… ») avant les modèles, l'ordre de la chaîne gardé dans chaque groupe.
    ids.sort_by_key(|id| crate::web::catalog::item(id).is_none_or(|i| i.kind != "program"));
    ids
}

/// Applique la chaîne aux réglages (les moteurs ; les modèles gardent « automatique ») et, au premier lancement, la langue de dictée
/// d'après celle du système. L'assistant n'est marqué comme passé que par `unfinished` (voir `web::assistant_apply`).
pub fn apply(chain: &Chain, settings: &mut AppSettings, system_language: &str) {
    settings.transcription_engine = chain.transcription;
    settings.cleanup_engine = chain.cleanup;
    if !settings.setup_done {
        if let Some(language) = first_launch_language(system_language) {
            settings.language = language;
        }
    }
}

/// `setupDone` après l'application d'une chaîne : l'Accueil (`finish` faux) n'y touche pas.
pub fn setup_done_after_apply(current: bool, finish: bool, missing: bool) -> bool {
    if finish {
        !missing
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scriibe_platform::machine::Gpu;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn machine(gpus: Vec<Gpu>) -> MachineInfo {
        MachineInfo { physical_cores: 4, logical_cores: 8, ram_bytes: 16 * GIB, gpus, gpus_known: true }
    }

    fn gpu(name: &str, gb: u64) -> Gpu {
        Gpu { name: name.into(), vram_bytes: Some(gb * GIB) }
    }

    #[test]
    fn the_test_laptop_without_a_real_card_gets_the_measured_chains() {
        let laptop = machine(vec![gpu("AMD Radeon (TM) 500 Series", 2), gpu("Intel(R) UHD Graphics 620", 1)]);
        assert_eq!(recommended_on(&laptop, false), "local-raw");
        let ids: Vec<&str> = offered_on(&laptop, false).iter().map(|c| c.id).collect();
        assert_eq!(ids, ["local-raw", "local-small-model", "cloud-cleanup"], "le local d'abord, l'en ligne en dépannage, à la fin");
        assert!(offered_on(&laptop, false).iter().all(|c| c.id != "gpu"), "pas de chaîne pour carte graphique sans vraie carte");
        assert!(offered_on(&laptop, false).iter().all(|c| c.measured));
    }

    #[test]
    fn a_machine_with_a_real_card_is_offered_the_accelerated_chain_first_and_told_it_is_not_measured() {
        let desktop = machine(vec![gpu("NVIDIA GeForce RTX 3060", 12)]);
        assert_eq!(recommended_on(&desktop, false), "gpu");
        assert_eq!(offered_on(&desktop, false).first().map(|c| c.id), Some("gpu"));
        assert_eq!(offered_on(&desktop, false).last().map(|c| c.id), Some("cloud-cleanup"));
        assert_eq!(offered_on(&desktop, false).len(), 4);
        assert!(!chain("gpu").unwrap().measured);
    }

    #[test]
    fn on_linux_the_gpu_chain_does_not_promise_a_graphics_card() {
        let gpu_chain = chain("gpu").unwrap();
        let (title, detail) = texts(gpu_chain, true);
        assert!(!title.contains("carte graphique") || title.contains("pas"), "{title}");
        assert!(detail.contains("processeur") && detail.contains("pas utilisée"), "{detail}");
        assert_eq!(texts(gpu_chain, false), (gpu_chain.title, gpu_chain.detail), "ailleurs : texte d'origine");
        assert_eq!(texts(chain("local-raw").unwrap(), true).0, chain("local-raw").unwrap().title);
    }

    #[test]
    fn applying_a_chain_sets_the_engines_but_leaves_the_assistant_open() {
        let mut settings = AppSettings::default();
        assert!(!settings.setup_done);
        apply(chain("local-raw").unwrap(), &mut settings, "fr-FR");
        assert_eq!(
            (settings.transcription_engine, settings.cleanup_engine, settings.setup_done),
            (TranscriptionEngine::Whisper, CleanupEngine::None, false)
        );
        apply(chain("cloud-cleanup").unwrap(), &mut settings, "fr-FR");
        assert_eq!(settings.cleanup_engine, CleanupEngine::OpenRouter);
        assert!(chain("inconnue").is_none());
    }

    #[test]
    fn a_system_in_spanish_gets_the_spanish_language_at_first_launch_only() {
        // espagnol-009 : `es-ES`, `es_MX.UTF-8` → `es` ; `de-DE` → `multi` ; `fr` → rien.
        for system in ["es-ES", "es_ES.UTF-8", "es_MX.UTF-8", "es"] {
            let mut settings = AppSettings::default();
            apply(chain("local-raw").unwrap(), &mut settings, system);
            assert_eq!(settings.language, DictationLanguage::ES, "{system}");
        }
        for system in ["pt-BR", "de_DE", "de-DE"] {
            let mut settings = AppSettings::default();
            apply(chain("local-raw").unwrap(), &mut settings, system);
            assert_eq!(settings.language, DictationLanguage::MULTI, "{system}");
        }
        for system in ["fr-FR", "fr_FR.UTF-8", "en-US", "en_GB.UTF-8", "", "C", "POSIX"] {
            let mut settings = AppSettings::default();
            apply(chain("local-raw").unwrap(), &mut settings, system);
            assert_eq!(settings.language, DictationLanguage::FR, "{system} : rien ne change");
        }
        let mut chosen = AppSettings { language: DictationLanguage::EN, setup_done: true, ..AppSettings::default() };
        apply(chain("local-raw").unwrap(), &mut chosen, "es-ES");
        assert_eq!(chosen.language, DictationLanguage::EN, "le choix de la personne n'est jamais écrasé après le premier lancement");
    }

    /// Premier contact, P8 : un Mac à puce Apple (cartes graphiques non mesurées) reçoit la mise au propre locale ; Gemma 4 E4B et Whisper
    /// `turbo` à partir de 16 Go, sinon Qwen 2.5 1,5 B et Whisper `base`.
    #[test]
    fn an_apple_silicon_mac_is_recommended_local_clean_up_sized_by_its_memory() {
        let mac = |gb: u64| MachineInfo { physical_cores: 8, logical_cores: 8, ram_bytes: gb * GIB, gpus: vec![], gpus_known: false };
        for gb in [8, 16, 24] {
            assert_eq!(recommended_on(&mac(gb), true), "mac-apple", "{gb} Go");
            assert_eq!(offered_on(&mac(gb), true).first().map(|c| c.id), Some("mac-apple"));
        }
        let chain = chain("mac-apple").unwrap();
        assert_eq!(needs_for(&mac(8), chain), ["whisper-server", "whisper-base", "llama-server", "qwen-1.5b"]);
        assert_eq!(needs_for(&mac(16), chain), ["whisper-server", "whisper-turbo", "llama-server", "gemma-4-e4b"]);
        assert_eq!(needs_for(&mac(24), chain), ["whisper-server", "whisper-turbo", "llama-server", "gemma-4-e4b"]);
        assert!(!chain.online());
        // Hors d'un Mac à puce Apple : la chaîne n'est ni conseillée ni proposée, les autres systèmes ne changent pas.
        assert_ne!(recommended_on(&mac(16), false), "mac-apple");
        assert!(offered_on(&mac(16), false).iter().all(|c| c.id != "mac-apple"));
    }

    #[test]
    fn the_testers_machine_gets_the_turbo_model() {
        // i7-11700F (8 cœurs physiques), 16 Go, GTX 1650 4 Go.
        let tester = MachineInfo {
            physical_cores: 8,
            logical_cores: 16,
            ram_bytes: 16 * GIB,
            gpus: vec![gpu("NVIDIA GeForce GTX 1650", 4)],
            gpus_known: true,
        };
        for id in ["gpu", "local-raw", "local-small-model", "cloud-cleanup"] {
            assert!(needs_for_on(&tester, chain(id).unwrap(), false).contains(&"whisper-turbo"), "{id}");
            assert!(
                !needs_for_on(&tester, chain(id).unwrap(), false).iter().any(|n| ["whisper-base", "whisper-small"].contains(n)),
                "{id}"
            );
        }
        assert_eq!(recommended_on(&tester, false), "gpu");
        // Une carte annoncée à 4095 Mo (4 Go moins un peu) reste une vraie carte.
        let slightly_under = MachineInfo {
            gpus: vec![Gpu { name: "NVIDIA GeForce GTX 1650".into(), vram_bytes: Some(4095 * 1024 * 1024) }],
            ..tester.clone()
        };
        assert!(slightly_under.has_capable_gpu());
        // Peu de mémoire : on ne promet pas turbo.
        let little_ram = MachineInfo { ram_bytes: 8 * GIB, ..tester.clone() };
        assert!(needs_for_on(&little_ram, chain("gpu").unwrap(), false).contains(&"whisper-small"));
        let laptop = machine(vec![gpu("Intel(R) UHD Graphics 620", 1)]);
        // C15 : un PC sans vraie carte graphique reçoit small q8_0 dans les chaînes locales ; la chaîne à carte graphique garde small.
        for id in ["local-raw", "local-small-model", "cloud-cleanup"] {
            let needs = needs_for_on(&laptop, chain(id).unwrap(), false);
            assert!(needs.contains(&"whisper-small-q8") && !needs.contains(&"whisper-base"), "{id} : {needs:?}");
        }
        assert!(needs_for_on(&laptop, chain("gpu").unwrap(), false).contains(&"whisper-small"));
        // Un PC avec une vraie carte graphique mais trop juste pour turbo garde base hors de la chaîne à carte graphique.
        let small_gpu_pc = MachineInfo { physical_cores: 4, ram_bytes: 8 * GIB, ..machine(vec![gpu("NVIDIA GeForce GTX 1650", 4)]) };
        assert!(needs_for_on(&small_gpu_pc, chain("local-raw").unwrap(), false).contains(&"whisper-base"));
        assert!(needs_for_on(&small_gpu_pc, chain("gpu").unwrap(), false).contains(&"whisper-small"));
        // Le Mac ne change pas (8 Go : base ; 16 Go : turbo), même sans carte graphique détectée.
        let mac = |gb: u64| MachineInfo { physical_cores: 8, logical_cores: 8, ram_bytes: gb * GIB, gpus: vec![], gpus_known: false };
        assert!(needs_for_on(&mac(8), chain("mac-apple").unwrap(), true).contains(&"whisper-base"));
        // Un Mac à puce Apple garde base dans les trois autres chaînes aussi (relecture C15), et les délais de la chaîne.
        for id in ["local-raw", "local-small-model", "cloud-cleanup"] {
            let c = chain(id).unwrap();
            assert!(needs_for_on(&mac(16), c, true).contains(&"whisper-base"), "{id}");
            assert_eq!(timing_for_on(&mac(16), c, true), c.timing, "{id}");
        }
        // Les délais annoncés suivent le modèle : mesurés avec small q8_0 sur le portable, sinon ceux de la chaîne.
        assert!(timing_for_on(&laptop, chain("local-raw").unwrap(), false).contains("9,3 s"));
        assert!(timing_for_on(&laptop, chain("local-small-model").unwrap(), false).contains("pas encore remesurée"));
        assert_eq!(timing_for_on(&small_gpu_pc, chain("local-raw").unwrap(), false), chain("local-raw").unwrap().timing);
        assert_eq!(timing_for_on(&mac(8), chain("mac-apple").unwrap(), true), chain("mac-apple").unwrap().timing);
    }

    #[test]
    fn finishing_is_refused_without_an_engine_and_a_model_unless_an_online_engine_has_its_key() {
        let whisper = AppSettings { transcription_engine: TranscriptionEngine::Whisper, ..AppSettings::default() };
        let have = |whisper_binary, whisper_model, deepgram_key| Installed { whisper_binary, whisper_model, deepgram_key };
        assert!(unfinished(&whisper, have(false, false, false)).unwrap().contains("moteur et un modèle"));
        assert!(unfinished(&whisper, have(false, true, false)).unwrap().contains("whisper-server"));
        assert!(unfinished(&whisper, have(true, false, false)).unwrap().contains("modèle"));
        assert_eq!(unfinished(&whisper, have(true, true, false)), None);
        let online = AppSettings { transcription_engine: TranscriptionEngine::Deepgram, ..AppSettings::default() };
        assert!(unfinished(&online, have(false, false, false)).unwrap().contains("clé"));
        assert_eq!(unfinished(&online, have(false, false, true)), None, "moteur en ligne avec clé : accepté sans moteur local");
    }

    #[test]
    fn in_strict_offline_the_online_chain_is_refused_and_deepgram_does_not_finish() {
        let strict = AppSettings { strict_offline: true, ..AppSettings::default() };
        let cloud = chain("cloud-cleanup").unwrap();
        assert!(cloud.online());
        assert_eq!(offline_refusal(cloud, &strict), Some(offline::OPENROUTER));
        assert_eq!(offline_refusal(cloud, &AppSettings::default()), None, "option décochée : rien ne change");
        for local in ["gpu", "local-raw", "local-small-model"] {
            assert!(!chain(local).unwrap().online());
            assert_eq!(offline_refusal(chain(local).unwrap(), &strict), None, "{local}");
        }
        let have = Installed { whisper_binary: false, whisper_model: false, deepgram_key: true };
        let online = AppSettings { transcription_engine: TranscriptionEngine::Deepgram, strict_offline: true, ..AppSettings::default() };
        assert_eq!(unfinished(&online, have), Some(offline::DEEPGRAM), "Deepgram avec sa clé ne termine pas en hors ligne strict");
    }

    #[test]
    fn every_need_is_a_real_download() {
        let ids: Vec<&str> = crate::web::download_ids();
        for c in CHAINS.iter() {
            for need in c.needs {
                assert!(ids.contains(need), "{} : {need} n'existe pas dans la page Installation", c.id);
                let need = for_this_system(need);
                assert!(crate::web::downloads::offered(need), "{} : {need} n'est pas proposé sur ce système", c.id);
            }
        }
    }

    /// Premier contact, P7 : sur chaque système, la liste de l'accueil ne contient que des éléments du catalogue de ce système, programmes
    /// d'abord ; sur Mac, les programmes sont ceux du Mac (et non les noms de Windows).
    #[test]
    fn the_welcome_list_is_made_of_this_systems_catalog_items_programs_first() {
        use crate::web::catalog::{item, offered_on, System};
        let mac = MachineInfo { physical_cores: 8, logical_cores: 8, ram_bytes: 16 * GIB, gpus: vec![], gpus_known: false };
        let pc = machine(vec![gpu("NVIDIA GeForce RTX 3060", 12)]);
        for (system, machine) in [(System::Mac, &mac), (System::Windows, &pc), (System::Linux, &pc)] {
            for c in CHAINS.iter().filter(|c| c.id != "mac-apple" || system == System::Mac) {
                let ids = catalog_needs_on(machine, c, system);
                assert_eq!(ids.len(), c.needs.len(), "{} sur {system:?}", c.id);
                for id in &ids {
                    assert!(offered_on(id, system), "{} sur {system:?} : {id} n'est pas au catalogue de ce système", c.id);
                }
                let kinds: Vec<bool> = ids.iter().map(|id| item(id).unwrap().kind == "program").collect();
                assert!(kinds.windows(2).all(|w| w[0] >= w[1]), "{} sur {system:?} : programmes d'abord : {ids:?}", c.id);
            }
        }
        let mac_chain = chain("mac-apple").unwrap();
        assert_eq!(
            catalog_needs_on(&mac, mac_chain, System::Mac),
            ["whisper-server-mac", "llama-server-mac", "whisper-turbo", "gemma-4-e4b"]
        );
    }

    #[test]
    fn the_first_launch_screens_never_close_themselves_on_apply() {
        assert!(!setup_done_after_apply(false, false, false), "moteur et Whisper présents : l'Accueil reste ouvert");
        assert!(setup_done_after_apply(false, true, false));
        assert!(!setup_done_after_apply(true, true, true));
    }
}
