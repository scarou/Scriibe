//! Faux du système pour tester le chef d'orchestre sans clavier, micro ni fenêtre : ils notent ce qu'on leur demande.

use crate::apps::{AppInfo, ForegroundApp};
use crate::audio::{wav, LevelListener, Recorder, Recording, StartInfo};
use crate::indicator::{Failure, Indicator, IndicatorState};
use crate::media::MediaControl;
use crate::paste::{PasteOutcome, Paster};
use crate::sounds::Sounds;
use crate::storage::{ConfigSource, HistorySink};
use scriibe_core::dictionary::UserDictionary;
use scriibe_core::history::Dictation;
use scriibe_core::microphone::{MicLevel, Microphone};
use scriibe_core::settings::AppSettings;
use scriibe_engines::runtime::{KeyKind, Secrets};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Un micro simulé : rend la prise qu'on lui a préparée.
pub struct FakeRecorder {
    state: Mutex<RecorderState>,
}

struct RecorderState {
    next: Recording,
    fail: Option<String>,
    trace: String,
    started: Vec<String>,
    stops: usize,
    open: bool,
    loudest: f32,
    listener: Option<LevelListener>,
}

impl Default for FakeRecorder {
    fn default() -> Self {
        Self::speaking(2.0, 0.05)
    }
}

impl FakeRecorder {
    /// Une prise de `duration` secondes dont la fenêtre la plus forte vaut `level`.
    pub fn speaking(duration: f64, level: f32) -> Self {
        let samples = vec![0i16; (duration * 16_000.0) as usize];
        Self {
            state: Mutex::new(RecorderState {
                next: Recording { wav: wav(&samples), duration, level, gain: 1.0 },
                fail: None,
                trace: String::new(),
                started: Vec::new(),
                stops: 0,
                open: false,
                loudest: level,
                listener: None,
            }),
        }
    }

    pub fn set_recording(&self, duration: f64, level: f32) {
        let mut s = lock(&self.state);
        s.next = Recording { wav: wav(&vec![0i16; (duration * 16_000.0) as usize]), duration, level, gain: 1.0 };
        s.loudest = level;
    }

    /// La trace que la prochaine ouverture rendra au journal (`Recorder::open_failure_trace`).
    pub fn set_open_failure_trace(&self, trace: &str) {
        lock(&self.state).trace = trace.to_string();
    }

    pub fn fail_to_start(&self, message: &str) {
        lock(&self.state).fail = Some(message.to_string());
    }

    pub fn starts(&self) -> Vec<String> {
        lock(&self.state).started.clone()
    }

    pub fn stops(&self) -> usize {
        lock(&self.state).stops
    }

    pub fn is_open(&self) -> bool {
        lock(&self.state).open
    }

    /// Envoie un niveau au vumètre, comme le ferait le fil du micro.
    pub fn emit_level(&self, level: f32) {
        let listener = lock(&self.state).listener.clone();
        if let Some(listener) = listener {
            listener(level);
        }
    }
}

impl Recorder for FakeRecorder {
    fn microphones(&self) -> Vec<Microphone> {
        Vec::new()
    }

    fn start(&self, microphone_uid: &str) -> Result<StartInfo, String> {
        let mut s = lock(&self.state);
        if let Some(message) = &s.fail {
            return Err(message.clone());
        }
        s.started.push(microphone_uid.to_string());
        s.open = true;
        Ok(StartInfo { description: "micro simulé, 16000 Hz, 1 canal(aux)".into(), fallback: None })
    }

    fn stop(&self) -> Recording {
        let mut s = lock(&self.state);
        s.open = false;
        s.stops += 1;
        s.next.clone()
    }

    fn loudest_so_far(&self) -> f32 {
        lock(&self.state).loudest
    }

    fn input_description(&self) -> String {
        "micro simulé".into()
    }

    fn open_failure_trace(&self) -> String {
        std::mem::take(&mut lock(&self.state).trace)
    }

