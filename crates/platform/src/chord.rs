//! Les touches d'un raccourci sous Linux : la suite d'appuis et de relâchements (modificateurs, lettre) que le portail `RemoteDesktop`
//! (Wayland) ou XTest (X11) rejouent. Pure, donc testée sur tous les systèmes ; l'envoi réel est dans `linux/`.

// Seul Linux s'en sert ; les essais la jouent sur tous les systèmes.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use crate::paste::SHORTCUT_KEY_UNKNOWN;
use scriibe_core::shortcut::Shortcut;

pub const KEYSYM_CONTROL_L: u32 = 0xFFE3;
pub const KEYSYM_SHIFT_L: u32 = 0xFFE1;
pub const KEYSYM_ALT_L: u32 = 0xFFE9;
pub const KEYSYM_RETURN: u32 = 0xFF0D;

/// Un appui (`true`) ou un relâchement (`false`) d'un symbole de touche.
pub type Step = (u32, bool);

/// Appuie les modificateurs dans l'ordre, la touche, la relâche, puis relâche les modificateurs en sens inverse.
pub fn chord_steps(modifiers: &[u32], key: u32) -> Vec<Step> {
    let mut steps: Vec<Step> = modifiers.iter().map(|m| (*m, true)).collect();
    steps.push((key, true));
    steps.push((key, false));
    steps.extend(modifiers.iter().rev().map(|m| (*m, false)));
    steps
}

/// Les modificateurs d'un raccourci : ⌘ n'existe pas hors Mac et se lit Ctrl, comme sous Windows.
pub fn modifier_keysyms(shortcut: &Shortcut) -> Vec<u32> {
    let mut modifiers = Vec::new();
    if shortcut.control || shortcut.command {
        modifiers.push(KEYSYM_CONTROL_L);
    }
    if shortcut.alt {
        modifiers.push(KEYSYM_ALT_L);
    }
    if shortcut.shift {
        modifiers.push(KEYSYM_SHIFT_L);
    }
    modifiers
}

/// Les symboles de la lettre ou du chiffre d'un raccourci (minuscule d'abord, puis majuscule : `a`–`z`, `0`–`9` ont le code ASCII pour symbole).
pub fn key_keysyms(key: char) -> Result<Vec<u32>, &'static str> {
    if key.is_ascii_lowercase() {
        Ok(vec![key as u32, key.to_ascii_uppercase() as u32])
    } else if key.is_ascii_digit() {
        Ok(vec![key as u32])
    } else {
        Err(SHORTCUT_KEY_UNKNOWN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shortcut(text: &str) -> Shortcut {
        Shortcut::parse_for(text, false).expect(text)
    }

    #[test]
    fn a_chord_presses_in_order_and_releases_in_reverse() {
        assert_eq!(
            chord_steps(&[KEYSYM_CONTROL_L, KEYSYM_SHIFT_L], 0x75),
            vec![
                (KEYSYM_CONTROL_L, true),
                (KEYSYM_SHIFT_L, true),
                (0x75, true),
                (0x75, false),
                (KEYSYM_SHIFT_L, false),
                (KEYSYM_CONTROL_L, false)
            ]
        );
        assert_eq!(chord_steps(&[], KEYSYM_RETURN), vec![(KEYSYM_RETURN, true), (KEYSYM_RETURN, false)]);
    }

    #[test]
    fn mod_is_ctrl_and_command_reads_as_ctrl_like_windows() {
        assert_eq!(modifier_keysyms(&shortcut("Mod+B")), vec![KEYSYM_CONTROL_L]);
        let mut command = shortcut("Ctrl+B");
        command.control = false;
        command.command = true;
        assert_eq!(modifier_keysyms(&command), vec![KEYSYM_CONTROL_L]);
        assert_eq!(modifier_keysyms(&shortcut("Ctrl+Alt+Maj+U")), vec![KEYSYM_CONTROL_L, KEYSYM_ALT_L, KEYSYM_SHIFT_L]);
    }

    #[test]
    fn bold_italic_underline_and_custom_shortcuts_have_their_keys() {
        for (text, key) in [("Mod+B", 'b'), ("Mod+I", 'i'), ("Mod+U", 'u'), ("Ctrl+Maj+7", '7')] {
            let shortcut = shortcut(text);
            assert_eq!(shortcut.key, key);
            let syms = key_keysyms(shortcut.key).unwrap();
            assert_eq!(syms[0], key as u32);
            assert_eq!(syms.len(), if key.is_ascii_digit() { 1 } else { 2 });
        }
    }

    #[test]
    fn a_key_other_than_a_letter_or_digit_is_refused() {
        assert_eq!(key_keysyms('é'), Err(SHORTCUT_KEY_UNKNOWN));
        assert_eq!(key_keysyms('B'), Err(SHORTCUT_KEY_UNKNOWN));
    }
}
