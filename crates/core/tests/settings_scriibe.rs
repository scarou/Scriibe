//! Les réglages propres à Scriibe (absents de Scribe) : appareil et durée de conservation de llama.cpp.

use scriibe_core::settings::{
    is_device_name, is_profile_id, owner_of, AppSettings, CaptureColor, Owner, Theme, UiLanguage, IDLE_CHOICES, LEGACY_SCHEMA,
    LLAMA_IDLE_DEFAULT, SETTINGS_SCHEMA,
};

#[test]
fn the_chosen_models_folder_reads_a_valid_invalid_empty_or_absent_value_without_failing() {
    // Défaut : vide, aucun dossier choisi (rien ne change pour un nouvel utilisateur).
    assert_eq!(AppSettings::default().extra_models_folder, "");
    let read = |json: &str| AppSettings::from_json(json).unwrap().extra_models_folder;
    assert_eq!(read(r#"{"extraModelsFolder": "/Users/a/.lmstudio/models"}"#), "/Users/a/.lmstudio/models");
    assert_eq!(read(r#"{"extraModelsFolder": 42, "language": "fr"}"#), "", "illisible : le défaut, sans perdre le reste");
    assert_eq!(read(r#"{"extraModelsFolder": ""}"#), "");
    assert_eq!(read(r#"{"language": "fr"}"#), "", "absent");
    assert_eq!(owner_of("extraModelsFolder"), Some(Owner::Computer), "propre à l'ordinateur");
    // Un chemin de cet ordinateur : jamais repris d'une sauvegarde venue d'un autre système.
    assert!(scriibe_core::backup::COMPUTER_FIELDS.contains(&"extraModelsFolder"));
    let backup = serde_json::json!({"extraModelsFolder": "C:\\Users\\a\\.lmstudio\\models"});
    assert!(scriibe_core::backup::restored_settings(&backup, None, false).get("extraModelsFolder").is_none());
}

#[test]
fn llama_options_default_to_scribes_behaviour_and_survive_a_round_trip() {
    let defaults = AppSettings::default();
    assert_eq!((defaults.llama_device.as_str(), defaults.llama_idle_minutes), ("", LLAMA_IDLE_DEFAULT));

    let settings = AppSettings { llama_device: "Vulkan1".into(), llama_idle_minutes: 120, ..AppSettings::default() };
    let back = AppSettings::from_json(&serde_json::to_string(&settings).unwrap()).unwrap();
    assert_eq!((back.llama_device.as_str(), back.llama_idle_minutes), ("Vulkan1", 120));

    // Un fichier de Scribe n'a pas ces champs : valeurs par défaut.
    let from_scribe = AppSettings::from_json(r#"{"language": "fr"}"#).unwrap();
    assert_eq!((from_scribe.llama_device.as_str(), from_scribe.llama_idle_minutes), ("", LLAMA_IDLE_DEFAULT));
}

#[test]
fn llama_options_written_by_hand_are_made_safe() {
    let s = AppSettings::from_json(r#"{"llamaDevice": "Vulkan0; rm -rf", "llamaIdleMinutes": 99999}"#).unwrap();
    assert_eq!(s.llama_device, "", "un nom d'appareil avec autre chose que lettres, chiffres, _ est refusé");
    assert_eq!(s.llama_idle_minutes, 24 * 60);
    assert!(is_device_name("none") && is_device_name("Vulkan1") && !is_device_name("a b"));
}

#[test]
fn interface_language_defaults_to_automatic_and_survives_a_round_trip() {
    assert_eq!(AppSettings::default().ui_language, UiLanguage::AUTO);
    let settings = AppSettings { ui_language: UiLanguage::EN, ..AppSettings::default() };
    let json = serde_json::to_string(&settings).unwrap();
    assert!(json.contains(r#""uiLanguage":"en""#));
    assert_eq!(AppSettings::from_json(&json).unwrap().ui_language, UiLanguage::EN);
    // Un fichier de Scribe, ou une valeur inconnue, laisse l'automatique.
    assert_eq!(AppSettings::from_json(r#"{"language": "fr"}"#).unwrap().ui_language, UiLanguage::AUTO);
    assert_eq!(AppSettings::from_json(r#"{"uiLanguage": "klingon"}"#).unwrap().ui_language, UiLanguage::AUTO);
    // La langue est ouverte à tout code (le pack est cherché à l'affichage) ; un texte mal formé est refusé.
    assert_eq!(AppSettings::from_json(r#"{"uiLanguage": "es"}"#).unwrap().ui_language, UiLanguage::from_code("es").unwrap());
    assert_eq!(AppSettings::from_json(r#"{"uiLanguage": "ES"}"#).unwrap().ui_language, UiLanguage::AUTO);
    let spanish = AppSettings { ui_language: UiLanguage::from_code("es").unwrap(), ..AppSettings::default() };
    assert_eq!(AppSettings::from_json(&serde_json::to_string(&spanish).unwrap()).unwrap().ui_language.code(), "es");
}

#[test]
fn the_window_theme_defaults_to_the_system_one_and_survives_a_round_trip() {
    assert_eq!(AppSettings::default().theme, Theme::Auto);
    let settings = AppSettings { theme: Theme::Dark, ..AppSettings::default() };
    let json = serde_json::to_string(&settings).unwrap();
    assert!(json.contains(r#""theme":"dark""#));
    assert_eq!(AppSettings::from_json(&json).unwrap().theme, Theme::Dark);
    assert_eq!(AppSettings::from_json(r#"{"language": "fr"}"#).unwrap().theme, Theme::Auto);
    assert_eq!(AppSettings::from_json(r#"{"theme": "sepia"}"#).unwrap().theme, Theme::Auto);
}

#[test]
fn the_animated_wave_is_on_by_default_apart_from_the_logo_and_is_kept() {
    assert!(AppSettings::default().animated_wave);
    assert!(AppSettings::from_json("{}").unwrap().animated_wave);
    let off = AppSettings::from_json(r#"{"animatedWave": false}"#).unwrap();
    assert!(!off.animated_wave && off.animated_logo, "les deux réglages sont indépendants");
    let back = AppSettings::from_json(&serde_json::to_string(&off).unwrap()).unwrap();
    assert!(!back.animated_wave);
}

#[test]
fn the_animated_logo_is_on_by_default_and_is_kept() {
    assert!(AppSettings::default().animated_logo);
    assert!(AppSettings::from_json("{}").unwrap().animated_logo);
    let off = AppSettings::from_json(r#"{"animatedLogo": false}"#).unwrap();
    assert!(!off.animated_logo);
    let back = AppSettings::from_json(&serde_json::to_string(&off).unwrap()).unwrap();
    assert!(!back.animated_logo);
}

#[test]
fn the_mode_beside_the_menu_bar_icon_is_off_by_default_and_belongs_to_the_computer() {
    assert!(!AppSettings::default().menu_bar_mode);
    assert!(!AppSettings::from_json("{}").unwrap().menu_bar_mode, "absent d'un fichier existant : décoché");
    let on = AppSettings::from_json(r#"{"menuBarMode": true}"#).unwrap();
    assert!(on.menu_bar_mode);
    let back = AppSettings::from_json(&serde_json::to_string(&on).unwrap()).unwrap();
    assert!(back.menu_bar_mode);
    assert_eq!(scriibe_core::settings::owner_of("menuBarMode"), Some(scriibe_core::settings::Owner::Computer));
}

#[test]
fn the_update_check_is_off_by_default_and_can_be_turned_on() {
    assert!(!AppSettings::default().check_updates);
    let on = AppSettings::from_json(r#"{"checkUpdates": true}"#).unwrap();
    assert!(on.check_updates);
    let back = AppSettings::from_json(&serde_json::to_string(&on).unwrap()).unwrap();
    assert!(back.check_updates);
    assert!(!AppSettings::from_json("{}").unwrap().check_updates);
}

#[test]
fn strict_offline_is_off_by_default_reads_a_scribe_file_and_is_kept() {
    assert!(!AppSettings::default().strict_offline);
    assert!(!AppSettings::from_json("{}").unwrap().strict_offline);
    // Un fichier de réglages de Scribe (Mac) n'a pas cette clé : il se relit sans erreur, option décochée, ses autres réglages gardés.
    let scribe = AppSettings::from_json(
        r#"{"transcriptionEngine": "deepgram", "cleanupEngine": "openRouter", "language": "fr", "lmStudioURL": "http://192.168.1.20:1234"}"#,
    )
    .unwrap();
    assert!(!scribe.strict_offline);
    assert_eq!(scribe.transcription_engine, scriibe_core::settings::TranscriptionEngine::Deepgram);
    let on = AppSettings::from_json(r#"{"strictOffline": true}"#).unwrap();
    assert!(on.strict_offline);
    let back = AppSettings::from_json(&serde_json::to_string(&on).unwrap()).unwrap();
    assert!(back.strict_offline, "sauvegarde puis relecture");
    // Une valeur illisible garde le défaut (décoché), sans perdre le reste.
    let broken = AppSettings::from_json(r#"{"strictOffline": "oui", "language": "fr"}"#).unwrap();
    assert!(!broken.strict_offline);
    assert_eq!(owner_of("strictOffline"), Some(Owner::Computer), "propre à l'ordinateur");
    // Une restauration ne décoche jamais l'option (relecture de la tâche 6), du même système ou d'un autre : le choix de cet ordinateur reste.
    assert!(scriibe_core::backup::COMPUTER_FIELDS.contains(&"strictOffline"));
    let backup = serde_json::json!({"strictOffline": false, "language": "fr"});
    let current = serde_json::json!({"strictOffline": true});
    assert_eq!(scriibe_core::backup::restored_settings(&backup, Some(&current), false)["strictOffline"], true);
    assert_eq!(scriibe_core::backup::restored_settings(&backup, Some(&current), true)["strictOffline"], true);
    let (computer, user) = on.split();
    assert!(computer.contains_key("strictOffline") && !user.contains_key("strictOffline"));
}

#[test]
fn the_system_engines_setting_is_off_by_default_and_kept() {
    assert!(!AppSettings::default().use_system_engines);
    assert!(!AppSettings::from_json("{}").unwrap().use_system_engines);
    let on = AppSettings::from_json(r#"{"useSystemEngines": true}"#).unwrap();
    assert!(on.use_system_engines);
    let back = AppSettings::from_json(&serde_json::to_string(&on).unwrap()).unwrap();
    assert!(back.use_system_engines);
    assert_eq!(owner_of("useSystemEngines"), Some(Owner::Computer), "propre à l'ordinateur");
}

#[test]
fn format_shortcuts_default_round_trip_and_are_corrected_when_unreadable() {
    use scriibe_core::settings::AppSettings;
    let d = AppSettings::default();
    assert_eq!(
        (d.format_shortcuts.bold.as_str(), d.format_shortcuts.italic.as_str(), d.format_shortcuts.underline.as_str()),
        ("Mod+B", "Mod+I", "Mod+U")
    );
    let json = serde_json::to_string(&d).unwrap();
    assert!(json.contains("\"formatShortcuts\""));
    assert_eq!(AppSettings::from_json(&json).unwrap().format_shortcuts, d.format_shortcuts);
    let own = AppSettings::from_json(r#"{"formatShortcuts": {"bold": "Ctrl+Alt+G", "italic": "x"}}"#).unwrap();
    assert_eq!(
        (own.format_shortcuts.bold.as_str(), own.format_shortcuts.italic.as_str(), own.format_shortcuts.underline.as_str()),
        ("Ctrl+Alt+G", "Mod+I", "Mod+U")
    );
    assert_eq!(AppSettings::from_json(r#"{"formatShortcuts": 3}"#).unwrap().format_shortcuts, d.format_shortcuts);
}

#[test]
fn one_badly_written_custom_command_is_dropped_alone() {
    use scriibe_core::settings::AppSettings;
    let json = r#"{"customCommands": [
        {"id": "perso.1", "name": "Nouveau", "phrases": ["nouveau document"], "shortcut": "Mod+N"},
        {"id": "perso.2", "name": "Sans raccourci", "phrases": ["sans raccourci ici"]},
        {"id": "perso.3", "name": "Quitter", "phrases": ["quitter tout"], "shortcut": "Mod+Q"}
    ]}"#;
    let s = AppSettings::from_json(json).unwrap();
    let ids: Vec<_> = s.custom_commands.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["perso.1"], "la commande sans raccourci et celle qui quitte l'appli sont écartées, pas la liste entière");
}

#[test]
fn the_schema_version_defaults_to_one_is_read_when_present_and_is_written_first() {
    // Version 2 : rangement par utilisateur (étape 4b). Seule la migration écrit 2 : sans numéro, ou par défaut, c'est la version 1.
    assert_eq!((SETTINGS_SCHEMA, LEGACY_SCHEMA), (2, 1));
    assert_eq!(AppSettings::default().schema_version, LEGACY_SCHEMA, "des réglages par défaut ne font pas croire à une migration");
    assert_eq!(AppSettings::from_json("{}").unwrap().schema_version, LEGACY_SCHEMA, "un fichier sans numéro est de la version 1");
    assert_eq!(AppSettings::from_json(r#"{"schemaVersion": 7}"#).unwrap().schema_version, 7);
    assert_eq!(AppSettings::from_json(r#"{"schemaVersion": "deux"}"#).unwrap().schema_version, LEGACY_SCHEMA, "illisible : version 1");
    let json = serde_json::to_string_pretty(&AppSettings::default()).unwrap();
    assert!(json.trim_start_matches("{\n").trim_start().starts_with("\"schemaVersion\": 1"), "le numéro ouvre le fichier");
}

#[test]
fn the_active_profile_is_read_only_if_it_is_a_safe_folder_name() {
    let read = |json: &str| AppSettings::from_json(json).unwrap().active_profile;
    assert_eq!(read(r#"{"activeProfile": "A1B2-C3"}"#).as_deref(), Some("A1B2-C3"));
    for bad in [r#""../x""#, r#"".migration-1""#, r#""a/b""#, r#""a\b""#, r#""""#, "42", r#""-x""#] {
        assert_eq!(read(&format!(r#"{{"activeProfile": {bad}}}"#)), None, "{bad}");
    }
    assert!(
        !serde_json::to_string(&AppSettings::default()).unwrap().contains("activeProfile"),
        "absent tant qu'il n'y a pas d'utilisateur"
    );
    assert!(is_profile_id(&"A".repeat(64)) && !is_profile_id(&"A".repeat(65)));
}

#[test]
fn idle_choices_are_the_same_for_both_engines_and_never_is_zero() {
    assert_eq!(IDLE_CHOICES, [1, 2, 5, 10, 15, 30, 60, 0]);
    for m in IDLE_CHOICES {
        let json = format!(r#"{{"whisperIdleMinutes": {m}, "llamaIdleMinutes": {m}}}"#);
        let s = AppSettings::from_json(&json).unwrap();
        assert_eq!((s.whisper_idle_minutes, s.llama_idle_minutes), (m, m), "{m} min relu tel quel");
    }
}

#[test]
fn old_idle_settings_are_read_as_they_were() {
    // Anciens menus : Whisper 0, 5, 10, 30, 60 ; llama.cpp 30 min, 2 h, 8 h, « tant que Scriibe tourne » (0).
    for m in [0, 5, 10, 30, 60] {
        let s = AppSettings::from_json(&format!(r#"{{"whisperIdleMinutes": {m}}}"#)).unwrap();
        assert_eq!(s.whisper_idle_minutes, m);
    }
    for m in [30, 120, 480, 0] {
        let s = AppSettings::from_json(&format!(r#"{{"llamaIdleMinutes": {m}}}"#)).unwrap();
        assert_eq!(s.llama_idle_minutes, m);
    }
    assert_eq!(AppSettings::default().whisper_idle_minutes, 10, "défauts inchangés");
}

#[test]
fn old_and_new_indicator_colors_are_read() {
    for c in ["scribe", "gray", "red", "blue", "black", "orange", "green", "teal", "purple", "pink", "indigo", "brown"] {
        let s = AppSettings::from_json(&format!(r#"{{"captureColor": "{c}"}}"#)).unwrap();
        assert_eq!(serde_json::to_value(s.capture_color).unwrap(), c);
    }
    let s = AppSettings::from_json(r#"{"captureColor": "fuchsia"}"#).unwrap();
    assert_eq!(s.capture_color, CaptureColor::Scribe, "une couleur inconnue (pas de couleur libre) : celle de Scriibe");
}

#[test]
fn the_indicator_has_its_own_colours_for_command_and_translation() {
    let d = AppSettings::default();
    assert_eq!((d.capture_command_color, d.capture_translation_color), (CaptureColor::Pink, CaptureColor::Orange));
    assert_ne!(d.capture_command_color, d.capture_color);
    assert_ne!(d.capture_translation_color, d.capture_color);
    let s = AppSettings::from_json(r#"{"captureCommandColor": "green", "captureTranslationColor": "fuchsia"}"#).unwrap();
    assert_eq!(s.capture_command_color, CaptureColor::Green);
    assert_eq!(s.capture_translation_color, CaptureColor::Orange, "une couleur inconnue : celle par défaut");
    let back = AppSettings::from_json(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.capture_command_color, CaptureColor::Green);
}

/// Tâche 10, D3 : « Sauter la mise au propre au-delà de » (propre à Scriibe). Un fichier de Scribe n'a pas la clé : « Jamais ».
#[test]
fn the_cleanup_limit_defaults_to_never_and_survives_a_round_trip() {
    use scriibe_core::settings::CLEANUP_MAX_CHOICES;
    assert_eq!(AppSettings::default().cleanup_max_seconds, 0);
    assert_eq!(AppSettings::from_json(r#"{"language": "fr"}"#).unwrap().cleanup_max_seconds, 0, "fichier sans la clé : jamais");
    assert_eq!(CLEANUP_MAX_CHOICES, [0, 20, 30, 45, 60]);
    for seconds in CLEANUP_MAX_CHOICES {
        let settings = AppSettings { cleanup_max_seconds: seconds, ..AppSettings::default() };
        let back = AppSettings::from_json(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(back.cleanup_max_seconds, seconds, "{seconds} s : aller-retour");
    }
}

/// Une valeur écrite à la main hors liste devient le choix le plus proche : le menu la connaît toujours.
#[test]
fn a_cleanup_limit_outside_the_list_is_snapped_to_the_nearest_choice() {
    for (written, kept) in [(-5, 0), (3, 0), (10, 0), (11, 20), (26, 30), (40, 45), (100, 60), (100000, 60)] {
        let s = AppSettings::from_json(&format!(r#"{{"cleanupMaxSeconds": {written}}}"#)).unwrap();
        assert_eq!(s.cleanup_max_seconds, kept, "{written} s");
    }
    let s = AppSettings::from_json(r#"{"cleanupMaxSeconds": "beaucoup"}"#).unwrap();
    assert_eq!(s.cleanup_max_seconds, 0, "illisible : jamais");
}

/// D3, règle pure : seuil 30 s → 35 s sautée, 25 s non ; seuil 0 → jamais ; traduction → jamais.
#[test]
fn the_cleanup_limit_rule_skips_only_longer_takes_and_never_a_translation() {
    use scriibe_core::cleaner::skips_long;
    let at = |seconds: i64| AppSettings { cleanup_max_seconds: seconds, ..AppSettings::default() };
    assert!(skips_long(35.0, &at(30), false));
    assert!(!skips_long(25.0, &at(30), false));
    assert!(!skips_long(30.0, &at(30), false), "à la limite : pas sautée");
    assert!(!skips_long(3600.0, &at(0), false), "Jamais");
    assert!(!skips_long(35.0, &at(30), true), "traduction : jamais sautée");
}

/// C1, tâche 2 : « Durée des messages » de la pastille (propre à Scriibe, à l'ordinateur).
#[test]
fn message_duration_defaults_to_ten_seconds_and_is_kept_within_bounds() {
    assert_eq!(AppSettings::default().message_seconds, 10.0);
    let read = |json: &str| AppSettings::from_json(json).unwrap().message_seconds;
    assert_eq!(read(r#"{"language": "fr"}"#), 10.0, "absent : la durée par défaut");
    assert_eq!(read(r#"{"messageSeconds": 20}"#), 20.0);
    assert_eq!(read(r#"{"messageSeconds": 0}"#), 3.0, "trop court pour lire : relevé au minimum");
    assert_eq!(read(r#"{"messageSeconds": 100000}"#), 60.0, "trop long : ramené au maximum");
    assert_eq!(read(r#"{"messageSeconds": "long"}"#), 10.0, "pas un nombre : la durée par défaut");
    assert_eq!(owner_of("messageSeconds"), Some(Owner::Computer));
}

/// Premier contact, tâche 2 (P1, P2) : l'affichage « Essentiel » / « Avancé » est un réglage d'ordinateur ; un fichier existant sans la clé
/// reste en Avancé (l'interface de la 0.29), seul un premier lancement écrit Essentiel (`first_run_settings`, testé dans `crates/platform`).
#[test]
fn the_interface_view_defaults_to_advanced_for_an_existing_file_and_is_a_computer_setting() {
    use scriibe_core::settings::InterfaceView;
    assert_eq!(AppSettings::default().interface_view, InterfaceView::Advanced);
    let read = |json: &str| AppSettings::from_json(json).unwrap().interface_view;
    assert_eq!(read(r#"{"language": "fr", "setupDone": true}"#), InterfaceView::Advanced, "fichier de la 0.29, sans la clé");
    assert_eq!(read("{}"), InterfaceView::Advanced);
    assert_eq!(read(r#"{"interfaceView": "essential"}"#), InterfaceView::Essential);
    assert_eq!(read(r#"{"interfaceView": "advanced"}"#), InterfaceView::Advanced);
    assert_eq!(read(r#"{"interfaceView": "simple"}"#), InterfaceView::Advanced, "valeur inconnue : Avancé, rien n'est caché par erreur");
    assert_eq!(owner_of("interfaceView"), Some(Owner::Computer));
    let essential = AppSettings { interface_view: InterfaceView::Essential, ..AppSettings::default() };
    let back = AppSettings::from_json(&serde_json::to_string(&essential).unwrap()).unwrap();
    assert_eq!(back.interface_view, InterfaceView::Essential);
    assert!(serde_json::to_string(&essential).unwrap().contains(r#""interfaceView":"essential""#));
}
