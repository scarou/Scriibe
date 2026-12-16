//! Les messages du programme qui renvoient à une page ou à une carte (chantier C1, messages et pastille) : chaque jeton `{page:…}` ou
//! `{carte:…}` écrit dans les sources Rust (code et tests) vise une page ou une carte du registre `data/menus.json`. Le test de l'interface
//! (`ui/src/lib/menus.test.ts`) fait la même vérification pour la page et les packs de langue, et tient le registre d'accord avec les menus.

use scriibe_core::menus;
use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != "node_modules" {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_token_written_in_the_rust_sources_points_at_a_page_or_a_card() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    rust_files(crates, &mut files);
    assert!(files.len() > 50, "la lecture des sources Rust ne trouve presque rien");
    let mut bad = Vec::new();
    let mut seen = 0;
    for file in files {
        // Le registre écrit des jetons faux exprès dans ses propres tests ; ce fichier-ci les décrit.
        if file.ends_with("core/src/menus.rs") || file.ends_with("core/tests/menus_messages.rs") {
            continue;
        }
        // `{{page:style}}` dans un `format!` donne `{page:style}`.
        let text = fs::read_to_string(&file).unwrap().replace("{{", "{").replace("}}", "}");
        for (kind, id) in menus::tokens(&text) {
            let ok = match kind {
                "page" => menus::page_exists(id),
                "carte" => menus::card_exists(id),
                _ => continue,
            };
            seen += 1;
            if !ok {
                bad.push(format!("{} : {{{kind}:{id}}}", file.display()));
            }
        }
    }
    assert!(seen > 10, "les messages du programme citent des pages : {seen} jetons trouvés");
    assert!(bad.is_empty(), "jetons qui ne visent ni une page ni une carte :\n{}", bad.join("\n"));
}

#[test]
fn a_message_resolves_to_a_path_built_from_the_menu_labels() {
    let message = scriibe_core::offline::DEEPGRAM;
    assert!(message.contains("{page:engines}"));
    let shown = menus::resolve_fr(message);
    assert!(shown.contains("Configurer → Moteurs et modèles"), "{shown}");
    assert!(!shown.contains("{page:"), "{shown}");
}