    fn set_level_listener(&self, listener: Option<LevelListener>) {
        lock(&self.state).listener = listener;
    }
}

/// Ce que `FakePaster::selected_text` rend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeSelected {
    NoSelection,
    Text(String),
    Unreadable(crate::paste::Unreadable),
}

pub struct FakePaster {
    pasted: Mutex<Vec<(String, bool)>>,
    outcome: Mutex<PasteOutcome>,
    selection: Mutex<bool>,
    selected: Mutex<FakeSelected>,
    shortcuts: Mutex<Vec<String>>,
    shortcut_error: Mutex<Option<&'static str>>,
    opened: Mutex<Vec<String>>,
    transient: Mutex<Vec<String>>,
    open_error: Mutex<Option<&'static str>>,
    installed: Mutex<Vec<String>>,
    opened_apps: Mutex<Vec<String>>,
    reads: std::sync::atomic::AtomicUsize,
    copied: Mutex<Vec<String>>,
    copied_transient: Mutex<Vec<String>>,
    copy_fails: std::sync::atomic::AtomicBool,
    reads_selection: std::sync::atomic::AtomicBool,
    origin: Mutex<Option<crate::paste::Origin>>,
    focus_error: Mutex<Option<&'static str>>,
    origin_lost: std::sync::atomic::AtomicBool,
    focused: Mutex<Vec<crate::paste::Origin>>,
}

impl Default for FakePaster {
    fn default() -> Self {
        Self {
            pasted: Mutex::new(Vec::new()),
            outcome: Mutex::new(PasteOutcome::Pasted),
            selection: Mutex::new(false),
            selected: Mutex::new(FakeSelected::NoSelection),
            shortcuts: Mutex::new(Vec::new()),
            shortcut_error: Mutex::new(None),
            opened: Mutex::new(Vec::new()),
            transient: Mutex::new(Vec::new()),
            open_error: Mutex::new(None),
            installed: Mutex::new(Vec::new()),
            opened_apps: Mutex::new(Vec::new()),
            reads: std::sync::atomic::AtomicUsize::new(0),
            copied: Mutex::new(Vec::new()),
            copied_transient: Mutex::new(Vec::new()),
            copy_fails: std::sync::atomic::AtomicBool::new(false),
            reads_selection: std::sync::atomic::AtomicBool::new(true),
            origin: Mutex::new(None),
            focus_error: Mutex::new(None),
            origin_lost: std::sync::atomic::AtomicBool::new(false),
            focused: Mutex::new(Vec::new()),
        }
    }
}

impl FakePaster {
    pub fn pasted(&self) -> Vec<(String, bool)> {
        lock(&self.pasted).clone()
    }

    /// Les textes collés par `paste_transient` (les extraits) : jamais mêlés à `pasted`, qui n'a que les collages ordinaires.
    pub fn pasted_transient(&self) -> Vec<String> {
        lock(&self.transient).clone()
    }

    pub fn set_outcome(&self, outcome: PasteOutcome) {
        *lock(&self.outcome) = outcome;
    }

    /// Fait croire qu'un texte est sélectionné dans l'appli active.
    pub fn set_selection(&self, active: bool) {
        *lock(&self.selection) = active;
    }

    /// Ce que la lecture du texte sélectionné (commande vocale) rendra.
    pub fn set_selected(&self, selected: FakeSelected) {
        *lock(&self.selected) = selected;
    }

    /// Les raccourcis appuyés (sous leur forme lue : « Ctrl+B », « ⌘B »…).
    pub fn shortcuts(&self) -> Vec<String> {
        lock(&self.shortcuts).clone()
    }

    /// Fait échouer les prochains raccourcis avec cette raison.
    pub fn set_shortcut_error(&self, error: Option<&'static str>) {
        *lock(&self.shortcut_error) = error;
    }

    /// Les adresses « ouvertes » (celles que la vraie fonction d'ouverture contrôlée aurait lancées : les autres sont refusées comme elle).
    pub fn opened(&self) -> Vec<String> {
        lock(&self.opened).clone()
    }

