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
fn g1_quotes_written_by_whisper_around_the_spoken_command_are_absorbed() {
    let out = signed("Par exemple la « ouvrez les guillemets » lecture apaisée, fermez les guillemets, et la suite.");
    assert_eq!(out.matches('«').count(), 1, "un seul guillemet ouvrant : {out}");
    assert_eq!(out.matches('»').count(), 1, "un seul guillemet fermant : {out}");
    assert!(out.contains("«\u{a0}lecture apaisée\u{a0}»"), "{out}");
}

/// G2 — Même famille avec les guillemets droits : Whisper ouvre `"` avant la commande et le ferme après la commande fermante.
/// Historique du 07/12/2026 13:23 (« " « placeholder »" »).
#[test]
fn g2_straight_quotes_written_by_whisper_around_the_spoken_commands_are_absorbed() {
    let out = signed("Voici ce que j'obtiens : \"ouvrez les guillemets, essai, fermez les guillemets\"");
    assert!(!out.contains('"'), "les guillemets droits de Whisper doivent sauter : {out}");
    assert!(out.contains("«\u{a0}essai\u{a0}»"), "{out}");
}

/// G3 — Garde-fous de G1 et G2 : un guillemet de la personne, collé à la fin d'un mot ou au début du suivant, reste.
#[test]
fn g3_a_quote_belonging_to_the_speaker_is_never_absorbed() {
    let out = signed("Il a dit \"bonjour\" ouvrez les guillemets essai fermez les guillemets \"merci");
    assert!(out.starts_with("Il a dit \"bonjour\" «\u{a0}essai\u{a0}»"), "{out}");
    assert!(out.ends_with("\"merci"), "{out}");
}

/// G4 — Whisper enferme dans ses guillemets la commande ouvrante et le nom, et pose son guillemet fermant juste avant la commande fermante
/// (rejeu du 14/12/2026, historique du 04/12 23:05) : un seul guillemet ouvrant et un seul fermant ; celui de la personne, collé au mot, reste.
#[test]
fn g4_a_whisper_closing_quote_before_the_closing_command_is_absorbed() {
    let out = signed("Le dossier proposé est « ouvrez les guillemets dossier personnel » fermez les guillemets.");
    assert_eq!(out.matches('«').count(), 1, "{out}");
    assert_eq!(out.matches('»').count(), 1, "{out}");
    let kept = signed("Il dit ouvrez les guillemets \"bonjour\" fermez les guillemets.");
    assert!(kept.contains('"'), "{kept}");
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
fn r1_an_address_of_any_domain_gets_its_at_sign_back_when_the_sentence_says_address() {
    assert_eq!(signed("Mon adresse est jean.exemple.fr"), "Mon adresse est jean@exemple.fr");
    assert_eq!(signed("Écris-moi à jean.dupont.orange.fr"), "Écris-moi à jean.dupont@orange.fr");
    assert_eq!(signed("Mon courriel : marie.exemple.org."), "Mon courriel : marie@exemple.org.");
}

/// R2 — Garde-fou de R1 : même avec un mot d'adresse, une phrase qui parle d'un site, d'une page ou d'un fichier ne reçoit pas d'arobase,
/// ni un `www`, ni un domaine hors de la liste.
#[test]
fn r2_an_address_word_next_to_a_site_does_not_make_an_address() {
    for keep in [
        "L'adresse du site est docs.exemple.org",
        "Mon adresse web est jean.exemple.fr",
        "L'adresse de la page est jean.exemple.fr",
        "Mon adresse est www.exemple.fr",
        "Mon adresse est jean.exemple.xyz",
        "Mon adresse est jean.exemple.fr/accueil",
        "L'adresse de l'API est api.exemple.com",
        "L'adresse du dépôt est github.monorg.com",
    ] {
        assert_eq!(signed(keep), keep);
    }
    // Une adresse déjà écrite ne change pas, ni celle d'un fournisseur connu (rattrapée sans mot d'adresse, comme avant).
    assert_eq!(signed("Mon adresse est jean@exemple.fr"), "Mon adresse est jean@exemple.fr");
    assert_eq!(signed("Voir jean.gmail.com"), "Voir jean@gmail.com");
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

// ───────────── A3 : signes dictés retirés par le modèle (tâche 3) ─────────────

use scriibe_core::spoken_signs::{dictated_signs, DictatedSign};
use scriibe_core::word_guard::restore_dictated_signs;

fn sign(before: &str, sign: char, after: Option<&str>) -> DictatedSign {
    DictatedSign { before: before.into(), sign, after: after.map(Into::into) }
}

/// A3a — Seuls les signes **dits** sont relevés, avec leurs mots voisins ; la ponctuation de Whisper n'en fait pas partie.
#[test]
fn a3a_only_signs_the_speaker_said_are_listed_with_their_neighbour_words() {
    assert_eq!(
        dictated_signs("Bonjour virgule Marc virgule comment vas-tu point d'interrogation", Active::FR),
        [sign("bonjour", ',', Some("marc")), sign("marc", ',', Some("comment")), sign("tu", '?', None)]
    );
    assert_eq!(dictated_signs("Et puis point de suspension on verra bien", Active::FR), [sign("puis", '…', Some("on"))]);
    assert_eq!(dictated_signs("Bonjour, Marc, comment vas-tu ?", Active::FR), []);
    // Accents et majuscules ne comptent pas ; un signe suivi d'un saut de ligne ou collé à autre chose qu'un mot est laissé de côté.
    assert_eq!(dictated_signs("Merci virgule Éric", Active::FR), [sign("merci", ',', Some("eric"))]);
    assert_eq!(dictated_signs("Voici la liste virgule retour à la ligne du lait", Active::FR), []);
}

/// A3b — Un signe retiré revient entre ses deux voisins ; déjà présent ou remplacé par un autre signe fort, il ne bouge pas.
#[test]
fn a3b_a_removed_sign_comes_back_between_its_neighbours_and_nothing_else_moves() {
    let comma = [sign("bonjour", ',', Some("marc"))];
    assert_eq!(restore_dictated_signs("Bonjour Marc, comment vas-tu ?", &comma), "Bonjour, Marc, comment vas-tu ?");
    assert_eq!(restore_dictated_signs("Bonjour, Marc.", &comma), "Bonjour, Marc.", "déjà là");
    assert_eq!(restore_dictated_signs("Bonjour. Marc.", &comma), "Bonjour. Marc.", "un point du modèle n'est pas remplacé");
    assert_eq!(restore_dictated_signs("Bonjour\nMarc", &comma), "Bonjour\nMarc", "un saut de ligne non plus");
    assert_eq!(restore_dictated_signs("Salut Marc", &comma), "Salut Marc", "voisins absents : rien");
    let ellipsis = [sign("puis", '…', Some("on"))];
    assert_eq!(restore_dictated_signs("Et puis, on verra bien.", &ellipsis), "Et puis… on verra bien.");
    let end = [sign("tu", '?', None)];
    assert_eq!(restore_dictated_signs("Comment vas-tu", &end), "Comment vas-tu?");
    assert_eq!(restore_dictated_signs("Comment vas-tu.", &end), "Comment vas-tu?");
    assert_eq!(restore_dictated_signs("Comment vas-tu ?", &end), "Comment vas-tu ?");
    assert_eq!(restore_dictated_signs("Comment vas-tu, mon ami", &end), "Comment vas-tu, mon ami", "pas en milieu de phrase");
}
