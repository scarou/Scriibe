//! Lecture de la sélection par un Ctrl+C d'essai, version Linux (`docs/SELECTION_LINUX.md`, route recommandée) : même principe que
//! Windows et macOS, donc un seul comportement sur les trois systèmes.
//!
//! 1. Sauver le texte du presse-papiers, y écrire une **sentinelle** (marquée « ne pas garder »).
//! 2. Envoyer Ctrl+C à l'appli active.
//! 3. Relire : **sentinelle inchangée = pas de sélection** ; sinon le texte lu est la sélection.
//! 4. Remettre l'original (texte seulement), sauf si autre chose a été copié entre-temps.
//!
//! Cette partie est pure (le monde réel est derrière `ProbeWorld`) : elle est testée partout avec un faux presse-papiers. Les actes
//! réels (`arboard`, portail `RemoteDesktop`, XTest) sont dans `linux/paste.rs`.

// Seul Linux s'en sert ; les essais la jouent sur tous les systèmes.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use crate::paste::Unreadable;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Le résultat d'un Ctrl+C d'essai.
#[derive(Debug, PartialEq, Eq)]
pub enum Probe {
    /// L'appli a copié ce texte (`None` : elle a copié autre chose que du texte).
    Copied(Option<String>),
    /// L'appli n'a rien copié dans le délai : rien n'est sélectionné.
    Nothing,
    Unreadable(Unreadable),
}

/// Ce que la sonde fait du monde extérieur.
pub trait ProbeWorld {
    /// La fenêtre active est-elle un terminal ? Un Ctrl+C y interrompt le programme au lieu de copier : jamais de Ctrl+C d'essai dedans.
    fn foreground_is_terminal(&mut self) -> bool;
    /// Le texte du presse-papiers (`None` : vide, ou autre chose que du texte).
    fn read_text(&mut self) -> Option<String>;
    /// Écrit la sentinelle, marquée « ne pas garder » pour les historiques du presse-papiers.
    fn write_sentinel(&mut self, sentinel: &str) -> Result<(), String>;
    /// Remet un texte dans le presse-papiers.
    fn write_text(&mut self, text: &str) -> Result<(), String>;
    /// Vide le presse-papiers.
    fn clear(&mut self);
    /// Attend que Maj, Ctrl et Alt soient relâchés, puis envoie Ctrl+C.
    fn send_copy(&mut self) -> Result<(), String>;
    fn sleep(&mut self, wait: Duration);
}

/// Délai d'une lecture pour la décision « remplacer ou non » (`selection`), faite à chaque dictée : court, une seule lecture.
pub const SELECTION_WAITS: [Duration; 1] = [Duration::from_millis(150)];
/// Délais pour une commande vocale (`selected_text`), comptés depuis le Ctrl+C : une appli lente ou un gros texte laisserait sinon la
/// sélection dans le presse-papiers. La sonde du 04/12 a lu à 150 ms ; 400 et 1000 ms sont les relances.
pub const COMMAND_WAITS: [Duration; 3] = [Duration::from_millis(150), Duration::from_millis(400), Duration::from_millis(1000)];

/// Les processus (`/proc/<pid>/comm`, en minuscules, tronqués à 15 signes par le noyau) des terminaux courants. Seulement ceux dont la
/// fenêtre est vue (X11) : sous Wayland la fenêtre active des autres applis est inconnue (limite notée dans `docs/SELECTION_LINUX.md`).
const TERMINAL_PREFIXES: [&str; 21] = [
    "gnome-terminal",
    "xterm",
    "uxterm",
    "konsole",
    "alacritty",
    "kitty",
    "wezterm",
    "tilix",
    "terminator",
    "xfce4-terminal",
    "lxterminal",
    "mate-terminal",
    "qterminal",
    "ptyxis",
    "terminology",
    "guake",
    "yakuake",
    "sakura",
    "urxvt",
    "rxvt",
    "cool-retro-term",
];
/// Noms courts, trop proches d'autres programmes pour une comparaison par préfixe.
const TERMINAL_NAMES: [&str; 5] = ["st", "kgx", "hyper", "foot", "footclient"];

