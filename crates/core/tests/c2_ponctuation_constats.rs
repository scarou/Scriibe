//! Chantier C2 (ponctuation et signes dictés), tâche 1 : les constats du diagnostic, un cas reproduit chacun (`docs/CHANTIER_PONCTUATION.md`).
//!
//! Un test `#[ignore]` dit ce qui est **voulu** et échoue aujourd'hui : il se lance avec
//! `cargo test -p scriibe-core --test c2_ponctuation_constats -- --ignored`, et les tâches 2 à 4 le dégagent de `#[ignore]` une fois corrigé.
//! Un test sans `#[ignore]` fige un comportement actuel qui doit rester vrai (garde-fou des tâches suivantes).
//! Les assertions portent sur la présence d'un défaut (« ,, », « !, »…), pas sur le texte exact : le choix de la forme finale est celui des tâches.

use scriibe_core::dictionary::{apply_for, Correction, UserDictionary};
use scriibe_core::spoken_signs::{Active, ListBullet};
use scriibe_core::text::{known_hallucination, looks_clean};
use scriibe_core::word_guard::restore_dictated_words;

fn signed(text: &str) -> String {
    apply_for(&UserDictionary::default(), text, ListBullet::Dash, true, Active::FR).text
}

fn with_dictionary(corrections: &[(&str, &str)], text: &str) -> String {
    let mut dictionary = UserDictionary::default();
    for (heard, written) in corrections {
        dictionary.corrections.push(Correction { heard: (*heard).into(), written: (*written).into() });
    }
    apply_for(&dictionary, text, ListBullet::Dash, true, Active::FR).text
}

// ───────────── 1. Virgules en trop autour des signes dictés ─────────────

/// V1 — Whisper met une virgule de chaque côté d'un signe dicté ; après un signe fermant `! ? ; : …` la virgule d'après reste
/// (« génial!, merci »), alors que celle d'avant saute. Les signes `) ] »` absorbent déjà la leur (sauf mot de liaison, voir V8).
#[test]
fn v1_a_comma_after_a_closing_punctuation_sign_is_absorbed() {
    for (said, bad) in [
        ("C'est génial, point d'exclamation, merci.", "!,"),
        ("Tu viens, point d'interrogation, demain.", "?,"),
        ("Écris, point-virgule, puis la suite.", ";,"),
        ("Voici la liste, deux-points, du pain, du lait.", ":,"),
        ("Merci, points de suspension, enfin voilà.", "…,"),
    ] {
        let out = signed(said);
        assert!(!out.contains(bad), "« {said} » → « {out} » garde « {bad} »");
    }
}

/// V2 — Même cause pour un signe collé (« arobase », « barre oblique », « tilde »…) : seules les blancs sont absorbés, la virgule de
/// Whisper reste de chaque côté (« jean,@, gmail »), et l'adresse n'est pas reconnue.
#[test]
fn v2_commas_around_a_glued_sign_are_absorbed() {
    let out = signed("Mon mail, jean, arobase, gmail.com.");
    assert!(out.contains("jean@gmail.com"), "« {out} »");
}

/// V3 — Signe écrit par le dictionnaire (« Entendu → Écrit » ne produit que de la ponctuation) : la virgule d'avant saute, pas celle d'après.
/// « virgule » → « , » donne « ,, » ; « point » → « . » donne « ., ».
#[test]
fn v3_a_dictionary_punctuation_sign_does_not_double_the_comma() {
    let out = with_dictionary(&[("virgule", ",")], "Bonjour, virgule, Marc, virgule, merci.");
    assert!(!out.contains(",,"), "« {out} »");
    let out = with_dictionary(&[("point", ".")], "Il est parti, point, il revient, point.");
    assert!(!out.contains(".,"), "« {out} »");
}

/// V4 (secondaire) — Un saut de ligne que le moteur a mis autour du signe (Whisper aplatit les siens dans `clean`, pas forcément
/// les autres moteurs) n'est pas absorbé : « (test,⏎), ».
#[test]
fn v4_line_breaks_around_a_sign_are_absorbed() {
    let out = signed("Bonjour,\nouvrez la parenthèse, test,\nfermez la parenthèse,\nmerci.");
    assert!(!out.contains(",\n)") && !out.contains("),"), "« {out} »");
}

