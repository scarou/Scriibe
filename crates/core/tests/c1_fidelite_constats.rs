//! Chantier C1 (fidélité du texte dicté), tâche 1 : les constats du diagnostic du 14/12/2026, un cas reproduit chacun.
//!
//! Même usage que `c2_ponctuation_constats.rs` : un test `#[ignore]` dit ce qui est **voulu** et échoue aujourd'hui ; il se lance
//! avec `cargo test -p scriibe-core --test c1_fidelite_constats -- --ignored`, et la tâche qui corrige le dégage de `#[ignore]`.
//! Un test sans `#[ignore]` fige un comportement actuel qui doit rester vrai.
//! Les textes sont ceux de l'historique réel, rendus anonymes (titre, nom de fichier, adresse).

use scriibe_core::dictionary::{apply_for, Correction, UserDictionary};
use scriibe_core::spoken_signs::{Active, ListBullet};

fn signed(text: &str) -> String {
    apply_for(&UserDictionary::default(), text, ListBullet::Dash, true, Active::FR).text
}

// ───────────── Guillemets doublés après une pause ─────────────

/// G1 — Pause après « ouvrez les guillemets » : Whisper met lui-même la commande entre guillemets (« ouvrez les guillemets »),
/// la règle remplace la commande par « et ceux de Whisper restent : « « » titre ». Historique du 12/12/2026 14:56.
#[test]
#[ignore = "constat G1 du 14/12 : guillemets de Whisper autour de la commande dictée"]
fn g1_quotes_written_by_whisper_around_the_spoken_command_are_absorbed() {
    let out = signed("Par exemple la « ouvrez les guillemets » lecture apaisée, fermez les guillemets, et la suite.");
    assert_eq!(out.matches('«').count(), 1, "un seul guillemet ouvrant : {out}");
    assert_eq!(out.matches('»').count(), 1, "un seul guillemet fermant : {out}");
    assert!(out.contains("«\u{a0}lecture apaisée\u{a0}»"), "{out}");
}

/// G2 — Même famille avec les guillemets droits : Whisper ouvre `"` avant la commande et le ferme après la commande fermante.
/// Historique du 07/12/2026 13:23 (« " « placeholder »" »).
#[test]
#[ignore = "constat G2 du 14/12 : guillemets droits de Whisper autour des commandes dictées"]
fn g2_straight_quotes_written_by_whisper_around_the_spoken_commands_are_absorbed() {
    let out = signed("Voici ce que j'obtiens : \"ouvrez les guillemets, essai, fermez les guillemets\"");
    assert!(!out.contains('"'), "les guillemets droits de Whisper doivent sauter : {out}");
    assert!(out.contains("«\u{a0}essai\u{a0}»"), "{out}");
}

/// G0 — Garde-fou : sans pause, la règle marche (historique du 12/12/2026 22:57).
#[test]
fn g0_spoken_quotes_without_a_pause_stay_right() {
    let out = signed("La tâche, ouvrez les guillemets, lecture apaisée, fermez les guillemets, est maintenant terminée.");
    assert!(out.contains("«\u{a0}lecture apaisée\u{a0}»"), "{out}");
    assert_eq!(out.matches('«').count(), 1, "{out}");
}

// ───────────── Arobase effacée par Whisper, domaine quelconque ─────────────

/// R1 — Whisper efface « arobase » ; le rattrapage `DROPPED_AT` ne connaît que gmail, hotmail et icloud. Une adresse d'un autre
/// domaine reste sans `@` (essai Windows du 08/12/2026). Voulu : rattrapée quand la phrase dit qu'il s'agit d'une adresse.
#[test]
#[ignore = "constat R1 du 14/12 : arobase effacée, domaine autre que gmail, hotmail, icloud"]
fn r1_an_address_of_any_domain_gets_its_at_sign_back_when_the_sentence_says_address() {
    assert_eq!(signed("Mon adresse est jean.exemple.fr"), "Mon adresse est jean@exemple.fr");
    assert_eq!(signed("Écris-moi à jean.dupont.orange.fr"), "Écris-moi à jean.dupont@orange.fr");
    assert_eq!(signed("Mon courriel : marie.exemple.org."), "Mon courriel : marie@exemple.org.");
}

