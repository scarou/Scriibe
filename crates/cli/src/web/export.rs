//! Export d'un mode personnel (chantier 5) : la page demande, le serveur construit le fichier (liste blanche de `scriibe_core::export`)
//! et l'utilisateur choisit où l'enregistrer : boîte « Enregistrer sous » du système (Windows, macOS ; sous Linux, le portail FileChooser,
//! qui demande lui-même confirmation avant d'écraser). **Sans portail seulement** (pas de D-Bus, pas d'implémentation installée), le
//! fichier va dans le dossier Documents, ou à défaut le dossier personnel, sous un nom qui ne s'écrase pas, et la page affiche le vrai
//! chemin. Le texte de la page (`ui/src/lib/exportwhere.ts`) dit les deux cas, car il ne sait pas à l'avance si le portail répond.

use scriibe_core::export;
use scriibe_core::settings::AppSettings;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Le nom proposé et le texte du fichier pour le mode `id`. `Err` : un message pour la page.
pub(crate) fn prepare(settings: &AppSettings, id: &str, include_examples: bool, now_secs: i64) -> Result<(String, String), String> {
    let mode = settings.custom_modes.iter().find(|m| m.id == id).ok_or("mode inconnu")?;
    let day = export::day_of(now_secs);
    let file = export::modes_export(&[mode], include_examples, super::update::current_version(), &day);
    let text = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())? + "\n";
    Ok((export::mode_file_name(&mode.name, &day), text))
}

/// Écrit `text` dans `dir` sous `name`, puis « 2-name », « 3-name »… : le fichier est **créé** (jamais ouvert pour être tronqué), donc un
/// fichier existant, un lien symbolique ou une course avec un autre processus ne peuvent pas être écrasés. Rend le chemin écrit.
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub(crate) fn write_without_overwriting(dir: &Path, name: &str, text: &str) -> std::io::Result<PathBuf> {
    use std::io::Write;
    for n in 1.. {
        let path = if n == 1 { dir.join(name) } else { dir.join(format!("{n}-{name}")) };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    unreachable!("une suite infinie de numéros finit par un nom libre")
}

/// Le dossier d'enregistrement quand aucune boîte ne s'ouvre (Linux sans portail) : Documents, ou le dossier personnel.
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub(crate) fn fallback_folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?);
    let documents = home.join("Documents");
    Some(if documents.is_dir() { documents } else { home })
}

/// Où enregistrer `name` (selon le système, une des deux variantes ne sert pas).
#[allow(dead_code)]
pub(crate) enum Target {
    /// Un fichier choisi dans la boîte du système (qui a déjà demandé confirmation avant d'écraser).
    File(PathBuf),
    /// Aucune boîte (Linux sans portail) : ce dossier, sans rien écraser.
    Folder(PathBuf),
}

/// Linux : ce que le portail a répondu. Un chemin choisi (la boîte s'est ouverte) ou une annulation sont rendus tels quels ; **seule** une
/// erreur du portail (absent ou muet) renvoie au dossier de repli.
#[allow(dead_code)]
fn target_after_portal(portal: Result<Option<String>, String>, fallback: Option<PathBuf>) -> Result<Option<Target>, String> {
    match portal {
        Ok(Some(path)) => Ok(Some(Target::File(PathBuf::from(path)))),
        Ok(None) => Ok(None),
        Err(_) => Ok(Some(Target::Folder(fallback.ok_or("aucun dossier d’enregistrement trouvé")?))),
    }
}

/// L'endroit choisi par l'utilisateur pour `name` : `None` s'il annule.
pub(crate) fn choose_target(title: &str, name: &str) -> Result<Option<Target>, String> {
    choose_target_of(title, name, ("Fichiers Scriibe (*.scriibe.json)", "*.json"))
}

/// Comme `choose_target`, pour un autre type de fichier (le filtre ne sert que sous Windows ; sur Mac l'extension de `name` suffit).
pub(crate) fn choose_target_of(title: &str, name: &str, filter: (&str, &str)) -> Result<Option<Target>, String> {
    let _ = (title, name, filter);
    #[cfg(windows)]
    {
        let filter = [filter];
        Ok(scriibe_platform::windows::file_dialog::pick_save(title, name, &filter).map(|p| Target::File(PathBuf::from(p))))
    }
    #[cfg(target_os = "macos")]
    {
        Ok(scriibe_platform::macos::file_dialog::pick_save(title, name)?.map(|p| Target::File(PathBuf::from(p))))
    }
    // Linux : le portail FileChooser ; sans portail, le dossier de repli, sans rien écraser.
    #[cfg(target_os = "linux")]
    {
        let filter = [filter];
        target_after_portal(scriibe_platform::linux::file_dialog::pick_save(title, name, &filter), fallback_folder())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        Ok(Some(Target::Folder(fallback_folder().ok_or("aucun dossier d’enregistrement trouvé")?)))
    }
}

