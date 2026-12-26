//! Logique pure du portail FileChooser (Linux), compilée et testée partout : motifs de filtre et adresse `file://` → chemin.
//! L'appel D-Bus lui-même est dans `linux/file_dialog.rs`.

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

/// Les motifs d'un filtre « libellé, motifs » (`"*.bin;*.txt"`) : un par glob, sans les vides.
pub(crate) fn globs(pattern: &str) -> Vec<String> {
    pattern.split(';').map(str::trim).filter(|p| !p.is_empty()).map(str::to_string).collect()
}

/// Le chemin d'une adresse `file:///…` rendue par le portail (`%XX` décodés) ; `None` pour toute autre adresse.
pub(crate) fn uri_to_path(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    // `file://hôte/chemin` : seul l'hôte vide ou `localhost` désigne cette machine.
    let path = match rest.find('/') {
        Some(0) => rest,
        Some(i) if rest[..i].eq_ignore_ascii_case("localhost") => &rest[i..],
        _ => return None,
    };
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = path.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Le lanceur et l'icône du bureau (`applications/<id>.desktop`, `icons/hicolor/scalable/apps/<id>.svg` sous `base`) : le bureau rattache
/// l'identifiant de l'appli à ce fichier (nom affiché dans les fenêtres d'autorisation du portail) et s'en sert de lanceur.
/// Instance isolée (`SCRIIBE_DATA`) : un lanceur ou une icône existants appartiennent à l'installation habituelle et ne sont jamais réécrits ;
/// un fichier absent est créé quand même (aucune installation à abîmer, et sans lui le portail n'afficherait aucun nom).
pub(crate) fn ensure_desktop_files(base: &std::path::Path, app_id: &str, exe: &std::path::Path, icon_svg: &[u8], isolated: bool) {
    let icon = base.join("icons/hicolor/scalable/apps").join(format!("{app_id}.svg"));
    let current = std::fs::read(&icon).ok();
    if current.as_deref() != Some(icon_svg) && !(isolated && current.is_some()) {
        if let Some(dir) = icon.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&icon, icon_svg);
    }
    let path = base.join("applications").join(format!("{app_id}.desktop"));
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=Scriibe\nComment=Dictée vocale\nExec=\"{}\" lancer\nIcon={}\nStartupWMClass=Scriibe\nTerminal=false\nCategories=Utility;Accessibility;\n",
        exe.display(),
        icon.display()
    );
    let old = std::fs::read_to_string(&path).ok();
    // Réécrit seulement s'il manque ou a changé (programme déplacé, ancienne version sans icône) ; jamais s'il existe, en instance isolée.
    if old.as_deref() == Some(content.as_str()) || (isolated && old.is_some()) {
        return;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, content);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un dossier propre à ce test (jamais le vrai dossier personnel), effacé à la fin.
    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("scriibe-lanceur-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const ID: &str = "fr.test.Scriibe";
    const ICONE: &[u8] = b"<svg>nouvelle</svg>";

    fn fichiers(base: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
        (base.join("applications").join(format!("{ID}.desktop")), base.join("icons/hicolor/scalable/apps").join(format!("{ID}.svg")))
    }

    #[test]
    fn lanceur_ordinaire_cree_puis_reecrit_ce_qui_a_change() {
        let s = Scratch::new("ordinaire");
        let (desktop, icon) = fichiers(&s.0);
        ensure_desktop_files(&s.0, ID, std::path::Path::new("/opt/a/scriibe"), ICONE, false);
        assert!(std::fs::read_to_string(&desktop).unwrap().contains("Exec=\"/opt/a/scriibe\" lancer"));
        assert_eq!(std::fs::read(&icon).unwrap(), ICONE);
        ensure_desktop_files(&s.0, ID, std::path::Path::new("/opt/b/scriibe"), ICONE, false);
        assert!(std::fs::read_to_string(&desktop).unwrap().contains("/opt/b/scriibe"));
    }

    /// `SCRIIBE_DATA` absente ou vide réécrit ; définie et non vide laisse l'existant, mais crée ce qui manque.
    #[test]
    fn lanceur_instance_isolee_ne_reecrit_rien_mais_cree_ce_qui_manque() {
        use std::ffi::OsStr;
        let cas: [(&str, Option<&OsStr>, bool); 3] =
            [("absente", None, false), ("vide", Some(OsStr::new("")), false), ("definie", Some(OsStr::new("/tmp/essai")), true)];
        for (nom, variable, attendu) in cas {
            let s = Scratch::new(nom);
            let isolated = crate::storage::is_isolated_value(variable);
            assert_eq!(isolated, attendu, "{nom}");
            let (desktop, icon) = fichiers(&s.0);
            std::fs::create_dir_all(desktop.parent().unwrap()).unwrap();
            std::fs::create_dir_all(icon.parent().unwrap()).unwrap();
            std::fs::write(&desktop, "installation").unwrap();
            std::fs::write(&icon, "ancienne").unwrap();
            ensure_desktop_files(&s.0, ID, std::path::Path::new("/opt/essai/scriibe"), ICONE, isolated);
            let (d, i) = (std::fs::read_to_string(&desktop).unwrap(), std::fs::read(&icon).unwrap());
            if isolated {
                assert_eq!((d.as_str(), i.as_slice()), ("installation", b"ancienne".as_slice()), "{nom}");
            } else {
                assert!(d.contains("/opt/essai/scriibe") && i == ICONE, "{nom}");
            }
        }
        // Absents : créés même en instance isolée.
        let s = Scratch::new("absents");
        let (desktop, icon) = fichiers(&s.0);
        ensure_desktop_files(&s.0, ID, std::path::Path::new("/opt/essai/scriibe"), ICONE, true);
        assert!(desktop.exists() && icon.exists());
    }

    #[test]
    fn globs_split_on_semicolons() {
        assert_eq!(globs("*.bin"), ["*.bin"]);
        assert_eq!(globs("*.bin; *.txt;"), ["*.bin", "*.txt"]);
        assert!(globs("").is_empty());
    }

    #[test]
    fn a_file_uri_becomes_a_decoded_path() {
        assert_eq!(uri_to_path("file:///home/x/sauvegarde.scriibe.json").as_deref(), Some("/home/x/sauvegarde.scriibe.json"));
        assert_eq!(uri_to_path("file:///home/x/Mes%20modes/%C3%A9t%C3%A9.json").as_deref(), Some("/home/x/Mes modes/été.json"));
        assert_eq!(uri_to_path("file://localhost/tmp/a.json").as_deref(), Some("/tmp/a.json"));
    }

    #[test]
    fn anything_else_is_refused() {
        assert_eq!(uri_to_path("https://exemple.org/a.json"), None);
        assert_eq!(uri_to_path("file://autre-machine/tmp/a.json"), None);
        assert_eq!(uri_to_path("file:///tmp/a%2.json"), None);
        assert_eq!(uri_to_path("file:///tmp/%FF.json"), None);
    }
}
