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

#[cfg(test)]
mod tests {
    use super::*;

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
