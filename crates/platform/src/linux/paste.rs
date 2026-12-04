//! Collage : le texte va dans le presse-papiers (`arboard`, qui reste propriétaire de la sélection tant que l'appli tourne), Ctrl+V est envoyé
//! par XTest, puis l'ancien texte est remis (seulement du texte). Comme sous Windows, on attend que Maj, Ctrl et Alt soient relâchés : sinon
//! Ctrl+V arrive avec Maj et devient « coller sans mise en forme ».
//!
//! Limite : les terminaux collent avec Ctrl+Maj+V, pas Ctrl+V ; le texte y est dans le presse-papiers (« Copié, à coller… »).
//!
//! Lecture de la sélection (`selected_text`, `selection`) : Ctrl+C d'essai, sentinelle, lecture, remise (`selection_probe.rs`, route
//! recommandée de `docs/SELECTION_LINUX.md`). Jamais de Ctrl+C d'essai dans un terminal dont la fenêtre est vue (X11) ; sous Wayland la
//! fenêtre active est inconnue, la limite est notée dans le document.

use super::evdev::MODIFIER_KEYCODES;
use super::foreground::X11Foreground;
use super::x11;
use crate::apps::ForegroundApp;
use crate::chord::{chord_steps, key_keysyms, modifier_keysyms, KEYSYM_CONTROL_L, KEYSYM_RETURN};
use crate::paste::{PasteOutcome, Paster, SelectedRead, SelectedText, Selection, SHORTCUT_NOT_SENT};
use crate::selection_probe::{is_terminal_process, run_probe, wipe, Probe, ProbeWorld, COMMAND_WAITS, SELECTION_WAITS};
use arboard::{Clipboard, SetExtLinux};
use scriibe_core::shortcut::Shortcut;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{self, ConnectionExt as _};
use x11rb::protocol::xtest::ConnectionExt as _;

const KEYSYM_V: [u32; 2] = [0x76, 0x56];
const KEYSYM_C: [u32; 2] = [0x63, 0x43];