    /// Fait échouer les prochaines ouvertures avec cette raison.
    pub fn set_open_error(&self, error: Option<&'static str>) {
        *lock(&self.open_error) = error;
    }

    /// Les applications « installées » (la liste fraîche que la vraie fonction relit à chaque lancement) : les autres sont refusées.
    pub fn set_installed_apps(&self, ids: &[&str]) {
        *lock(&self.installed) = ids.iter().map(|id| (*id).to_string()).collect();
    }

    /// Les applications « ouvertes » (celles que la vraie fonction aurait lancées : une application hors de la liste est refusée).
    pub fn opened_apps(&self) -> Vec<String> {
        lock(&self.opened_apps).clone()
    }

    /// Les textes mis dans le presse-papiers sans être collés (`copy`).
    pub fn copied(&self) -> Vec<String> {
        lock(&self.copied).clone()
    }

    /// Les textes mis dans le presse-papiers sans être collés, marqués « ne pas garder » (`copy_transient`).
    pub fn copied_transient(&self) -> Vec<String> {
        lock(&self.copied_transient).clone()
    }

    /// Fait échouer `copy` et `copy_transient` (presse-papiers refusé).
    pub fn fail_copy(&self) {
        self.copy_fails.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// Fait croire que le système sait (vrai, par défaut : Mac et Windows) ou ne sait pas (Linux) lire la sélection.
    pub fn set_reads_selection(&self, reads: bool) {
        self.reads_selection.store(reads, std::sync::atomic::Ordering::SeqCst);
    }

    /// L'appli que `capture_origin` rendra (aucune par défaut : le système ne sait pas).
    pub fn set_origin(&self, origin: Option<crate::paste::Origin>) {
        *lock(&self.origin) = origin;
    }

    /// Fait échouer les prochains retours à l'appli d'origine avec cette raison.
    /// L'appli d'origine n'est plus au premier plan au moment du collage, même après `focus_origin`.
    pub fn set_origin_lost(&self, lost: bool) {
        self.origin_lost.store(lost, std::sync::atomic::Ordering::SeqCst);
    }
    pub fn set_focus_error(&self, error: Option<&'static str>) {
        *lock(&self.focus_error) = error;
    }

    /// Les applis ramenées au premier plan par `focus_origin`.
    pub fn focused(&self) -> Vec<crate::paste::Origin> {
        lock(&self.focused).clone()
    }

    /// Combien de fois la lecture du texte sélectionné a été demandée (une dictée ordinaire ne doit jamais la demander).
    pub fn selected_reads(&self) -> usize {
        self.reads.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Paster for FakePaster {
    fn press_shortcut(&self, shortcut: &scriibe_core::shortcut::Shortcut) -> Result<(), &'static str> {
        if let Some(error) = *lock(&self.shortcut_error) {
            return Err(error);
        }
        lock(&self.shortcuts).push(shortcut.to_string());
        Ok(())
    }

    fn reads_selection(&self) -> bool {
        self.reads_selection.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn capture_origin(&self) -> Option<crate::paste::Origin> {
        lock(&self.origin).clone()
    }

    fn focus_origin(&self, origin: &crate::paste::Origin) -> Result<(), &'static str> {
        if let Some(error) = *lock(&self.focus_error) {
            return Err(error);
        }
        lock(&self.focused).push(origin.clone());
        Ok(())
    }

    fn origin_is_front(&self, _origin: &crate::paste::Origin) -> bool {
        !self.origin_lost.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn copy(&self, text: &str) -> bool {
        if self.copy_fails.load(std::sync::atomic::Ordering::SeqCst) {
            return false;
        }
        lock(&self.copied).push(text.to_string());
        true
    }

    fn copy_transient(&self, text: &str) -> bool {
        if self.copy_fails.load(std::sync::atomic::Ordering::SeqCst) {
            return false;
        }
        lock(&self.copied_transient).push(text.to_string());
        true
    }

    fn selected_text(&self) -> crate::paste::SelectedRead {
        self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        match lock(&self.selected).clone() {
            FakeSelected::NoSelection => crate::paste::SelectedRead::NoSelection,
            FakeSelected::Text(t) => crate::paste::SelectedRead::Text(crate::paste::SelectedText::new(t)),
            FakeSelected::Unreadable(u) => crate::paste::SelectedRead::Unreadable(u),
        }
    }

    fn selection(&self) -> crate::paste::Selection {
        crate::paste::Selection { active: *lock(&self.selection), report: String::new() }
    }

    // Même contrôle que la vraie fonction (`open::open_address`), sans rien lancer.
    fn open_address(&self, url: &str) -> Result<(), &'static str> {
        if !scriibe_core::web_search::is_openable(url) {
            return Err(crate::open::ADDRESS_REFUSED);
        }
        if let Some(error) = *lock(&self.open_error) {
            return Err(error);
        }
        lock(&self.opened).push(url.to_string());
        Ok(())
    }

    // Même contrôle que la vraie fonction (`installed_apps::launch_app`) : seule une application de la liste fraîche s'ouvre.
    fn open_app(&self, app_id: &str) -> Result<(), &'static str> {
        if !lock(&self.installed).iter().any(|id| id == app_id) {
            return Err(crate::installed_apps::APP_NOT_FOUND);
        }
        if let Some(error) = *lock(&self.open_error) {
            return Err(error);
        }
        lock(&self.opened_apps).push(app_id.to_string());
        Ok(())
    }

    fn press_return(&self) -> bool {
        lock(&self.shortcuts).push("Entrée".to_string());
        true
    }

    fn paste(&self, text: &str, restore_clipboard: bool) -> PasteOutcome {
        lock(&self.pasted).push((text.to_string(), restore_clipboard));
        lock(&self.outcome).clone()
    }

    fn paste_transient(&self, text: &str) -> PasteOutcome {
        lock(&self.transient).push(text.to_string());
        lock(&self.outcome).clone()
    }
}

#[derive(Default)]
pub struct FakeMedia {
    calls: Mutex<Vec<String>>,
}

impl FakeMedia {
    pub fn calls(&self) -> Vec<String> {
        lock(&self.calls).clone()
    }
}

impl MediaControl for FakeMedia {
    fn pause_if_playing(&self, enabled: bool) {
        lock(&self.calls).push(format!("pause({enabled})"));
    }