/// V5 — La virgule de Whisper après `)` saute sauf devant un mot de liaison (« puis », « et »…) : c'est voulu (héritage de Scribe), mais
/// « (demain), parce que, je suis libre » garde la virgule d'avant « parce que » : à vérifier au banc qu'on n'en perd pas de légitimes.
#[test]
fn v5_comma_kept_before_a_linking_word_after_a_closing_sign() {
    assert_eq!(
        signed("Il a dit, ouvrez les guillemets, bonjour, fermez les guillemets, puis il est parti."),
        "Il a dit «\u{a0}bonjour\u{a0}», puis il est parti."
    );
    assert_eq!(
        signed("Je viens, ouvrez la parenthèse, demain, fermez la parenthèse, parce que, je suis libre."),
        "Je viens (demain), parce que, je suis libre."
    );
}

/// V6 — Le contrôle mot à mot après le modèle ignore la ponctuation : une virgule ajoutée par le modèle n'est jamais défaite.
/// (Garde-fou à connaître avant de toucher à V7 : le contrôle ne peut pas servir à retirer des virgules sans changer son rôle.)
#[test]
fn v6_the_word_guard_does_not_look_at_commas() {
    let dictation = "Bonjour je viens demain parce que je suis libre";
    let model = "Bonjour, je viens demain, parce que, je suis libre.";
    assert_eq!(restore_dictated_words(dictation, model, &[]), model);
}

// ───────────── 2. Signes dictés : ce que « Entendu → Écrit » couvre et ce qui manque ─────────────

/// S1 — « Entendu → Écrit » couvre déjà la ponctuation seule (traitée comme les signes intégrés : espaces recollés, virgule d'avant
/// absorbée) et les symboles (remplacement ordinaire, espaces gardées). Ce qui marche aujourd'hui doit continuer.
#[test]
fn s1_the_dictionary_already_writes_punctuation_and_symbols() {
    assert_eq!(with_dictionary(&[("virgule", ",")], "Bonjour virgule Marc."), "Bonjour, Marc.");
    assert_eq!(with_dictionary(&[("deux points", ":")], "Voici deux points du pain."), "Voici: du pain.");
    assert_eq!(with_dictionary(&[("plus", "+")], "Deux plus trois."), "Deux + trois.");
    assert_eq!(with_dictionary(&[("pour cent", "%")], "Remise de dix pour cent."), "Remise de dix %.");
}

/// S2 — Un symbole du dictionnaire n'a que l'espacement ordinaire : pas moyen de le coller (« dossier/fichier ») comme « barre oblique »
/// ou « arobase » ; la carte « Signes dictés » du carnet du 28/11 demanderait le choix de la nature (collé, espacé, ouvrant, fermant).
#[test]
#[ignore = "constat S2 : « barre verticale » → « | » dans le dictionnaire donne « commande | filtre », jamais « commande|filtre » (pas de nature « collé » pour un signe ajouté)"]
fn s2_a_dictionary_symbol_can_be_glued() {
    // Tâche 2 : « slash » est devenu un signe intégré (collé) ; le constat garde un symbole que la liste intégrée n'a pas.
    assert_eq!(with_dictionary(&[("barre verticale", "|")], "Écris commande barre verticale filtre."), "Écris commande|filtre.");
}

/// S3 — Signes absents de la liste intégrée (français) : « virgule », « point » seul, « point de suspension » au singulier, « slash »,
/// « tiret » dans une phrase, « trait d'union », « plus », « pour cent »… Seuls ceux-ci passent par le dictionnaire. « point de suspension »
/// (singulier) est le plus gênant : avec « point » → « . » dans le dictionnaire il devient « . de suspension ».
#[test]
fn s3_builtin_signs_miss_common_spoken_forms() {
    assert_eq!(signed("Vraiment, point de suspension, je ne sais pas."), "Vraiment… je ne sais pas.");
    assert_eq!(signed("Bonjour virgule Marc."), "Bonjour, Marc.");
}

