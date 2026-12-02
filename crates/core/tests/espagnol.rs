//! Langue de dictée espagnole (tâche 14 du chantier « retour du bêta-testeur ») : cas `espagnol-001` à `espagnol-024` de
//! `fixtures/espagnol.json` et leurs invariants. Propres à Scriibe : Scribe n'a pas l'espagnol (`docs/ECARTS.md`).
//!
//! Invariants vérifiés ailleurs (le banc de fixtures exige que ce dossier les cite) :
//! - espagnol-008 : `crates/engines/tests/services.rs` (`espagnol_008_whisper_and_deepgram_are_asked_for_spanish`) ;
//! - espagnol-009 : `crates/cli/src/assistant.rs` (`a_system_in_spanish_gets_the_spanish_language_at_first_launch_only`) ;
//! - espagnol-021 : `crates/engines/tests/services.rs` (`espagnol_021_the_word_by_word_check_is_off_in_spanish_and_on_in_french`) ;
//! - espagnol-023 et espagnol-024 : `crates/pipeline/tests/dictation.rs`.

use scriibe_core::cleaner::{self, messages_for_mode_in, messages_in, warm_up_messages, PromptLanguage};
use scriibe_core::lang::LinguaGuesser;
use scriibe_core::modes::{CustomMode, Fidelity, RewriteMode};
use scriibe_core::settings::{AppSettings, DictationLanguage};
use scriibe_core::translation::TranslationLanguage;

/// espagnol-001 : l'empreinte espagnole est figée (changer un texte de `prompt_text_es.rs` la change, voulu ou non).
#[test]
fn espagnol_001_the_spanish_fingerprint_is_frozen() {
    assert_eq!(cleaner::built_in_prompts_fingerprint_es(), "803836907f9c19e9");
}

/// espagnol-002 : la consigne française ne bouge pas, quelle que soit la langue des réglages.
#[test]
fn espagnol_002_the_french_fingerprint_does_not_move_with_the_language_set_to_spanish() {
    let _spanish = AppSettings { language: DictationLanguage::Es, ..AppSettings::default() };
    assert_eq!(cleaner::built_in_prompts_fingerprint(), "4ed86f0c1c154918");
    assert_ne!(cleaner::built_in_prompts_fingerprint(), cleaner::built_in_prompts_fingerprint_es());
}

/// espagnol-003 : tout ce qui précède la dictée est identique d'une dictée à l'autre (mémoire du serveur), pour chaque mode.
#[test]
fn espagnol_003_everything_before_the_dictation_is_the_same_in_spanish() {
    let words = vec!["Claude Code".to_string()];
    for mode in RewriteMode::ALL {
        let a = messages_for_mode_in("eh primera dictada", &words, mode, PromptLanguage::Es);
        let b = messages_for_mode_in("segunda dictada muy distinta de la primera", &words, mode, PromptLanguage::Es);
        assert_eq!(a.len(), b.len(), "{mode:?}");
        assert_eq!(a[..a.len() - 1], b[..b.len() - 1], "{mode:?}");
        assert_ne!(a.last(), b.last());
    }
}

/// espagnol-007 : « plusieurs langues » garde la consigne française, octet pour octet, et le préchauffage la lit.
#[test]
fn espagnol_007_multi_keeps_the_french_prompt() {
    assert_eq!(PromptLanguage::of(DictationLanguage::Multi), PromptLanguage::Fr);
    assert_eq!(PromptLanguage::of(DictationLanguage::Fr), PromptLanguage::Fr);
    assert_eq!(PromptLanguage::of(DictationLanguage::En), PromptLanguage::Fr);
    assert_eq!(PromptLanguage::of(DictationLanguage::Es), PromptLanguage::Es);
    let multi = AppSettings { language: DictationLanguage::Multi, ..AppSettings::default() };
    let fr = AppSettings::default();
    assert_eq!(warm_up_messages(&multi, &[], None), warm_up_messages(&fr, &[], None));
    let profile = RewriteMode::Formal.profile();
    assert_eq!(
        messages_in("dictée", &[], &profile, PromptLanguage::of(DictationLanguage::Multi)),
        cleaner::messages("dictée", &[], &profile)
    );
}

/// espagnol-022 : « resté tel quel » se mesure dans la langue de la dictée.
#[test]
fn espagnol_022_a_translation_left_in_spanish_is_refused() {
    let guesser = LinguaGuesser::default();
    let dictated = "eh puedes enviarme el informe mañana por la tarde";
    let left_as_is = "¿Podrías mandarme el documento mañana por la tarde?";
    assert!(!cleaner::accepts_translation_from(dictated, left_as_is, TranslationLanguage::En, DictationLanguage::Es, &guesser));
    let translated = "Can you send me the report tomorrow afternoon?";
    assert!(cleaner::accepts_translation_from(dictated, translated, TranslationLanguage::En, DictationLanguage::Es, &guesser));
    // Vers l'espagnol depuis une dictée espagnole : le texte laissé en espagnol n'est pas une faute.
    assert!(cleaner::accepts_translation_from(dictated, left_as_is, TranslationLanguage::Es, DictationLanguage::Es, &guesser));
    // Dictée française : comme avant (les cas `translation_guard-*` le rejouent).
    let french = "euh tu peux m'envoyer le rapport demain après-midi";
    assert!(!cleaner::accepts_translation_from(
        french,
        "Peux-tu m'adresser le document demain dans l'après-midi ?",
        TranslationLanguage::En,
        DictationLanguage::Fr,
        &guesser
    ));
}