/// `{"ok": true, "saved": true, "path": …}`, `{"ok": true, "saved": false}` si l'utilisateur annule, ou `{"ok": false, "error": …}`.
pub(crate) fn export_mode(settings: &AppSettings, input: &Value) -> Value {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let (name, text) = match prepare(settings, input["id"].as_str().unwrap_or(""), input["examples"].as_bool().unwrap_or(true), now) {
        Ok(v) => v,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    let written = match choose_target("Enregistrer le mode", &name) {
        Ok(Some(Target::File(path))) => std::fs::write(&path, text).map(|()| path),
        Ok(Some(Target::Folder(dir))) => write_without_overwriting(&dir, &name, &text),
        Ok(None) => return json!({"ok": true, "saved": false}),
        Err(e) => return json!({"ok": false, "error": e}),
    };
    match written {
        Ok(path) => json!({"ok": true, "saved": true, "path": path.to_string_lossy()}),
        Err(_) => json!({"ok": false, "error": "enregistrement impossible : l’emplacement choisi n’est pas accessible en écriture"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scriibe_core::modes::{CustomMode, Fidelity, ModeExample};

    fn settings_with(mode: &CustomMode) -> AppSettings {
        AppSettings { custom_modes: vec![mode.clone()], ..AppSettings::default() }
    }

    #[test]
    fn the_file_for_a_mode_has_the_agreed_name_and_content() {
        let mut mode = CustomMode::new("SMS", "Court.", Fidelity::Light);
        mode.examples = vec![ModeExample::new("a", "b")];
        let (name, text) = prepare(&settings_with(&mode), &mode.id, true, 1_700_000_000).unwrap();
        assert_eq!(name, "scriibe-mode-sms-2023-11-14.scriibe.json");
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["kind"], "modes");
        assert_eq!(value["content"]["customModes"][0]["examples"].as_array().unwrap().len(), 1);
        let (_, without) = prepare(&settings_with(&mode), &mode.id, false, 1_700_000_000).unwrap();
        assert!(serde_json::from_str::<Value>(&without).unwrap()["content"]["customModes"][0]["examples"].as_array().unwrap().is_empty());
    }

    /// Sous Linux : la boîte du portail quand elle répond, le dossier de repli seulement sans portail.
    #[test]
    fn linux_uses_the_portal_box_and_falls_back_to_a_folder_only_without_portal() {
        let docs = Some(Path::new("home").join("Documents"));
        match target_after_portal(Ok(Some("/x/m.scriibe.json".into())), docs.clone()) {
            Ok(Some(Target::File(p))) => assert_eq!(p, PathBuf::from("/x/m.scriibe.json")),
            _ => panic!("la boîte choisie doit donner un fichier"),
        }
        assert!(
            matches!(target_after_portal(Ok(None), docs.clone()), Ok(None)),
            "annuler n'enregistre rien et ne bascule pas sur le repli"
        );
        match target_after_portal(Err("pas de portail".into()), docs.clone()) {
            Ok(Some(Target::Folder(d))) => assert_eq!(Some(d), docs),
            _ => panic!("sans portail, le dossier de repli"),
        }
        assert!(target_after_portal(Err("pas de portail".into()), None).is_err(), "sans portail ni dossier, une erreur dite");
    }

    #[test]
    fn an_unknown_mode_is_refused() {
        assert_eq!(prepare(&AppSettings::default(), "inconnu", true, 0), Err("mode inconnu".to_string()));
    }

    #[test]
    fn an_existing_file_is_never_overwritten_by_the_fallback() {
        let dir = std::env::temp_dir().join(format!("scriibe-export-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = write_without_overwriting(&dir, "m.scriibe.json", "un").unwrap();
        let second = write_without_overwriting(&dir, "m.scriibe.json", "deux").unwrap();
        let third = write_without_overwriting(&dir, "m.scriibe.json", "trois").unwrap();
        assert_eq!(
            (first.file_name().unwrap(), second.file_name().unwrap(), third.file_name().unwrap()),
            ("m.scriibe.json".as_ref(), "2-m.scriibe.json".as_ref(), "3-m.scriibe.json".as_ref())
        );
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "un", "le premier fichier n'a pas bougé");
        assert_eq!(std::fs::read_to_string(&third).unwrap(), "trois");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