// ───────────── Tâche 2 : un test par cas corrigé (forme exacte) et ses garde-fous ─────────────

/// Banc de dictée : la phrase « Signes dictés » passe ses contrôles sous les formes que Whisper écrit (sans ponctuation, avec ses virgules,
/// avec des sauts de ligne), et les phrases du banc sans signe dicté ne sont pas changées par les signes intégrés (dont « virgule »).
#[test]
fn t2_the_dictation_bench_does_not_regress() {
    let phrases = scriibe_core::bench::phrases();
    let signs = phrases.iter().find(|p| p.text.contains("ouvrez la parenthèse")).expect("phrase des signes dictés");
    for whisper in [
        "Le colis ouvrez la parenthèse le gros fermez la parenthèse est arrivé point à la ligne merci encore",
        "Le colis, ouvrez la parenthèse, le gros, fermez la parenthèse, est arrivé, point à la ligne, merci encore.",
        "Le colis,\nouvrez la parenthèse, le gros,\nfermez la parenthèse,\nest arrivé. Point à la ligne. Merci encore.",
    ] {
        let out = signed(whisper);
        assert!(signs.failures(&out).is_empty(), "« {whisper} » → « {out} » : {:?}", signs.failures(&out));
    }
    for phrase in phrases.iter().filter(|p| !p.text.contains("ouvrez la parenthèse")) {
        let out = signed(&phrase.text);
        assert!(phrase.failures(&out).len() <= phrase.failures(&phrase.text).len(), "« {} » → « {out} »", phrase.text);
    }
}

/// V1, forme exacte : la virgule d'avant et celle d'après sautent toutes deux ; un point final de Whisper après le signe aussi (déjà vrai).
#[test]
fn t2_v1_exact_output_around_closing_punctuation() {
    for (said, want) in [
        ("C'est génial, point d'exclamation, merci.", "C'est génial! merci."),
        ("Tu viens, point d'interrogation, demain.", "Tu viens? demain."),
        ("Écris, point-virgule, puis la suite.", "Écris; puis la suite."),
        ("Voici la liste, deux-points, du pain, du lait.", "Voici la liste: du pain, du lait."),
        ("Merci, points de suspension, enfin voilà.", "Merci… enfin voilà."),
        ("C'est génial, point d'exclamation.", "C'est génial!"),
    ] {
        assert_eq!(signed(said), want, "« {said} »");
    }
}

/// V2, forme exacte, pour chaque nature collée, espacée ou suffixe : les virgules de Whisper autour sautent, le point final reste.
#[test]
fn t2_v2_commas_around_glued_spaced_and_suffix_signs() {
    for (said, want) in [
        ("Mon mail, jean, arobase, gmail, point com.", "Mon mail, jean@gmail.com."),
        ("Le chemin, dossier, barre oblique, fichier.", "Le chemin, dossier/fichier."),
        ("Le film, Tom, esperluette, Jerry.", "Le film, Tom & Jerry."),
        ("Le dossier, tilde, documents.", "Le dossier~documents."),
    ] {
        assert_eq!(signed(said), want, "« {said} »");
    }
}

/// V3, forme exacte : les entrées « Entendu → Écrit » de ponctuation ne doublent plus la virgule ; l'entrée elle-même n'est pas touchée.
#[test]
fn t2_v3_exact_output_and_the_entries_are_unchanged() {
    let mut dictionary = UserDictionary::default();
    dictionary.corrections.push(Correction { heard: "point".into(), written: ".".into() });
    let before = dictionary.corrections.clone();
    let out = apply_for(&dictionary, "Il est parti, point, il revient, point.", ListBullet::Dash, true, Active::FR).text;
    assert_eq!(out, "Il est parti. il revient.");
    assert_eq!(dictionary.corrections, before);
    // « virgule » est maintenant intégré : une entrée « virgule » → « , » de l'auteur donne le même texte qu'avant, sans « ,, ».
    assert_eq!(with_dictionary(&[("virgule", ",")], "Bonjour, virgule, Marc, virgule, merci."), "Bonjour, Marc, merci.");
}