#[derive(Default)]
pub struct X11Paster {
    clipboard: Arc<Mutex<Option<Clipboard>>>,
    foreground: X11Foreground,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Le presse-papiers de cette appli, ouvert au premier besoin et gardé : sa fermeture rendrait le texte copié inaccessible.
fn with_clipboard<R>(slot: &Mutex<Option<Clipboard>>, f: impl FnOnce(&mut Clipboard) -> Result<R, String>) -> Result<R, String> {
    let mut slot = lock(slot);
    if slot.is_none() {
        *slot = Some(Clipboard::new().map_err(|e| format!("presse-papiers indisponible ({e})"))?);
    }
    f(slot.as_mut().expect("ouvert juste avant"))
}

fn write_text(slot: &Mutex<Option<Clipboard>>, text: &str) -> Result<(), String> {
    with_clipboard(slot, |c| c.set_text(text.to_string()).map_err(|e| format!("écriture dans le presse-papiers refusée ({e})")))
}

/// Comme `write_text`, mais le texte est marqué « ne pas garder » pour les gestionnaires d'historique du presse-papiers qui lisent cette
/// marque (`x-kde-passwordManagerHint`, que `arboard` pose). Un extrait peut être une adresse, un IBAN, une signature.
fn write_text_transient(slot: &Mutex<Option<Clipboard>>, text: &str) -> Result<(), String> {
    with_clipboard(slot, |c| {
        c.set().exclude_from_history().text(text.to_string()).map_err(|e| format!("écriture dans le presse-papiers refusée ({e})"))
    })
}

fn read_text(slot: &Mutex<Option<Clipboard>>) -> Option<String> {
    with_clipboard(slot, |c| c.get_text().map_err(|e| e.to_string())).ok()
}

/// Attend (au plus 0,3 s) que Maj, Ctrl et Alt soient relâchés.
fn wait_for_modifiers_released(conn: &impl Connection) {
    for _ in 0..30 {
        let held = conn.query_keymap().ok().and_then(|c| c.reply().ok()).is_some_and(|map| {
            MODIFIER_KEYCODES.iter().any(|code| map.keys.get((code / 8) as usize).is_some_and(|byte| byte & (1 << (code % 8)) != 0))
        });
        if !held {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Ctrl+V, avec les touches de la disposition en vigueur (« v » est où l'est la lettre, pas où le QWERTY la met). Sous Wayland, par le
/// portail `RemoteDesktop` de GNOME (`wayland.rs`) : le raccourci de dictée vient d'être relâché, on laisse 40 ms au bureau.
fn send_ctrl_v() -> Result<(), String> {
    send_keys(&[KEYSYM_CONTROL_L], &KEYSYM_V, "collage")
}

/// Ctrl+C, le Ctrl+C d'essai de la lecture de la sélection (même route que `send_ctrl_v`).
fn send_ctrl_c() -> Result<(), String> {
    send_keys(&[KEYSYM_CONTROL_L], &KEYSYM_C, "copie")
}

/// Des modificateurs plus une touche : par le portail sous Wayland, par XTest sous X11. `key` : les symboles de la touche (le premier qui a
/// une touche dans la disposition en vigueur ; le portail envoie le premier), `what` : le mot du message d'erreur. Commun au collage, à la
/// copie d'essai, aux raccourcis des commandes sur sélection et à Entrée.
fn send_keys(modifiers: &[u32], key: &[u32], what: &str) -> Result<(), String> {
    if super::wayland::is_wayland() {
        std::thread::sleep(Duration::from_millis(40));
        let first = *key.first().ok_or("touche introuvable")?;
        return super::wayland::send_chord_blocking(chord_steps(modifiers, first), what);
    }
    let (conn, root) = x11::connect()?;
    let mut modifier_codes = Vec::new();
    for symbol in modifiers {
        modifier_codes
            .push(x11::keycode_for(&conn, &[*symbol]).ok_or("touche de modification introuvable dans la disposition du clavier")?);
    }
    let key_code = x11::keycode_for(&conn, key).ok_or("touche introuvable dans la disposition du clavier")?;
    wait_for_modifiers_released(&conn);
    std::thread::sleep(Duration::from_millis(40));
    // Même ordre que pour le portail : modificateurs appuyés, touche, relâchée, modificateurs relâchés en sens inverse.
    let mut codes: Vec<(bool, u8)> = modifier_codes.iter().map(|c| (true, *c)).collect();
    codes.extend([(true, key_code), (false, key_code)]);
    codes.extend(modifier_codes.iter().rev().map(|c| (false, *c)));
    for (press, code) in codes {
        let kind = if press { xproto::KEY_PRESS_EVENT } else { xproto::KEY_RELEASE_EVENT };
        conn.xtest_fake_input(kind, code, 0, root, 0, 0, 0).map_err(|e| format!("{what} refusé par X11 ({e})"))?;
    }
    conn.flush().map_err(|e| e.to_string())?;
    // Une requête qui attend sa réponse : les événements sont partis quand elle revient.
    let _ = conn.get_input_focus().map_err(|e| e.to_string())?.reply();
    Ok(())
}

/// Le monde réel de la sonde de la sélection (`selection_probe`) : presse-papiers de l'appli (`arboard`), Ctrl+C par le portail ou XTest,
/// fenêtre active par X11 (inconnue sous Wayland).
struct RealWorld<'a> {
    clipboard: &'a Mutex<Option<Clipboard>>,
    foreground: &'a X11Foreground,
}

impl ProbeWorld for RealWorld<'_> {
    fn foreground_is_terminal(&mut self) -> bool {
        self.foreground.current().id.as_deref().is_some_and(is_terminal_process)
    }
    fn read_text(&mut self) -> Option<String> {
        read_text(self.clipboard)
    }
    fn write_sentinel(&mut self, sentinel: &str) -> Result<(), String> {
        write_text_transient(self.clipboard, sentinel)
    }
    fn write_text(&mut self, text: &str) -> Result<(), String> {
        write_text(self.clipboard, text)
    }
    fn clear(&mut self) {
        drop(with_clipboard(self.clipboard, |c| c.clear().map_err(|e| e.to_string())));
    }
    fn send_copy(&mut self) -> Result<(), String> {
        send_ctrl_c()
    }
    fn sleep(&mut self, wait: Duration) {
        std::thread::sleep(wait);
    }
}

impl Paster for X11Paster {
    /// Vrai sous X11 comme sous Wayland : la route (Ctrl+C d'essai, sentinelle, lecture, remise) a été vérifiée le 04/12 sur GNOME Wayland
    /// (`docs/SELECTION_LINUX.md`) ; le portail `RemoteDesktop` (Wayland) ou XTest (X11) envoie la touche.
    fn reads_selection(&self) -> bool {
        true
    }

    fn selection(&self) -> Selection {
        match run_probe(&mut RealWorld { clipboard: &self.clipboard, foreground: &self.foreground }, &SELECTION_WAITS) {
            Probe::Copied(text) => {
                let length = text.as_ref().map_or(0, |t| t.chars().count());
                wipe(text);
                if length > 0 {
                    Selection { active: true, report: format!("active (Ctrl+C d'essai, {length} signes)") }
                } else {
                    Selection { active: false, report: "aucune (Ctrl+C d'essai)".into() }
                }
            }
            Probe::Nothing => Selection { active: false, report: "aucune (Ctrl+C d'essai)".into() },
            Probe::Unreadable(why) => Selection { active: false, report: format!("inconnue ({})", why.reason()) },
        }
    }

    fn selected_text(&self) -> SelectedRead {
        // Pour une commande vocale (déjà reconnue) on attend plus longtemps : une appli lente qui copie après le délai laisserait la
        // sélection dans le presse-papiers.
        match run_probe(&mut RealWorld { clipboard: &self.clipboard, foreground: &self.foreground }, &COMMAND_WAITS) {
            Probe::Copied(Some(text)) if !text.is_empty() => SelectedRead::Text(SelectedText::new(text)),
            Probe::Copied(other) => {
                wipe(other);
                SelectedRead::NoSelection
            }
            Probe::Nothing => SelectedRead::NoSelection,
            Probe::Unreadable(why) => SelectedRead::Unreadable(why),
        }
    }

    /// Gras, italique, souligné, « Mes commandes » : le raccourci de l'appli active, avec Ctrl (⌘ se lit Ctrl, comme sous Windows). La
    /// sélection reste telle quelle. Même route que le collage : portail `RemoteDesktop` sous Wayland, XTest sous X11.
    fn press_shortcut(&self, shortcut: &Shortcut) -> Result<(), &'static str> {
        let key = key_keysyms(shortcut.key)?;
        send_keys(&modifier_keysyms(shortcut), &key, "raccourci").map_err(|_| SHORTCUT_NOT_SENT)
    }

    /// Entrée (un saut de ligne que le collage n'a pas rendu).
    fn press_return(&self) -> bool {
        let sent = send_keys(&[], &[KEYSYM_RETURN], "Entrée").is_ok();
        std::thread::sleep(Duration::from_millis(30));
        sent
    }

    fn copy(&self, text: &str) -> bool {
        write_text(&self.clipboard, text).is_ok()
    }

    fn paste(&self, text: &str, restore_clipboard: bool) -> PasteOutcome {
        self.paste_with(text, restore_clipboard, false)
    }

    fn paste_transient(&self, text: &str) -> PasteOutcome {
        self.paste_with(text, true, true)
    }
}

impl X11Paster {
    /// Le collage. `transient` (les extraits) : le texte est marqué « ne pas garder » et un presse-papiers qui était vide est vidé à la
    /// remise (l'extrait ne reste pas dedans).
    fn paste_with(&self, text: &str, restore_clipboard: bool, transient: bool) -> PasteOutcome {
        let saved = if restore_clipboard { read_text(&self.clipboard) } else { None };
        let written = if transient { write_text_transient(&self.clipboard, text) } else { write_text(&self.clipboard, text) };
        if let Err(e) = written {
            return PasteOutcome::CopiedOnly(e);
        }
        if let Err(e) = send_ctrl_v() {
            return PasteOutcome::CopiedOnly(e);
        }
        if restore_clipboard {
            // En arrière-plan : la dictée suivante n'attend pas. 1,5 s : une appli lente doit avoir lu la dictée avant qu'on remette
            // l'ancien contenu ; si autre chose a été copié entre-temps, on n'y touche pas.
            let slot = self.clipboard.clone();
            let ours = text.to_string();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1500));
                if read_text(&slot).as_deref() == Some(ours.as_str()) {
                    match saved {
                        Some(saved) => drop(write_text(&slot, &saved)),
                        None if transient => drop(with_clipboard(&slot, |c| c.clear().map_err(|e| e.to_string()))),
                        None => {}
                    }
                }
            });
        }
        PasteOutcome::Pasted
    }
}