    fn resume_if_paused(&self) {
        lock(&self.calls).push("resume".into());
    }
}

/// L'appli active, que les tests peuvent changer en cours de route.
pub struct FakeApps(Mutex<AppInfo>, std::sync::atomic::AtomicBool);

impl FakeApps {
    pub fn new(app: AppInfo) -> Self {
        Self(Mutex::new(app), std::sync::atomic::AtomicBool::new(true))
    }

    /// Simule un système qui ne sait pas dire l'appli au premier plan (Wayland).
    pub fn set_blind(&self) {
        self.1.store(false, std::sync::atomic::Ordering::SeqCst);
    }

    /// Fait passer une autre appli au premier plan.
    pub fn set(&self, app: AppInfo) {
        *lock(&self.0) = app;
    }
}

impl Default for FakeApps {
    fn default() -> Self {
        Self::new(AppInfo { name: "Bloc-notes".into(), id: Some("notepad".into()) })
    }
}

impl ForegroundApp for FakeApps {
    fn current(&self) -> AppInfo {
        lock(&self.0).clone()
    }

    fn can_tell(&self) -> bool {
        self.1.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// Note les états montrés, dans l'ordre. Un `flash` s'écrit comme un `show` (sans attendre).
#[derive(Default)]
pub struct FakeIndicator {
    states: Mutex<Vec<IndicatorState>>,
    translation: Mutex<Vec<Option<String>>>,
    command: Mutex<Vec<bool>>,
    levels: Mutex<Vec<f32>>,
    mic: Mutex<Vec<MicLevel>>,
    failures: Mutex<Vec<Failure>>,
}

impl FakeIndicator {
    /// Les valeurs données à la marque « commande » de la pastille, dans l'ordre.
    pub fn commands(&self) -> Vec<bool> {
        lock(&self.command).clone()
    }

    /// Les erreurs qui devaient rester affichées (avec leur genre), dans l'ordre.
    pub fn failures(&self) -> Vec<Failure> {
        lock(&self.failures).clone()
    }

    pub fn states(&self) -> Vec<IndicatorState> {
        lock(&self.states).clone()
    }

    pub fn last(&self) -> Option<IndicatorState> {
        lock(&self.states).last().cloned()
    }

    pub fn translations(&self) -> Vec<Option<String>> {
        lock(&self.translation).clone()
    }

    pub fn levels(&self) -> Vec<f32> {
        lock(&self.levels).clone()
    }

    pub fn mic_levels(&self) -> Vec<MicLevel> {
        lock(&self.mic).clone()
    }
}

impl Indicator for FakeIndicator {
    fn show(&self, state: IndicatorState) {
        lock(&self.states).push(state);
    }

    fn set_translation(&self, language: Option<String>) {
        lock(&self.translation).push(language);
    }

    fn set_command(&self, on: bool) {
        lock(&self.command).push(on);
    }

    fn set_level(&self, level: f32) {
        lock(&self.levels).push(level);
    }

    fn set_mic_level(&self, level: MicLevel) {
        lock(&self.mic).push(level);
    }

    fn flash(&self, state: IndicatorState, _: f64) {
        lock(&self.states).push(state);
    }

    fn fail(&self, failure: Failure) {
        lock(&self.failures).push(failure.clone());
        lock(&self.states).push(IndicatorState::Message(failure.message));
    }
}

#[derive(Default)]
pub struct FakeSounds {
    played: Mutex<Vec<String>>,
}

impl FakeSounds {
    pub fn played(&self) -> Vec<String> {
        lock(&self.played).clone()
    }
}

impl Sounds for FakeSounds {
    fn play(&self, name: &str, _: f64) {
        lock(&self.played).push(name.to_string());
    }
}

#[derive(Default)]
pub struct MemoryHistory {
    items: Mutex<Vec<Dictation>>,
}

impl MemoryHistory {
    pub fn items(&self) -> Vec<Dictation> {
        lock(&self.items).clone()
    }
}

impl HistorySink for MemoryHistory {
    fn record(&self, dictation: Dictation) {
        lock(&self.items).push(dictation);
    }
}

/// Des clés fixes.
#[derive(Default)]
pub struct StaticSecrets(pub HashMap<String, String>);

impl StaticSecrets {
    pub fn with(kind: KeyKind, value: &str) -> Self {
        Self(HashMap::from([(crate::secrets::account_name(kind).to_string(), value.to_string())]))
    }
}

impl Secrets for StaticSecrets {
    fn get(&self, kind: KeyKind) -> Option<String> {
        self.0.get(crate::secrets::account_name(kind)).cloned()
    }
}

/// Des réglages et un dictionnaire qu'un test peut changer entre deux dictées.
pub struct FakeConfig {
    settings: Mutex<AppSettings>,
    dictionary: Mutex<UserDictionary>,
}

impl FakeConfig {
    pub fn new(settings: AppSettings) -> Self {
        Self { settings: Mutex::new(settings), dictionary: Mutex::new(UserDictionary::default()) }
    }

    pub fn change(&self, edit: impl FnOnce(&mut AppSettings)) {
        edit(&mut lock(&self.settings));
    }

    pub fn set_dictionary(&self, dictionary: UserDictionary) {
        *lock(&self.dictionary) = dictionary;
    }
}

impl ConfigSource for FakeConfig {
    fn settings(&self) -> AppSettings {
        lock(&self.settings).clone()
    }

    fn dictionary(&self) -> UserDictionary {
        lock(&self.dictionary).clone()
    }
}