/// V4, forme exacte : autour du signe fermant, la virgule et le saut de ligne d'avant sautent, celui d'après reste (il coupe la ligne) ;
/// le saut de ligne d'avant un signe ouvrant reste aussi (comme avant la tâche 2).
#[test]
fn t2_v4_exact_output_with_line_breaks() {
    assert_eq!(signed("Bonjour,\nouvrez la parenthèse, test,\nfermez la parenthèse,\nmerci."), "Bonjour,\n(test)\nMerci.");
}

/// S3, nouveaux signes intégrés (forme exacte) et ce qui doit rester du texte.
#[test]
fn t2_s3_new_builtin_signs() {
    for (said, want) in [
        ("Bonjour, virgule, Marc, virgule, merci.", "Bonjour, Marc, merci."),
        ("Le chemin dossier slash fichier.", "Le chemin dossier/fichier."),
        ("Un porte trait d'union monnaie.", "Un porte-monnaie."),
        ("Attends point de suspension.", "Attends…"),
    ] {
        assert_eq!(signed(said), want, "« {said} »");
    }
    for kept in [
        "Il manque une virgule ici.",
        "La virgule est mal placée.",
        "Il fait 2 virgule 5 degrés.",
        "Il fait deux virgule cinq degrés.",
        "Mets un trait d'union entre les deux mots.",
        "Le point de suspension est de trop.",
        "Le point-virgule est mal placé.",
        "Le point virgule est mal placé.",
        "Un slash suffit.",
    ] {
        assert_eq!(signed(kept), kept, "« {kept} » doit rester du texte");
    }
    // Les signes voisins déjà intégrés ne changent pas.
    assert_eq!(signed("Écris, point-virgule, puis la suite."), "Écris; puis la suite.");
    assert_eq!(signed("Le dossier antislash fichier."), "Le dossier\\fichier.");
    assert_eq!(signed("Le dossier back slash fichier."), "Le dossier\\fichier.");
    assert_eq!(signed("Le dossier anti slash fichier."), "Le dossier\\fichier.");
}

// ───────────── 3. « ? » ajouté, oublié ; reprise en « enfin » ─────────────

/// Q1 — Une question dont Whisper a mis un point saute le modèle (« looks_clean ») sauf si elle commence par l'un des 10 débuts de la
/// liste `questionsAvecPoint`. Les mots interrogatifs absents (« comment », « quand », « où », « qui », « quel ») la laissent passer : le
/// modèle n'est pas appelé et le « ? » n'est jamais mis.
#[test]
fn q1_unambiguous_question_words_with_a_period_reach_the_model() {
    for text in ["Comment ça marche.", "Quand tu viens.", "Où est la clé.", "Qui a fini le dossier.", "Quel jour on part."] {
        assert!(!looks_clean(text), "« {text} » : le modèle est sauté, le point reste");
    }
}

/// Tâche 3 (Q1) : mots interrogatifs et inversions qui envoient au modèle une question finie par un point, y compris après une
/// première phrase ; et ce qui doit rester « propre » (mots qui commencent pareil, impératifs, « peut-être »).
#[test]
fn t3_q1_question_starts_and_what_stays_clean() {
    for text in [
        "Quelle heure est-il.",
        "Quels sont les horaires.",
        "Lequel tu préfères.",
        "As-tu fini le rapport.",
        "Viendra-t-il demain.",
        "Avez-vous reçu le devis.",
        "Puis-je passer demain.",
        "Bonjour. Comment tu vas.",
        "Merci ! Où est le dossier.",
    ] {
        assert!(!looks_clean(text), "« {text} » : question finie par un point, le modèle doit être appelé");
    }
    for text in [
        "Commentaire envoyé hier.",
        "Quiche au saumon pour ce soir.",
        "Quelqu'un est passé ce matin.",
        "Rendez-vous demain à dix heures.",
        "Peut-être demain.",
        "Dis-moi quand tu arrives.",
        "Comment ça marche ?",
    ] {
        assert!(looks_clean(text), "« {text} » : rien à corriger, le modèle doit être sauté");
    }
}

