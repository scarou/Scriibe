//! `scriibe langue verifier` et `scriibe langue liste` : essais de bout en bout par processus, dans un dossier de données jetable.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scriibe(data: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_scriibe")).env("SCRIIBE_DATA", data).args(args).output().expect("lancer scriibe")
}

fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out).into_owned()
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scriibe-langue-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
    }
}

#[test]
fn verifier_accepte_le_pack_it_de_test() {
    let data = temp("ok");
    let out = scriibe(&data, &["langue", "verifier", repo().join("fixtures/packs_ajoutes/it").to_str().unwrap()]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("Pack « it »") && stdout.contains("Verdict : accepté"), "{stdout}");
}

#[test]
fn verifier_refuse_un_pack_qui_bloque_avec_un_code_non_nul() {
    let data = temp("bloque");
    let pack = data.join("pt");
    copy_dir(&repo().join("fixtures/packs_ajoutes/it"), &pack);
    std::fs::write(pack.join("interface.json"), "pas du json").unwrap();
    let out = scriibe(&data, &["langue", "verifier", pack.to_str().unwrap()]);
    assert!(!out.status.success());
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Ce qui bloque") && stdout.contains("Verdict : écarté"), "{stdout}");
}

#[test]
fn verifier_sans_dossier_dit_l_usage() {
    let out = scriibe(&temp("usage"), &["langue", "verifier"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("usage"));
}

#[test]
fn liste_voit_les_packs_poses_dans_le_dossier_de_donnees() {
    let data = temp("liste");
    copy_dir(&repo().join("fixtures/packs_ajoutes/it"), &data.join("langues/it"));
    let bad = data.join("langues/pt");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("langue.json"), "{").unwrap();
    let out = scriibe(&data, &["langue", "liste"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("it : accepté"), "{stdout}");
    assert!(stdout.contains("pt : écarté"), "{stdout}");
    assert!(stdout.contains("fr :") && stdout.contains("es :"), "{stdout}");
}