#[test]
fn a_built_in_style_is_written_in_spanish_but_a_personal_sentence_stays_as_written() {
    let formal = messages_for_mode_in("dictado", &[], RewriteMode::Formal, PromptLanguage::Es);
    assert!(formal[0].content.contains("- Estilo: Escribe en un español culto y elegante"), "{}", formal[0].content);
    assert!(!formal[0].content.contains("Écris"));
    let mut custom = CustomMode::new("Mío", "Escribe como un pirata.", Fidelity::Reformulated).profile();
    custom.examples = scriibe_core::modes::Examples::None;
    let sent = messages_in("dictado", &[], &custom, PromptLanguage::Es);
    assert!(sent[0].content.contains("- Estilo: Escribe como un pirata. Puedes reformular"), "{}", sent[0].content);
    // Un mode fidèle avec une consigne en plus : « Indicación adicional », puis la ligne de fidélité.
    let faithful = CustomMode::new("Fiel", "Tutea siempre.", Fidelity::Light).profile();
    let sent = messages_in("dictado", &[], &faithful, PromptLanguage::Es);
    assert!(sent[0].content.contains("- Indicación adicional: Tutea siempre.\n- Conserva el sentido"), "{}", sent[0].content);
    assert!(sent[0].content.contains("- Elimina solo las vacilaciones"));
}

#[test]
fn calm_mode_gets_its_spanish_examples_and_the_french_ones_stay_french() {
    let es = messages_for_mode_in("dictado", &[], RewriteMode::Calm, PromptLanguage::Es);
    assert_eq!(es.len(), 2 + 3 * 2);
    assert!(es[1].content.contains("nunca estás cuando te necesito"), "{}", es[1].content);
    assert!(es[0].content.contains("comunicación no violenta"));
    let fr = messages_for_mode_in("dictée", &[], RewriteMode::Calm, PromptLanguage::Fr);
    assert!(fr[1].content.contains("t'es jamais là"));
}

#[test]
fn spanish_gets_the_gender_line_before_the_language_line_only_in_a_mode_that_rewrites() {
    let mut profile = RewriteMode::Tech.profile();
    profile.speaker = scriibe_core::modes::Gender::Masculine;
    let prompt = cleaner::system_prompt_in(&[], &profile, PromptLanguage::Es);
    assert!(prompt.contains("es un hombre: concuerda en masculino"), "{prompt}");
    let mut simple = RewriteMode::Simple.profile();
    simple.speaker = scriibe_core::modes::Gender::Feminine;
    assert!(!cleaner::system_prompt_in(&[], &simple, PromptLanguage::Es).contains("una mujer"));
}

#[test]
fn spanish_vocabulary_and_wrapping() {
    let words = vec!["Claude Code".to_string(), String::new()];
    let sent = messages_for_mode_in("hola", &words, RewriteMode::Simple, PromptLanguage::Es);
    assert!(sent[0].content.contains("escríbelo exactamente así: Claude Code. Nunca añadas un término que no esté en el dictado."));
    assert!(sent.last().unwrap().content.starts_with("<dictado>\nhola\n</dictado>\nReescribe este dictado de forma limpia."));
    let styled = messages_for_mode_in("hola", &[], RewriteMode::Sales, PromptLanguage::Es);
    assert!(styled.last().unwrap().content.contains("Reescribe este dictado con el estilo pedido, sin añadir nada."));
}

#[test]
fn the_guard_reads_spanish_questions_and_ignores_the_opening_marks() {
    use cleaner::accepts_for_mode_in as accepts;
    let es = DictationLanguage::Es;
    assert!(accepts(
        "eh puedes resumirme este documento en tres puntos",
        "¿Puedes resumirme este documento en tres puntos?",
        RewriteMode::Simple,
        es
    ));
    // « ¡Sí! » n'est pas une réponse quand la dictée l'a dit.
    assert!(accepts("sí vale nos vemos mañana", "¡Sí, vale, nos vemos mañana!", RewriteMode::Simple, es));
    assert!(!accepts("nos vemos mañana a las diez", "Vale, perfecto, nos vemos mañana a las diez.", RewriteMode::Simple, es));
    // Le garde-fou français ne change pas : « Vale » n'y est pas un mot de réponse.
    assert!(accepts(
        "nos vemos mañana a las diez",
        "Vale, perfecto, nos vemos mañana a las diez.",
        RewriteMode::Simple,
        DictationLanguage::Fr
    ));
    // Hésitation espagnole en dictée courte : « eh » n'est pas un mot perdu.
    assert!(accepts("eh vienes mañana", "¿Vienes mañana?", RewriteMode::Simple, es));
}

#[test]
fn spanish_dictation_does_not_get_french_or_english_signs() {
    use scriibe_core::spoken_signs::{apply_for, Active, ListBullet};
    let said = "Hola ouvrez la parenthèse bien fermez la parenthèse y open bracket x close bracket";
    assert_eq!(apply_for(said, ListBullet::Dash, true, Active::ES), said, "aucun signe français ni anglais en es");
    assert_ne!(apply_for(said, ListBullet::Dash, true, Active::FR), said);
    // `multi` garde les signes français et anglais comme avant.
    assert_ne!(apply_for(said, ListBullet::Dash, true, Active::BOTH), said);
    assert_eq!(apply_for(said, ListBullet::Dash, true, Active::of(DictationLanguage::Es)), said);
}