/// Q2 — Sans inversion ni mot interrogatif (« Tu viens demain. » / « Il pleut ? »), seule l'intonation distingue la question de
/// l'affirmation : le texte seul ne le dit pas. Rien à corriger dans le code ; ce test fige que le texte reste tel que Whisper l'a écrit
/// (ni « ? » ajouté, ni « ? » retiré) : limite de Whisper, à dire dans l'Aide.
#[test]
fn q2_without_inversion_the_mark_is_left_as_whisper_wrote_it() {
    assert!(looks_clean("Tu viens demain."));
    assert!(looks_clean("Il pleut ?"));
}

/// Q3 — Un texte avec « enfin » (« lundi enfin mardi ») appelle toujours le modèle : la reprise est son travail (en dictée comme
/// en traduction, où elle dépend du modèle de traduction : 3 cas sur 4 en anglais, 1 sur 4 en allemand au banc). Aucun contrôle
/// déterministe ne peut dire si « enfin » est une reprise ou un adverbe (« il est enfin arrivé »).
#[test]
fn q3_enfin_always_goes_to_the_model() {
    assert!(!looks_clean("On se retrouve lundi enfin mardi devant la mairie."));
    assert!(!looks_clean("Il est enfin arrivé."));
}

// ───────────── 4. Phrases inventées sur du silence : variantes que le filtre rate ─────────────

/// F1 — Le filtre compare le texte à une liste exacte (apostrophe droite, une espace, mots entiers) : une apostrophe typographique,
/// une espace ou un point de plus à l'intérieur, un accent oublié ou un « ♪ » suffisent à le contourner.
#[test]
fn f1_spelling_variants_of_a_known_phrase_are_rejected() {
    for text in [
        "Merci d’avoir regardé cette vidéo.",
        "Merci  d'avoir regardé cette vidéo.",
        "Merci. D'avoir regardé cette vidéo.",
        "Merci d'avoir regarde cette vidéo.",
        "Sous-titrage ST’ 501",
        "♪ Musique ♪",
        "Merci d’avoir regardé",
    ] {
        assert!(known_hallucination(text).is_some(), "« {text} » passe le filtre");
    }
}

/// F2 — Variantes plus longues ou voisines des phrases connues (plus de 8 mots, ou une forme proche que la liste n'a pas) : « Thank you
/// for watching this video », « Merci beaucoup d'avoir regardé cette vidéo », « Gracias por ver este video ». La liste exacte ne les
/// couvre pas, et le plafond de 8 mots empêche les fragments de les voir quand la queue s'allonge.
#[test]
fn f2_close_variants_of_a_known_phrase_are_rejected() {
    for text in [
        "Thank you for watching this video.",
        "Merci beaucoup d'avoir regardé cette vidéo.",
        "Gracias por ver este video.",
        "Merci d'avoir regardé cette vidéo et à bientôt pour une prochaine vidéo.",
    ] {
        assert!(known_hallucination(text).is_some(), "« {text} » passe le filtre");
    }
}

/// F3 — Garde-fou pour la tâche 4 : un filtre plus large ne doit pas rejeter une vraie dictée qui commence comme une phrase inventée.
#[test]
fn f3_a_real_dictation_starting_like_a_known_phrase_is_kept() {
    for text in [
        "Merci d'avoir regardé le dossier que je t'ai envoyé hier soir.",
        "Merci d'avoir regardé mon brouillon, je le reprends demain matin avec les remarques.",
        "Merci.",
        "Musique classique ou jazz pour samedi soir ?",
        "Active les sous-titres par défaut dans VLC",
    ] {
        assert_eq!(known_hallucination(text), None, "« {text} » ne doit pas être rejetée");
    }
}

// ───────────── Tâche 4 : un test par variante du filtre, et les vraies phrases proches ─────────────

fn rejected(texts: &[&str]) {
    for text in texts {
        assert!(known_hallucination(text).is_some(), "« {text} » passe le filtre");
    }
}

