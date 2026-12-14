//! Chantier C1, tâche 5 : le signal d'une entrée du dictionnaire personnel qui contredit un comportement programmé
//! (`dictionary::conflicts`). Les trois sortes figées par `k1_`, `k2_` et `k3_` de `c1_fidelite_constats.rs`, plus ce que le signal ne
//! doit jamais faire : sortir pour une entrée sans conflit, toucher à l'entrée, annoncer autre chose que ce que la dictée fera.

use scriibe_core::dictionary::{apply_for, conflicts, Conflict, ConflictKind, Correction, UserDictionary};
use scriibe_core::spoken_signs::{Active, ListBullet};

fn dictionary(corrections: &[(&str, &str)]) -> UserDictionary {
    let mut dictionary = UserDictionary::default();
    for (heard, written) in corrections {
        dictionary.corrections.push(Correction { heard: (*heard).into(), written: (*written).into() });
    }
    dictionary
}

fn kinds(corrections: &[(&str, &str)], active: Active) -> Vec<(usize, ConflictKind, String)> {
    conflicts(&dictionary(corrections), active).into_iter().map(|c| (c.index, c.kind, c.subject)).collect()
}

/// Une entrée qui contient « slash » et écrit autre chose fait céder le signe : avertissement, avec le signe concerné.
#[test]
fn an_entry_containing_a_builtin_sign_is_reported_as_yielding() {
    assert_eq!(
        kinds(&[("slash", "/"), ("double slash", "//")], Active::FR),
        [(1, ConflictKind::Yields, "slash".to_string())],
        "« slash » → « / » n'est plus un doublon (le signe cède) : seule « double slash » est signalée"
    );
    let found = conflicts(&dictionary(&[("double slash", "//")]), Active::FR);
    assert_eq!(found[0].example, Some(("un slash".into(), "un /".into())));
}

/// « tiré » est lu en puce après un saut de ligne seulement : l'entrée sur ce mot, entier, est signalée, avec un exemple sûr.
#[test]
fn an_entry_on_a_word_read_only_in_context_is_reported_with_an_example() {
    let found = conflicts(&dictionary(&[("Tiré", "tiret")]), Active::FR);
    assert_eq!(
        found,
        [Conflict {
            index: 0,
            kind: ConflictKind::Context,
            subject: "tiré".into(),
            example: Some(("J'ai tiré".into(), "J'ai tiret".into())),
        }]
    );
    // Sans exemple sûr dans le pack, pas d'exemple.
    let found = conflicts(&dictionary(&[("pus", "Opus")]), Active::FR);
    assert_eq!((found[0].kind, found[0].example.clone()), (ConflictKind::Context, None));
}

/// Seul l'« Entendu » **entier** compte : « tiret du 6 » ou « j'ai tiré » ne sont pas le mot lu en contexte.
#[test]
fn only_the_whole_heard_text_counts_for_a_word_read_in_context() {
    assert_eq!(kinds(&[("tiret du 6", "-"), ("j'ai tiré", "j'ai tiré")], Active::FR), []);
    assert_eq!(kinds(&[("tiré", "tiré")], Active::FR), [], "une entrée qui ne change rien ne contredit rien");
}

/// Une entrée identique à un signe intégré est sautée par la dictée : information.
#[test]
fn an_entry_identical_to_a_builtin_sign_is_reported_as_a_duplicate() {
    assert_eq!(kinds(&[("Virgule", ",")], Active::FR), [(0, ConflictKind::Duplicate, String::new())]);
}

/// Aucun signal pour des entrées ordinaires, ni pour un signe d'une langue qui n'est pas dictée, ni sans langue (texte traduit).
#[test]
fn ordinary_entries_and_inactive_languages_give_no_signal() {
    assert_eq!(kinds(&[("Cloud", "Claude"), ("6 juin", "ci-joint")], Active::FR), []);
    assert_eq!(kinds(&[("Tiré", "tiret")], Active::EN), [], "les mots lus en contexte sont ceux de la langue dictée");
    assert_eq!(kinds(&[("Tiré", "tiret")], Active::NEUTRAL), []);
    assert_eq!(kinds(&[("Virgule", ",")], Active::ES), []);
}

/// Le signal dit ce que la dictée fait : le doublon est bien sauté, le signe bien cédé, le mot bien remplacé partout.
#[test]
fn the_signal_matches_what_the_dictation_does() {
    let apply =
        |corrections: &[(&str, &str)], text: &str| apply_for(&dictionary(corrections), text, ListBullet::Dash, true, Active::FR).text;
    let text = "Un calcul en virgule flottante, virgule, fin.";
    assert_eq!(apply(&[("Virgule", ",")], text), apply(&[], text), "doublon : sans effet");
    assert_eq!(apply(&[("Tiré", "tiret")], "J'ai tiré la porte."), "J'ai tiret la porte.", "contexte : remplacé partout");
    let with_conflict = apply(&[("slash", "/"), ("double slash", "//")], "Un slash dans la phrase.");
    assert_eq!(with_conflict, "Un / dans la phrase.", "cède : le signe s'applique sans ses précautions");
    assert_ne!(with_conflict, apply(&[], "Un slash dans la phrase."), "cède : le comportement change");
}

/// Le signal ne modifie jamais le dictionnaire : mêmes entrées avant et après, dans le même ordre.
#[test]
fn the_signal_never_changes_the_dictionary() {
    let before = dictionary(&[("slash", "/"), ("double slash", "//"), ("Tiré", "tiret"), ("Virgule", ",")]);
    let copy = before.clone();
    assert_eq!(conflicts(&before, Active::FR).len(), 3);
    assert_eq!(before, copy);
}
