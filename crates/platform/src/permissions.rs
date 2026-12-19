//! Autorisations du système que Scriibe attend (premier contact, tâche 3c) : lues **sans rien demander** (aucune fenêtre du système ne
//! s'ouvre), relues par la page toutes les 2 s, avec le panneau exact des réglages du système à ouvrir.
//!
//! - macOS : micro, surveillance de l'entrée, accessibilité ;
//! - Windows : micro (« Confidentialité → Microphone ») ;
//! - Linux : rien à lire (les fenêtres de GNOME sous Wayland sont expliquées par la page, X11 : rien).
//!
//! Le code propre à un système est dans `macos/permissions.rs` et `windows/permissions.rs` ; ici, les types, les règles pures (testées
//! partout) et le choix du système.

use std::sync::OnceLock;

/// Ce que le système dit d'une autorisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grant {
    Granted,
    Denied,
    /// Jamais demandée (ou, sous Windows, jamais décidée).
    Undetermined,
    /// Le système n'a pas pu répondre : la page n'affiche ni ✔ ni refus.
    Unknown,
}

impl Grant {
    pub fn as_str(self) -> &'static str {
        match self {
            Grant::Granted => "granted",
            Grant::Denied => "denied",
            Grant::Undetermined => "undetermined",
            Grant::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Microphone,
    InputMonitoring,
    Accessibility,
}

impl Kind {
    /// L'identifiant échangé avec la page. La page ne donne jamais autre chose : le panneau à ouvrir vient d'ici.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Microphone => "microphone",
            Kind::InputMonitoring => "input-monitoring",
            Kind::Accessibility => "accessibility",
        }
    }

    pub fn from_id(id: &str) -> Option<Kind> {
        [Kind::Microphone, Kind::InputMonitoring, Kind::Accessibility].into_iter().find(|k| k.id() == id)
    }

    /// Une autorisation donnée **après** le lancement n'est pas prise en compte sans relance : la touche globale (surveillance de l'entrée)
    /// et le collage (accessibilité) sont branchés au démarrage. Le micro, lui, s'ouvre à chaque dictée.
    pub fn needs_restart_when_granted_later(self) -> bool {
        matches!(self, Kind::InputMonitoring | Kind::Accessibility)
    }
}

/// Les autorisations que ce système attend, dans l'ordre d'affichage.
pub fn kinds_here() -> &'static [Kind] {
    if cfg!(target_os = "macos") {
        &[Kind::Microphone, Kind::InputMonitoring, Kind::Accessibility]
    } else if cfg!(windows) {
        &[Kind::Microphone]
    } else {
        &[]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    pub grant: Grant,
}

/// Lit chaque autorisation attendue avec `read` (les tests passent un faux lecteur).
pub fn read_with(kinds: &[Kind], read: &dyn Fn(Kind) -> Grant) -> Vec<Entry> {
    kinds.iter().map(|&kind| Entry { kind, grant: read(kind) }).collect()
}

/// L'état réel, lu dans le système (lecture seule).
pub fn check() -> Vec<Entry> {
    read_with(kinds_here(), &read_here)
}

fn read_here(kind: Kind) -> Grant {
    #[cfg(target_os = "macos")]
    return match kind {
        Kind::Microphone => crate::macos::permissions::microphone(),
        Kind::InputMonitoring => crate::macos::permissions::input_monitoring(),
        Kind::Accessibility => crate::macos::permissions::accessibility(),
    };
    #[cfg(windows)]
    return match kind {
        Kind::Microphone => crate::windows::permissions::microphone(),
        _ => Grant::Unknown,
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = kind;
        Grant::Unknown
    }
}

static AT_LAUNCH: OnceLock<Vec<Entry>> = OnceLock::new();

/// À appeler une fois, **avant** de brancher la touche et le collage : retient l'état du lancement.
pub fn note_launch() {
    let _ = AT_LAUNCH.set(check());
}

/// L'état retenu au lancement (vide si `note_launch` n'a pas été appelée : jamais de relance proposée à tort).
pub fn at_launch(kind: Kind) -> Option<Grant> {
    AT_LAUNCH.get()?.iter().find(|e| e.kind == kind).map(|e| e.grant)
}