/// Apostrophe typographique (’ ‘ ʼ) à la place de l'apostrophe droite.
#[test]
fn t4_typographic_apostrophe() {
    rejected(&["Sous-titrage ST’ 501", "Sous-titrage ST‘ 501.", "Merci d’avoir regardé cette vidéo.", "Merci dʼavoir regardé"]);
}

/// Espaces, points, tirets ou symboles en plus (à l'intérieur comme aux bords), casse et accents.
#[test]
fn t4_extra_spaces_dots_and_symbols() {
    rejected(&[
        "Sous-titrage  Société  Radio-Canada",
        "Sous-titrage Société Radio–Canada.",
        "Sous-titrage. Société Radio-Canada.",
        "SOUS-TITRAGE SOCIETE RADIO-CANADA",
        "Sous-titrage ST. 501",
        "♪ Musique ♪",
        "[Musique]",
        "Merci. D'avoir regardé cette vidéo.",
        "Merci d'avoir regarde cette video",
    ]);
}

/// Plus de 8 mots : la phrase connue allongée seulement de mots de formule, en français, anglais et espagnol.
#[test]
fn t4_longer_than_eight_words() {
    rejected(&[
        "Merci d'avoir regardé cette vidéo et à bientôt pour une prochaine vidéo.",
        "Merci beaucoup d'avoir regardé cette vidéo et à bientôt pour la prochaine vidéo.",
        "Thank you so much for watching this video and everyone.",
        "Muchas gracias por ver este video y hasta la próxima.",
    ]);
}

/// Sortie de whisper.cpp turbo q8_0 : les phrases propres à ce modèle n'ont pas pu être relevées dans l'historique (accès refusé à cette
/// exécution) ; ce test prend les formes connues de cette famille, écrites comme un modèle quantifié les sort (apostrophe
/// typographique, ponctuation et espaces aux bords, sous-titres en une ligne).
#[test]
fn t4_q8_0_output_forms() {
    rejected(&[
        "Sous-titres réalisés par la communauté d’Amara.org",
        " Sous-titrage Société Radio-Canada ",
        "Sous-titrage ST' 501 ",
        "Merci d’avoir regardé cette vidéo !",
        "Merci d'avoir regardé cette vidéo...",
    ]);
}

/// Les vraies dictées proches restent : un seul mot hors formule suffit, les fragments ne jouent pas sur un texte long, un mot seul
/// connu (« musique ») ne s'étend pas aux mots de formule.
#[test]
fn t4_real_close_phrases_are_kept() {
    for text in [
        "Merci beaucoup d'avoir regardé mon devis.",
        "Merci d'avoir regardé la vidéo du chantier avant la réunion.",
        "Thank you for watching the kids tonight.",
        "Gracias por ver a mi madre ayer.",
        "La musique.",
        "Musique de fond trop forte.",
        "Sous-titrage des vidéos de la formation à refaire pour lundi, merci.",
        "Peux-tu relire les sous-titres réalisés par l'équipe de Radio-Canada pour la formation de lundi ?",
    ] {
        assert_eq!(known_hallucination(text), None, "« {text} » ne doit pas être effacée");
    }
}

// ───────────── Tâche 5 : majeurs de la relecture ─────────────

/// Relecture n° 1, 2 et 7 : « trait d'union », « virgule », « point de suspension » au sens figuré ou de nom restent du texte.
#[test]
fn t5_figurative_and_noun_uses_stay_text() {
    for kept in [
        "Elle est un véritable trait d'union entre les services.",
        "Ce projet fait trait d'union entre nos deux pays.",
        "Deux traits d'union suffisent.",
        "Un calcul en virgule flottante.",
        "Il a relu chaque virgule du contrat.",
        "Sans changer la moindre virgule.",
        "Vérifie chaque point de suspension du châssis.",
    ] {
        assert_eq!(signed(kept), kept, "« {kept} » doit rester du texte");
    }
    // Le signe dicté marche toujours.
    assert_eq!(signed("Un porte trait d'union monnaie."), "Un porte-monnaie.");
    assert_eq!(signed("Bonjour virgule Marc."), "Bonjour, Marc.");
}