/// Ce processus est-il un terminal ? (`id` de `AppInfo` : le nom de l'exécutable, en minuscules.)
pub fn is_terminal_process(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    TERMINAL_NAMES.contains(&name.as_str()) || TERMINAL_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// Une sentinelle propre à chaque essai : un texte copié par une appli ne peut pas lui être égal.
fn new_sentinel() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    format!("scriibe-sonde-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed))
}

/// Écrase un texte qui a contenu la sélection ou le presse-papiers avant de le laisser tomber.
pub fn wipe(text: Option<String>) {
    if let Some(text) = text {
        let mut bytes = text.into_bytes();
        bytes.fill(0);
        std::hint::black_box(&bytes);
    }
}

/// Remet le presse-papiers d'avant. S'il n'y en avait pas (ou pas de texte), on vide : mieux vaut le perdre que laisser la sélection ou la
/// sentinelle dedans.
fn restore(world: &mut impl ProbeWorld, before: &Option<String>) {
    match before {
        Some(saved) => drop(world.write_text(saved)),
        None => world.clear(),
    }
}

/// Sonde la sélection de l'appli active. `waits` : les instants (depuis le Ctrl+C) où le presse-papiers est relu, jusqu'au premier qui a
/// changé. Le presse-papiers d'avant est remis dans tous les cas (sauf si autre chose y a été copié entre-temps), avant de rendre la main.
pub fn run_probe(world: &mut impl ProbeWorld, waits: &[Duration]) -> Probe {
    if world.foreground_is_terminal() {
        return Probe::Unreadable(Unreadable::Failed);
    }
    let before = world.read_text();
    let sentinel = new_sentinel();
    if world.write_sentinel(&sentinel).is_err() {
        wipe(before);
        return Probe::Unreadable(Unreadable::Failed);
    }
    if world.send_copy().is_err() {
        restore(world, &before);
        wipe(before);
        return Probe::Unreadable(Unreadable::Failed);
    }
    let mut elapsed = Duration::ZERO;
    let mut last = Some(sentinel.clone());
    for at in waits {
        world.sleep(at.saturating_sub(elapsed));
        elapsed = *at;
        last = world.read_text();
        if last.as_deref().is_some_and(|text| text != sentinel) {
            break;
        }
    }
    let outcome = match last {
        // Sentinelle inchangée : rien n'a été copié. On ne remet l'original que si le presse-papiers est encore à nous.
        Some(text) if text == sentinel => {
            if world.read_text().as_deref() == Some(sentinel.as_str()) {
                restore(world, &before);
            }
            Probe::Nothing
        }
        // L'appli a copié du texte : c'est la sélection. Remise de l'original, sauf si autre chose a été copié depuis la lecture.
        Some(text) => {
            if world.read_text().as_deref() == Some(text.as_str()) {
                restore(world, &before);
            }
            Probe::Copied(Some(text))
        }
        // L'appli a pris le presse-papiers avec autre chose que du texte (ou la lecture a échoué) : pas de texte sélectionné.
        None => {
            restore(world, &before);
            Probe::Copied(None)
        }
    };
    wipe(before);
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un faux presse-papiers : le temps ne passe que quand on dort ; l'appli « copie » `copy_after` après le Ctrl+C.
    #[derive(Default)]
    struct Fake {
        terminal: bool,
        clipboard: Option<String>,
        /// `(délai, ce que l'appli y met)` : l'appli répond au Ctrl+C après ce délai.
        app_copies: Option<(Duration, Option<String>)>,
        refuse_copy_key: bool,
        refuse_sentinel: bool,
        now: Duration,
        copy_sent_at: Option<Duration>,
        sentinel_marked_transient: bool,
        /// Quelqu'un copie autre chose entre la lecture et la remise.
        user_copies_at_end: Option<String>,
        reads: usize,
    }

    impl Fake {
        fn with_clipboard(text: &str) -> Self {
            Self { clipboard: Some(text.into()), ..Self::default() }
        }
        fn app_copies_after(mut self, ms: u64, text: &str) -> Self {
            self.app_copies = Some((Duration::from_millis(ms), Some(text.into())));
            self
        }
        fn apply_app(&mut self) {
            if let (Some(sent), Some((delay, content))) = (self.copy_sent_at, self.app_copies.clone()) {
                if self.now >= sent + delay {
                    self.clipboard = content;
                    self.app_copies = None;
                }
            }
        }
    }

    impl ProbeWorld for Fake {
        fn foreground_is_terminal(&mut self) -> bool {
            self.terminal
        }
        fn read_text(&mut self) -> Option<String> {
            self.apply_app();
            self.reads += 1;
            if self.reads >= 3 {
                if let Some(other) = self.user_copies_at_end.take() {
                    self.clipboard = Some(other);
                }
            }
            self.clipboard.clone()
        }
        fn write_sentinel(&mut self, sentinel: &str) -> Result<(), String> {
            if self.refuse_sentinel {
                return Err("refusé".into());
            }
            self.sentinel_marked_transient = true;
            self.clipboard = Some(sentinel.into());
            Ok(())
        }
        fn write_text(&mut self, text: &str) -> Result<(), String> {
            self.clipboard = Some(text.into());
            Ok(())
        }
        fn clear(&mut self) {
            self.clipboard = None;
        }
        fn send_copy(&mut self) -> Result<(), String> {
            if self.refuse_copy_key {
                return Err("refusé".into());
            }
            self.copy_sent_at = Some(self.now);
            Ok(())
        }
        fn sleep(&mut self, wait: Duration) {
            self.now += wait;
        }
    }

    #[test]
    fn a_selection_is_read_and_the_clipboard_put_back() {
        let mut fake = Fake::with_clipboard("ORIGINE").app_copies_after(20, "Bonjour ceci est un test de sélection");
        let probe = run_probe(&mut fake, &SELECTION_WAITS);
        assert_eq!(probe, Probe::Copied(Some("Bonjour ceci est un test de sélection".into())));
        assert_eq!(fake.clipboard.as_deref(), Some("ORIGINE"));
        assert!(fake.sentinel_marked_transient);
    }

    #[test]
    fn an_unchanged_sentinel_means_no_selection_and_the_clipboard_is_put_back() {
        let mut fake = Fake::with_clipboard("ORIGINE");
        assert_eq!(run_probe(&mut fake, &SELECTION_WAITS), Probe::Nothing);
        assert_eq!(fake.clipboard.as_deref(), Some("ORIGINE"));
    }

    #[test]
    fn an_empty_clipboard_is_emptied_again_never_left_with_the_selection_or_the_sentinel() {
        let mut found = Fake::default().app_copies_after(10, "secret");
        assert_eq!(run_probe(&mut found, &SELECTION_WAITS), Probe::Copied(Some("secret".into())));
        assert_eq!(found.clipboard, None);
        let mut nothing = Fake::default();
        assert_eq!(run_probe(&mut nothing, &SELECTION_WAITS), Probe::Nothing);
        assert_eq!(nothing.clipboard, None);
    }

    #[test]
    fn a_slow_app_is_waited_for_by_a_command_but_not_by_the_automatic_check() {
        let slow = |fake: Fake| fake.app_copies_after(300, "lent");
        let mut automatic = slow(Fake::with_clipboard("ORIGINE"));
        assert_eq!(run_probe(&mut automatic, &SELECTION_WAITS), Probe::Nothing);
        let mut command = slow(Fake::with_clipboard("ORIGINE"));
        assert_eq!(run_probe(&mut command, &COMMAND_WAITS), Probe::Copied(Some("lent".into())));
        assert_eq!(command.clipboard.as_deref(), Some("ORIGINE"));
        // Une appli très lente (au-delà de 1 s) n'est plus attendue : pas de sélection.
        let mut too_slow = Fake::with_clipboard("ORIGINE").app_copies_after(1500, "trop lent");
        assert_eq!(run_probe(&mut too_slow, &COMMAND_WAITS), Probe::Nothing);
    }

    #[test]
    fn the_waits_are_counted_from_the_key_press_not_added_up() {
        let mut fake = Fake::with_clipboard("ORIGINE");
        run_probe(&mut fake, &COMMAND_WAITS);
        assert_eq!(fake.now, Duration::from_millis(1000));
    }

    #[test]
    fn a_terminal_is_never_probed() {
        let mut fake = Fake::with_clipboard("ORIGINE");
        fake.terminal = true;
        assert_eq!(run_probe(&mut fake, &SELECTION_WAITS), Probe::Unreadable(Unreadable::Failed));
        assert_eq!(fake.copy_sent_at, None, "pas de Ctrl+C dans un terminal : il interromprait le programme");
        assert_eq!(fake.clipboard.as_deref(), Some("ORIGINE"));
    }

    #[test]
    fn a_key_the_desktop_refuses_is_an_unreadable_selection_and_the_clipboard_is_put_back() {
        let mut fake = Fake::with_clipboard("ORIGINE");
        fake.refuse_copy_key = true;
        assert_eq!(run_probe(&mut fake, &SELECTION_WAITS), Probe::Unreadable(Unreadable::Failed));
        assert_eq!(fake.clipboard.as_deref(), Some("ORIGINE"));
    }

    #[test]
    fn an_unwritable_clipboard_is_an_unreadable_selection_without_any_key() {
        let mut fake = Fake::with_clipboard("ORIGINE");
        fake.refuse_sentinel = true;
        assert_eq!(run_probe(&mut fake, &SELECTION_WAITS), Probe::Unreadable(Unreadable::Failed));
        assert_eq!(fake.copy_sent_at, None);
    }

    #[test]
    fn something_copied_meanwhile_is_left_alone() {
        let mut fake = Fake::with_clipboard("ORIGINE").app_copies_after(10, "sélection");
        fake.user_copies_at_end = Some("copié entre-temps".into());
        let probe = run_probe(&mut fake, &SELECTION_WAITS);
        assert_eq!(probe, Probe::Copied(Some("sélection".into())));
        assert_eq!(fake.clipboard.as_deref(), Some("copié entre-temps"));
    }

    #[test]
    fn an_app_that_copies_something_else_than_text_is_no_selection_and_the_clipboard_is_put_back() {
        let mut fake = Fake::with_clipboard("ORIGINE");
        fake.app_copies = Some((Duration::from_millis(10), None));
        assert_eq!(run_probe(&mut fake, &SELECTION_WAITS), Probe::Copied(None));
        assert_eq!(fake.clipboard.as_deref(), Some("ORIGINE"));
    }

    #[test]
    fn two_probes_never_share_a_sentinel() {
        assert_ne!(new_sentinel(), new_sentinel());
    }

    #[test]
    fn the_usual_terminals_are_recognised_and_other_apps_are_not() {
        for terminal in ["gnome-terminal-", "xterm", "konsole", "alacritty", "kitty", "foot", "st", "kgx", "Tilix"] {
            assert!(is_terminal_process(terminal), "{terminal}");
        }
        for app in ["gedit", "firefox", "soffice.bin", "code", "chrome", "stremio", "steam", "footnote"] {
            assert!(!is_terminal_process(app), "{app}");
        }
    }
}