/// R0 — Garde-fou de R1 : sans mot d'adresse, un nom à points reste un site ou un fichier (cas déjà gardés de `arobase_dropped_by_whisper`).
#[test]
fn r0_a_dotted_name_without_address_words_stays_untouched() {
    for keep in ["Voir jean.dupont.fr", "Ouvre le fichier notes.exemple.txt", "Va sur docs.exemple.org pour lire."] {
        assert_eq!(signed(keep), keep);
    }
}

// ───────────── Titre cité à l'infinitif ─────────────

/// I1 — Le « supervisez » vient de Whisper (homophones -er/-ez), pas du modèle : historique du 12/12/2026 08:28, texte brut
/// « sous le titre, ouvre les guillemets, supervisez une idée, fermez les guillemets ». Et si le modèle remet l'infinitif, le
/// contrôle mot à mot du mode Simple le défait : `stems` ne connaît pas les terminaisons -er/-ez/-é, homophones. Voulu : le modèle
/// peut choisir entre ces homophones d'un même verbe (tâche 4 du chantier fidélité).
#[test]
#[ignore = "constat I1 du 14/12 : le contrôle mot à mot défait « Superviser » remis par le modèle"]
fn i1_the_word_check_lets_the_model_turn_a_misheard_imperative_back_into_an_infinitive() {
    let dictation = "On retrouve cette procédure sous le titre « Supervisez une idée ».";
    let model = "On retrouve cette procédure sous le titre « Superviser une idée ».";
    assert_eq!(scriibe_core::word_guard::restore_dictated_words(dictation, model, &[]), model);
}

// ───────────── Dictionnaire personnel en conflit avec une règle intégrée ─────────────
// Ces tests passent : ils figent l'effet du conflit, que le signal de la tâche 5 doit annoncer sans toucher à l'entrée.

fn with_dictionary(corrections: &[(&str, &str)], text: &str) -> String {
    let mut dictionary = UserDictionary::default();
    for (heard, written) in corrections {
        dictionary.corrections.push(Correction { heard: (*heard).into(), written: (*written).into() });
    }
    apply_for(&dictionary, text, ListBullet::Dash, true, Active::FR).text
}

/// K1 — Une entrée qui **contient** un signe intégré et écrit autre chose (« double slash » → « // ») fait céder ce signe pour
/// toute la dictée (`yields_to`) ; l'entrée « slash » → « / » s'applique alors sans les gardes du signe intégré.
#[test]
fn k1_an_entry_containing_a_builtin_sign_makes_it_yield_with_its_guards() {
    let text = "Un mot slash autre et un slash dans la phrase.";
    assert_eq!(with_dictionary(&[], text), "Un mot/autre et un slash dans la phrase.", "règle intégrée seule");
    assert_eq!(
        with_dictionary(&[("slash", "/"), ("double slash", "//")], text),
        "Un mot / autre et un / dans la phrase.",
        "avec les deux entrées, le nom « un slash » devient « un / »"
    );
}

/// K2 — Une entrée dont l'« Entendu » est un mot qu'une règle intégrée ne lit qu'en contexte (« tiré » = puce **après un saut de
/// ligne seulement**, `MISHEARD_BULLET`) s'applique partout, sans ce contexte.
#[test]
fn k2_an_entry_on_a_word_the_rules_read_in_context_applies_everywhere() {
    assert_eq!(with_dictionary(&[], "J'ai tiré la porte."), "J'ai tiré la porte.");
    assert_eq!(with_dictionary(&[("Tiré", "tiret")], "J'ai tiré la porte."), "J'ai tiret la porte.");
}

/// K3 — Une entrée identique à un signe intégré (« Virgule » → « , ») est sautée (`duplicates_builtin`, A2 de C2) : sans effet,
/// en silence ; les gardes du signe intégré tiennent.
#[test]
fn k3_an_entry_identical_to_a_builtin_sign_is_skipped_silently() {
    let text = "Un calcul en virgule flottante, virgule, fin.";
    assert_eq!(with_dictionary(&[("Virgule", ",")], text), with_dictionary(&[], text));
}