/// Relecture n° 3 : une entrée « Entendu → Écrit » de l'utilisateur dont l'« Entendu » contient un signe ajouté par C2 et qui écrit
/// autre chose garde son effet (le signe intégré lui cède la place) ; elle n'est ni modifiée ni effacée. Une entrée qui écrit le même
/// signe, et une entrée sur un signe de Scribe (« arobase »), ne changent rien.
#[test]
fn t5_user_entries_win_over_the_signs_added_by_c2() {
    assert_eq!(with_dictionary(&[("slash", "barre")], "Écris dossier slash fichier."), "Écris dossier barre fichier.");
    assert_eq!(with_dictionary(&[("virgule", ";")], "Bonjour virgule Marc."), "Bonjour; Marc.");
    assert_eq!(with_dictionary(&[("slash commande", "/commande")], "Tape slash commande maintenant."), "Tape /commande maintenant.");
    assert_eq!(with_dictionary(&[("virgule", ",")], "Bonjour, virgule, Marc."), "Bonjour, Marc.");
    assert_eq!(with_dictionary(&[("arobase", "@")], "jean arobase gmail.com"), "jean@gmail.com");
    // Sans entrée, le signe intégré joue.
    assert_eq!(signed("Écris dossier slash fichier."), "Écris dossier/fichier.");
    let mut dictionary = UserDictionary::default();
    dictionary.corrections.push(Correction { heard: "slash".into(), written: "barre".into() });
    let before = dictionary.corrections.clone();
    let _ = apply_for(&dictionary, "dossier slash fichier", ListBullet::Dash, true, Active::FR);
    assert_eq!(dictionary.corrections, before);
}

/// Relecture n° 5 : en dictée multilingue, « forward-slash » n'est pas cassé par le « slash » français.
#[test]
fn t5_forward_slash_with_a_hyphen_in_multilingual_dictation() {
    let out = apply_for(&UserDictionary::default(), "He used a forward-slash.", ListBullet::Dash, true, Active::BOTH).text;
    assert!(!out.contains("forward-/"), "« {out} »");
}

/// Essai réel du 07/12 (tâche 6) : Whisper écrit déjà le `?` ou le `!` que l'utilisateur dicte ensuite ; un seul signe reste.
#[test]
fn t6_same_closing_sign_written_by_whisper_is_not_doubled() {
    assert_eq!(signed("Bonjour, virgule, Marc, virgule, comment vas-tu ? Point d'interrogation."), "Bonjour, Marc, comment vas-tu?");
    assert_eq!(signed("Génial ! Point d'exclamation, merci."), "Génial! merci.");
    assert_eq!(signed("Tu viens ? Point à la ligne"), "Tu viens ?\n");
}

/// Essai réel du 07/12 (tâche 6) : une entrée « Virgule » → « , » créée avant C2 ne défait plus les gardes du signe intégré.
#[test]
fn t6_user_entry_identical_to_a_c2_sign_keeps_its_guards() {
    let dictionary = UserDictionary {
        corrections: vec![
            Correction { heard: "Virgule".into(), written: ",".into() },
            Correction { heard: "slash".into(), written: "/".into() },
        ],
        ..Default::default()
    };
    let run = |t: &str| apply_for(&dictionary, t, ListBullet::Dash, true, Active::FR).text;
    assert_eq!(run("Un calcul en virgule flottante."), "Un calcul en virgule flottante.");
    assert_eq!(run("Bonjour, virgule, Marc."), "Bonjour, Marc.");
    assert_eq!(run("dans documents, slash projets."), "dans documents/projets.");
    // Le signe « slash » cède à « double slash » → « // » : l'entrée « slash » → « / » doit alors faire le travail.
    let mut dictionary = dictionary;
    dictionary.corrections.push(Correction { heard: "double slash".into(), written: "//".into() });
    let out = apply_for(&dictionary, "dans documents, slash projets.", ListBullet::Dash, true, Active::FR).text;
    assert!(out.contains("documents") && out.contains('/') && !out.contains("slash"), "{out}");
}
