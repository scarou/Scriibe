//! Instantané des réglages à chaque changement de version (docs/CADRAGE_MISES_A_JOUR.md § 2.2 (c), R9, R23, D5), sur des dossiers temporaires.

use scriibe_platform::snapshots::{self, Mark};
use scriibe_platform::{migration, restore};
use std::path::{Path, PathBuf};

const USER: &str = "AAAAAAAA-0000-0000-0000-000000000001";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-snapshots-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn get(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// Un dossier de données déjà rangé par utilisateur, avec de quoi voir ce qu'un instantané copie ou non.
fn data(name: &str) -> PathBuf {
    let dir = scratch(name);
    put(&dir.join("settings.json"), r#"{"schemaVersion": 2, "soundVolume": 0.4}"#);
    put(&dir.join("ui-state.json"), r#"{"version": 1}"#);
    put(&dir.join("utilisateurs").join(USER).join("profile.json"), r#"{"name": "Léa", "firstName": "Léa"}"#);
    put(&dir.join("utilisateurs").join(USER).join("history.json"), "[1]");
    put(&dir.join("utilisateurs").join(USER).join("dictionary.json"), r#"{"words": ["a"]}"#);
    put(&dir.join("bancs").join("b.json"), "{}");
    dir
}

#[test]
fn a_snapshot_copies_the_settings_files_only() {
    let dir = data("copie");
    let s = snapshots::take(&dir, "0.14.0", "0.15.0", "20261201-101500").unwrap().unwrap();
    assert_eq!(s.name, "0.14.0-vers-0.15.0-20261201-101500");
    let folder = dir.join(snapshots::FOLDER).join(&s.name);
    assert_eq!(get(&folder.join("settings.json")), get(&dir.join("settings.json")));
    assert!(folder.join("ui-state.json").is_file());
    assert_eq!(get(&folder.join("utilisateurs").join(USER).join("profile.json")), r#"{"name": "Léa", "firstName": "Léa"}"#);
    assert!(!folder.join("utilisateurs").join(USER).join("history.json").exists(), "pas d'historique");
    assert!(!folder.join("utilisateurs").join(USER).join("dictionary.json").exists(), "pas de dictionnaire");
    assert!(!folder.join("bancs").exists(), "pas de bancs");
    // Une réinstallation (même version) n'en prend aucun ; rien de temporaire ne reste.
    assert_eq!(snapshots::take(&dir, "0.15.0", "0.15.0", "20261201-111500").unwrap(), None);
    assert_eq!(snapshots::list(&dir).len(), 1);
    assert!(std::fs::read_dir(dir.join(snapshots::FOLDER)).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().starts_with('.')));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn only_five_are_kept_and_at_least_the_latest_of_each_origin_version() {
    let dir = data("rotation");
    snapshots::take(&dir, "0.13.0", "0.14.0", "20261101-000000").unwrap();
    for day in 1..=7 {
        snapshots::take(&dir, "0.14.0", "0.15.0", &format!("2026120{day}-000000")).unwrap();
    }
    let names: Vec<String> = snapshots::list(&dir).into_iter().map(|s| s.name).collect();
    assert_eq!(names.len(), 6, "{names:?}");
    assert!(names.contains(&"0.13.0-vers-0.14.0-20261101-000000".to_string()), "le dernier de la version 0.13.0 reste");
    assert!(names.contains(&"0.14.0-vers-0.15.0-20261207-000000".to_string()));
    assert!(!names.contains(&"0.14.0-vers-0.15.0-20261201-000000".to_string()), "les plus anciens de 0.14.0 partent");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn restoring_gives_back_the_settings_and_touches_neither_history_dictionary_nor_new_users() {
    let dir = data("restauration");
    let s = snapshots::take(&dir, "0.14.0", "0.15.0", "20261201-101500").unwrap().unwrap();
    // Après l'instantané : réglages changés, un utilisateur créé, des dictées et des mots ajoutés.
    let user = dir.join("utilisateurs").join(USER);
    put(&dir.join("settings.json"), r#"{"schemaVersion": 3, "soundVolume": 0.9}"#);
    put(&user.join("profile.json"), r#"{"name": "Léa", "firstName": "Léa Marie"}"#);
    put(&user.join("history.json"), "[1, 2, 3]");
    put(&user.join("dictionary.json"), r#"{"words": ["a", "b"]}"#);
    let other = dir.join("utilisateurs").join("BBBBBBBB-0000-0000-0000-000000000002");
    put(&other.join("profile.json"), r#"{"name": "Max", "firstName": "Max"}"#);
    snapshots::stage_restore(&dir, &s.name, "20261202-080000").unwrap();
    assert_eq!(get(&dir.join("settings.json")), r#"{"schemaVersion": 3, "soundVolume": 0.9}"#, "rien n'est remplacé avant le lancement");
    let message = restore::apply_pending(&dir).unwrap();
    assert!(message.contains("avant-import-20261202-080000"), "{message}");
    assert_eq!(get(&dir.join("settings.json")), r#"{"schemaVersion": 2, "soundVolume": 0.4}"#);
    assert_eq!(get(&user.join("profile.json")), r#"{"name": "Léa", "firstName": "Léa"}"#);
    assert_eq!(get(&user.join("history.json")), "[1, 2, 3]");
    assert_eq!(get(&user.join("dictionary.json")), r#"{"words": ["a", "b"]}"#);
    assert_eq!(get(&other.join("profile.json")), r#"{"name": "Max", "firstName": "Max"}"#, "l'utilisateur créé depuis reste tel quel");
    // L'état courant est copié d'abord.
    let before = dir.join("avant-import-20261202-080000");
    assert_eq!(get(&before.join("settings.json")), r#"{"schemaVersion": 3, "soundVolume": 0.9}"#);
    assert_eq!(get(&before.join("utilisateurs").join(USER).join("profile.json")), r#"{"name": "Léa", "firstName": "Léa Marie"}"#);
    assert_eq!(restore::apply_pending(&dir), None, "rien à refaire");
    // Un nom qui sort du dossier est refusé.
    assert!(snapshots::stage_restore(&dir, "../x", "20261202-080001").is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_new_version_checks_the_snapshot_before_the_migration_and_takes_it_itself_when_missing() {
    // Un dossier d'une version d'avant le rangement par utilisateur : réglages à la racine, non migrés.
    let dir = scratch("lancement");
    put(&dir.join("settings.json"), r#"{"schemaVersion": 1, "firstName": "Avant"}"#);
    put(&dir.join("history.json"), "[1]");
    snapshots::write_mark(
        &dir,
        &Mark { version: "0.14.0".into(), to: Some("0.15.0".into()), snapshot: Some("0.14.0-vers-0.15.0-absent".into()) },
    )
    .unwrap();
    let messages = snapshots::check_at_launch(&dir, "0.15.0", "20261201-120000");
    assert!(messages.iter().any(|m| m.contains("pris au lancement")), "{messages:?}");
    // Pris avant la migration : il contient les réglages d'origine, à la racine.
    let taken = snapshots::list(&dir).pop().unwrap();
    assert_eq!(taken.from, "0.14.0");
    assert_eq!(get(&dir.join(snapshots::FOLDER).join(&taken.name).join("settings.json")), r#"{"schemaVersion": 1, "firstName": "Avant"}"#);
    migration::run(&dir);
    assert_ne!(get(&dir.join("settings.json")), r#"{"schemaVersion": 1, "firstName": "Avant"}"#, "la migration a réécrit les réglages");
    assert_eq!(snapshots::read_mark(&dir).unwrap().version, "0.15.0");
    // Même version au lancement suivant : rien de nouveau.
    assert!(snapshots::check_at_launch(&dir, "0.15.0", "20261201-130000").is_empty());
    assert_eq!(snapshots::list(&dir).len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_announced_snapshot_is_not_taken_again_and_a_reinstall_takes_none() {
    let dir = data("annonce");
    let s = snapshots::take(&dir, "0.14.0", "0.15.0", "20261201-101500").unwrap().unwrap();
    snapshots::write_mark(&dir, &Mark { version: "0.14.0".into(), to: Some("0.15.0".into()), snapshot: Some(s.name.clone()) }).unwrap();
    let messages = snapshots::check_at_launch(&dir, "0.15.0", "20261201-120000");
    assert!(messages.iter().any(|m| m.contains("présent")), "{messages:?}");
    assert_eq!(snapshots::list(&dir).len(), 1, "pas de second instantané");
    // Réinstallation : la dernière version qui a tourné est déjà la courante.
    assert!(snapshots::check_at_launch(&dir, "0.15.0", "20261201-140000").is_empty());
    assert_eq!(snapshots::list(&dir).len(), 1);
    // Premier lancement d'un dossier sans marque ni réglages : rien à copier.
    let fresh = scratch("neuf");
    assert!(snapshots::check_at_launch(&fresh, "0.15.0", "20261201-150000").is_empty());
    assert!(snapshots::list(&fresh).is_empty());
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(fresh);
}

#[test]
fn going_back_keeps_the_current_settings_when_the_target_reads_them_and_offers_the_snapshot_anyway() {
    use snapshots::SettingsChoice::{FromSnapshot, Keep};
    let dir = data("retour-lit");
    snapshots::take(&dir, "0.14.0", "0.15.0", "20261201-101500").unwrap();
    // Même schéma, ou plus récent : la version visée sait lire les réglages actuels.
    for target_schema in [2, 3] {
        let options = snapshots::return_options(&dir, "0.14.0", target_schema, 2);
        assert_eq!((options.default, options.target_reads_current), (Keep, true), "schéma {target_schema}");
        assert_eq!(options.snapshot.map(|s| s.name), Some("0.14.0-vers-0.15.0-20261201-101500".to_string()), "l'autre choix reste proposé");
    }
    // Schéma plus ancien : elle ne les lirait pas, on reprend ceux de l'instantané qu'elle a laissé.
    let older = snapshots::return_options(&dir, "0.14.0", 1, 2);
    assert_eq!((older.default, older.target_reads_current), (FromSnapshot, false));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn without_a_snapshot_of_the_target_version_only_keeping_is_possible() {
    use snapshots::SettingsChoice::Keep;
    let dir = data("retour-sans");
    // Des instantanés d'autres versions ne sont pas ceux de la version visée.
    snapshots::take(&dir, "0.15.0", "0.16.0", "20261201-101500").unwrap();
    for schema in [2, 1] {
        let options = snapshots::return_options(&dir, "0.14.0", schema, 2);
        assert_eq!((options.default, options.snapshot), (Keep, None), "schéma {schema}");
    }
    assert!(!snapshots::return_options(&dir, "0.14.0", 1, 2).target_reads_current, "lecture seule : la page le dit");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_snapshot_offered_is_the_latest_one_taken_when_leaving_the_target_version() {
    let dir = data("retour-recent");
    snapshots::take(&dir, "0.14.0", "0.15.0", "20261201-101500").unwrap();
    snapshots::take(&dir, "0.15.0", "0.14.0", "20261205-101500").unwrap();
    snapshots::take(&dir, "0.14.0", "0.15.1", "20261210-101500").unwrap();
    let options = snapshots::return_options(&dir, "0.14.0", 1, 2);
    assert_eq!(options.snapshot.map(|s| s.name), Some("0.14.0-vers-0.15.1-20261210-101500".to_string()));
    let _ = std::fs::remove_dir_all(dir);
}
