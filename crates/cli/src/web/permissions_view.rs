//! Accueil du premier lancement, bloc « Autorisations » (tâche 3c) : l'état des autorisations du système vu par la page. Lecture seule ;
//! la page ne désigne une autorisation que par son identifiant (`scriibe_platform::permissions::Kind`), jamais par une adresse.

use scriibe_platform::permissions::{self, Entry, Grant, Kind};
use serde_json::{json, Value};

/// `at_launch` : l'état retenu au lancement pour chaque autorisation (ce que `note_launch` a lu).
pub fn view(entries: &[Entry], at_launch: &dyn Fn(Kind) -> Option<Grant>, wayland: bool) -> Value {
    let items: Vec<Value> = entries
        .iter()
        .map(|e| {
            json!({
                "id": e.kind.id(), "state": e.grant.as_str(),
                "restart": permissions::needs_restart(e.kind, at_launch(e.kind), e.grant),
            })
        })
        .collect();
    let restart = items.iter().any(|i| i["restart"] == json!(true));
    json!({"ok": true, "items": items, "restart": restart, "wayland": wayland})
}

/// L'état réel de cet ordinateur.
pub fn current() -> Value {
    let wayland = {
        #[cfg(target_os = "linux")]
        {
            scriibe_platform::linux::is_wayland()
        }
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
    };
    view(&permissions::check(), &permissions::at_launch, wayland)
}

/// `api/autorisations/ouvrir` : ouvre le panneau d'une autorisation que ce système attend. `Err` : (code HTTP, texte français fixe).
pub fn open(id: &str, open_settings: &dyn Fn(Kind) -> Result<(), &'static str>) -> Result<(), (u16, &'static str)> {
    let kind = Kind::from_id(id).filter(|k| permissions::kinds_here().contains(k)).ok_or((400, "autorisation inconnue"))?;
    open_settings(kind).map_err(|_| (502, "le réglage n'a pas pu s'ouvrir"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(micro: Grant, input: Grant, access: Grant) -> Vec<Entry> {
        vec![
            Entry { kind: Kind::Microphone, grant: micro },
            Entry { kind: Kind::InputMonitoring, grant: input },
            Entry { kind: Kind::Accessibility, grant: access },
        ]
    }

    #[test]
    fn the_view_lists_each_permission_with_its_state() {
        let v = view(&entries(Grant::Granted, Grant::Denied, Grant::Undetermined), &|_| Some(Grant::Granted), false);
        let states: Vec<_> =
            v["items"].as_array().unwrap().iter().map(|i| (i["id"].as_str().unwrap(), i["state"].as_str().unwrap())).collect();
        assert_eq!(states, [("microphone", "granted"), ("input-monitoring", "denied"), ("accessibility", "undetermined")]);
        assert_eq!(v["restart"], json!(false));
    }

    #[test]
    fn restart_appears_when_a_permission_is_granted_after_launch() {
        let launch = |k: Kind| Some(if k == Kind::InputMonitoring { Grant::Denied } else { Grant::Granted });
        let v = view(&entries(Grant::Granted, Grant::Granted, Grant::Granted), &launch, false);
        assert_eq!(v["restart"], json!(true));
        let flags: Vec<_> = v["items"].as_array().unwrap().iter().map(|i| i["restart"].as_bool().unwrap()).collect();
        assert_eq!(flags, [false, true, false]);
        // Sans état du lancement, jamais de relance.
        assert_eq!(view(&entries(Grant::Granted, Grant::Granted, Grant::Granted), &|_| None, false)["restart"], json!(false));
    }

    #[test]
    fn opening_a_panel_refuses_unknown_ids_before_any_launch() {
        let called = std::cell::Cell::new(0);
        let spy = |_: Kind| {
            called.set(called.get() + 1);
            Ok(())
        };
        for refused in ["", "camera", "x-apple.systempreferences:com.apple.preference.security", "microphone; rm -rf"] {
            assert_eq!(open(refused, &spy), Err((400, "autorisation inconnue")), "{refused:?}");
        }
        assert_eq!(called.get(), 0, "aucun lancement pour un identifiant refusé");
    }

    #[test]
    fn opening_a_panel_reports_a_failure_without_the_system_text() {
        let Some(&kind) = permissions::kinds_here().first() else { return };
        assert_eq!(open(kind.id(), &|_| Err("détail du système")), Err((502, "le réglage n'a pas pu s'ouvrir")));
        assert_eq!(open(kind.id(), &|_| Ok(())), Ok(()));
    }
}
