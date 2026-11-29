//! Garder ce qu'on ne comprend pas (docs/CADRAGE_MISES_A_JOUR.md § 2.2 (b), R8, R22) : une version plus ancienne réécrit un fichier venu
//! d'une plus récente sans en effacer les clés inconnues, les valeurs illisibles qu'on n'a pas changées ni les éléments de liste
//! illisibles. Un test par fichier de données, sur des dossiers temporaires.

use chrono::{TimeZone, Utc};
use scriibe_core::dictionary::UserDictionary;
use scriibe_core::history::Dictation;
use scriibe_core::settings::AppSettings;
use scriibe_platform::storage::{FileConfig, FileHistory};
use scriibe_platform::ui_state::UiStateStore;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-preserve-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, value: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn mode(id: &str, name: &str) -> Value {
    json!({"id": id, "name": name, "style": "Court.", "vouvoie": false, "futur": "à garder"})
}

#[test]
fn settings_json_keeps_unknown_keys_unreadable_values_and_unreadable_list_items() {
    let dir = scratch("settings");
    let file = dir.join("settings.json");
    write(
        &file,
        &json!({
            "schemaVersion": 1, "theme": "neon", "typingWPM": 40, "cleanupModel": "m1",
            "cleVenueDuFutur": {"a": [1, 2]},
            "customModes": [mode("11111111-1111-1111-1111-111111111111", "Mon mode"), "mode d'une autre version"],
        }),
    );
    let config = FileConfig::new(dir.clone());
    let served = config.settings();
    assert_eq!(served.custom_modes.len(), 1, "le mode illisible n'est pas servi");
    // Changer un réglage connu et lisible : le reste du fichier n'est pas touché.
    config.save_settings(&AppSettings { typing_wpm: 55, ..served.clone() }).unwrap();
    let after = read(&file);
    assert_eq!(after["typingWPM"], 55);
    assert_eq!(after["cleVenueDuFutur"], json!({"a": [1, 2]}), "clé inconnue gardée");
    assert_eq!(after["theme"], "neon", "valeur illisible non changée : gardée");
    assert_eq!(after["customModes"][1], "mode d'une autre version", "mode personnalisé illisible gardé");
    assert_eq!(after["customModes"][0]["futur"], "à garder", "champ inconnu d'un mode gardé");
    // Changer la liste (un mode de plus) : l'illisible et le champ inconnu restent.
    let mut modes = served.custom_modes.clone();
    modes.push(scriibe_core::modes::CustomMode::from_value(&mode("22222222-2222-2222-2222-222222222222", "Autre")).unwrap());
    config.save_settings(&AppSettings { custom_modes: modes, ..config.settings() }).unwrap();
    let after = read(&file);
    let names: Vec<&str> = after["customModes"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str()).collect();
    assert_eq!(names, ["Mon mode", "Autre"]);
    assert!(after["customModes"].as_array().unwrap().contains(&json!("mode d'une autre version")));
    assert_eq!(after["customModes"][0]["futur"], "à garder");
    // Une valeur que la personne change est bien réécrite, même sur une valeur illisible.
    config.save_settings(&AppSettings { theme: scriibe_core::settings::Theme::Dark, ..config.settings() }).unwrap();
    let after = read(&file);
    assert_eq!(after["theme"], "dark");
    assert_eq!(after["cleVenueDuFutur"], json!({"a": [1, 2]}));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn profile_json_and_settings_json_keep_their_unknown_keys_with_a_user() {
    let dir = scratch("profile");
    let user = dir.join("utilisateurs").join("A");
    write(&dir.join("settings.json"), &json!({"schemaVersion": 2, "soundVolume": 0.4, "activeProfile": "A", "cleOrdinateurFuture": 7}));
    write(
        &user.join("profile.json"),
        &json!({"name": "Léa", "firstName": "Léa", "listBullet": "puce-future", "cleUtilisateurFuture": ["x"]}),
    );
    let config = FileConfig::new(dir.clone());
    config.switch_profile(Some(user.clone()));
    config.save_settings(&AppSettings { sound_volume: 0.8, first_name: "Léa Marie".into(), ..config.settings() }).unwrap();
    let (computer, profile) = (read(&dir.join("settings.json")), read(&user.join("profile.json")));
    assert_eq!(computer["soundVolume"], 0.8);
    assert_eq!(computer["cleOrdinateurFuture"], 7);
    assert_eq!(profile["firstName"], "Léa Marie");
    assert_eq!(profile["name"], "Léa", "le nom affiché reste");
    assert_eq!(profile["cleUtilisateurFuture"], json!(["x"]));
    assert_eq!(profile["listBullet"], "puce-future", "valeur illisible non changée : gardée");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn ui_state_json_keeps_unknown_keys_and_unreadable_values_until_changed() {
    let dir = scratch("ui-state");
    let file = dir.join("ui-state.json");
    write(&file, &json!({"version": 1, "folds": {"a": true, "b": "bizarre"}, "dictionaryHeight": 99999, "cleFuture": {"x": 1}}));
    let store = UiStateStore::new(&dir);
    store.patch(&json!({"benchCompare": false, "folds": {"c": false}})).unwrap();
    let after = read(&file);
    assert_eq!(after["cleFuture"], json!({"x": 1}));
    assert_eq!(after["dictionaryHeight"], 99999, "valeur illisible non changée : gardée");
    assert_eq!(after["folds"], json!({"a": true, "b": "bizarre", "c": false}), "autres cartes gardées, même illisibles");
    assert_eq!(after["benchCompare"], false);
    // Une valeur changée par la personne est réécrite ; une carte retirée disparaît.
    store.patch(&json!({"dictionaryHeight": 400, "folds": {"a": null}})).unwrap();
    let after = read(&file);
    assert_eq!(after["dictionaryHeight"], 400);
    assert_eq!(after["folds"], json!({"b": "bizarre", "c": false}));
    assert_eq!(after["cleFuture"], json!({"x": 1}));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn history_and_totals_keep_the_raw_json_of_each_entry_and_unreadable_entries() {
    let dir = scratch("history");
    write(
        &dir.join("history.json"),
        &json!([
            {"id": "D1D1D1D1-0000-0000-0000-000000000001", "date": "2026-11-01T10:00:00Z", "appName": "Notes", "rawText": "a", "finalText": "a", "words": 1, "duration": 1.0, "corrections": 0, "champFutur": {"k": 1}},
            {"id": "D2D2D2D2-0000-0000-0000-000000000002", "pas": "de date"},
        ]),
    );
    write(
        &dir.join("history-totals.json"),
        &json!([{"day": "2026-10-01T00:00:00Z", "dictations": 2, "words": 9, "duration": 4.0, "corrections": 1, "apps": {"Notes": 9}, "champFutur": true}, 42]),
    );
    let history = FileHistory::open(dir.clone(), AppSettings::default);
    assert_eq!(history.dictation_count(), 1);
    let date = Utc.with_ymd_and_hms(2026, 11, 2, 9, 0, 0).unwrap();
    history.update(|store, calendar, now| store.add(calendar, now, Dictation::new(date, "Mail", "b", "b", 1, 1.0, 0)));
    let (h, t) = (read(&dir.join("history.json")), read(&dir.join("history-totals.json")));
    let entries = h.as_array().unwrap();
    assert!(
        entries.iter().any(|e| e["id"] == "D1D1D1D1-0000-0000-0000-000000000001" && e["champFutur"] == json!({"k": 1})),
        "champ inconnu d'une entrée gardé"
    );
    assert!(entries.iter().any(|e| e["id"] == "D2D2D2D2-0000-0000-0000-000000000002"), "entrée illisible gardée");
    assert!(entries.iter().any(|e| e["appName"] == "Mail"), "la nouvelle dictée est écrite");
    let totals = t.as_array().unwrap();
    assert!(totals.iter().any(|e| e["champFutur"] == true && e["words"] == 9), "champ inconnu d'un total gardé");
    assert!(totals.contains(&json!(42)), "total illisible gardé");
    // Rouvert : même chose, et une entrée supprimée par la personne disparaît vraiment.
    let history = FileHistory::open(dir.clone(), AppSettings::default);
    history.update(|store, _, _| store.history.retain(|d| d.id != "D1D1D1D1-0000-0000-0000-000000000001"));
    let h = read(&dir.join("history.json"));
    assert!(!h.as_array().unwrap().iter().any(|e| e["id"] == "D1D1D1D1-0000-0000-0000-000000000001"));
    assert!(h.as_array().unwrap().iter().any(|e| e["id"] == "D2D2D2D2-0000-0000-0000-000000000002"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn dictionary_json_keeps_unknown_keys_fields_and_unreadable_items() {
    let dir = scratch("dictionary");
    let file = dir.join("dictionary.json");
    write(
        &file,
        &json!({
            "words": ["Scriibe", 42, "Léa"],
            "corrections": [{"heard": "scribe", "written": "Scriibe", "regle": "future"}, {"heard": "sans écrit"}],
            "cleFuture": "x",
        }),
    );
    let config = FileConfig::new(dir.clone());
    let mut dictionary = config.dictionary();
    assert_eq!(dictionary.words, ["Scriibe", "Léa"]);
    dictionary.words.push("Tauri".into());
    config.save_dictionary(&dictionary).unwrap();
    let after = read(&file);
    assert_eq!(after["cleFuture"], "x");
    assert!(after["words"].as_array().unwrap().contains(&json!(42)), "mot illisible gardé");
    assert!(after["words"].as_array().unwrap().contains(&json!("Tauri")));
    assert_eq!(after["corrections"][0]["regle"], "future", "champ inconnu d'une correction gardé");
    assert!(after["corrections"].as_array().unwrap().contains(&json!({"heard": "sans écrit"})), "correction illisible gardée");
    // Un mot supprimé disparaît ; le reste est gardé.
    let kept = UserDictionary { words: vec!["Léa".into()], ..config.dictionary() };
    config.save_dictionary(&kept).unwrap();
    let after = read(&file);
    assert!(!after["words"].as_array().unwrap().contains(&json!("Scriibe")));
    assert!(after["words"].as_array().unwrap().contains(&json!(42)));
    let _ = std::fs::remove_dir_all(dir);
}