/// Faut-il proposer « Relancer Scriibe » pour cette autorisation ? Oui quand elle est accordée maintenant, ne l'était pas au lancement
/// et que le système ne la prend en compte qu'au démarrage.
pub fn needs_restart(kind: Kind, at_launch: Option<Grant>, now: Grant) -> bool {
    kind.needs_restart_when_granted_later() && now == Grant::Granted && at_launch.is_some_and(|before| before != Grant::Granted)
}

/// Le panneau de Réglages Système (adresse fixe, jamais construite depuis la page).
pub fn mac_settings_target(kind: Kind) -> &'static str {
    match kind {
        Kind::Microphone => "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
        Kind::InputMonitoring => "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
        Kind::Accessibility => "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
    }
}

/// Le panneau de Paramètres de Windows (seul le micro a un réglage).
pub fn windows_settings_target(kind: Kind) -> Option<&'static str> {
    (kind == Kind::Microphone).then_some("ms-settings:privacy-microphone")
}

/// Ouvre le réglage du système pour cette autorisation. Sans attendre ; un échec est un texte fixe.
pub fn open_settings(kind: Kind) -> Result<(), &'static str> {
    const FAILED: &str = "ouverture impossible";
    #[cfg(target_os = "macos")]
    return crate::open::run_launcher("open", &[mac_settings_target(kind)], FAILED);
    #[cfg(windows)]
    return windows_settings_target(kind).ok_or(FAILED).and_then(crate::open::shell_execute);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = kind;
        Err(FAILED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_names_a_permission_by_id_and_unknown_ids_are_refused() {
        for kind in [Kind::Microphone, Kind::InputMonitoring, Kind::Accessibility] {
            assert_eq!(Kind::from_id(kind.id()), Some(kind));
        }
        for refused in ["", "Microphone", "x-apple.systempreferences:", "../etc", "microphone ", "camera"] {
            assert_eq!(Kind::from_id(refused), None, "{refused:?}");
        }
    }

    #[test]
    fn each_system_expects_its_own_permissions() {
        let here = kinds_here();
        if cfg!(target_os = "macos") {
            assert_eq!(here, [Kind::Microphone, Kind::InputMonitoring, Kind::Accessibility]);
        } else if cfg!(windows) {
            assert_eq!(here, [Kind::Microphone]);
        } else {
            assert!(here.is_empty(), "Linux : rien à lire, la page explique les fenêtres de GNOME");
        }
    }

    #[test]
    fn a_fake_reader_gives_the_state_without_touching_the_system() {
        let read = |k: Kind| if k == Kind::Microphone { Grant::Granted } else { Grant::Denied };
        let all = [Kind::Microphone, Kind::InputMonitoring, Kind::Accessibility];
        let entries = read_with(&all, &read);
        assert_eq!(entries.iter().map(|e| e.grant).collect::<Vec<_>>(), [Grant::Granted, Grant::Denied, Grant::Denied]);
    }

    /// « Relancer Scriibe » : seulement pour une autorisation donnée après le lancement ET prise en compte au démarrage.
    #[test]
    fn restart_is_offered_only_for_a_permission_granted_after_launch_that_needs_it() {
        use Grant::*;
        for before in [Denied, Undetermined, Unknown] {
            assert!(needs_restart(Kind::InputMonitoring, Some(before), Granted), "{before:?}");
            assert!(needs_restart(Kind::Accessibility, Some(before), Granted), "{before:?}");
        }
        assert!(!needs_restart(Kind::InputMonitoring, Some(Granted), Granted), "déjà accordée au lancement");
        assert!(!needs_restart(Kind::Accessibility, Some(Denied), Denied), "toujours refusée");
        assert!(!needs_restart(Kind::Microphone, Some(Denied), Granted), "le micro s'ouvre à chaque dictée");
        assert!(!needs_restart(Kind::Accessibility, None, Granted), "état du lancement inconnu : jamais de relance à tort");
    }

    #[test]
    fn the_settings_panels_are_fixed_addresses() {
        assert_eq!(mac_settings_target(Kind::Microphone), "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone");
        assert!(mac_settings_target(Kind::InputMonitoring).ends_with("Privacy_ListenEvent"));
        assert!(mac_settings_target(Kind::Accessibility).ends_with("Privacy_Accessibility"));
        assert_eq!(windows_settings_target(Kind::Microphone), Some("ms-settings:privacy-microphone"));
        assert_eq!(windows_settings_target(Kind::Accessibility), None);
    }
}
