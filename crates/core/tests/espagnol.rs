//! Langue de dictée espagnole (tâches 14 et 15 du chantier « retour du bêta-testeur ») : cas `espagnol-001` à `espagnol-024` (consigne,
//! garde-fous) puis `espagnol-101` à `espagnol-135` (signes et commandes) de `fixtures/espagnol.json` et leurs invariants. Propres à Scriibe : Scribe n'a pas l'espagnol (`docs/ECARTS.md`).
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
    let _spanish = AppSettings { language: DictationLanguage::ES, ..AppSettings::default() };
    assert_eq!(cleaner::built_in_prompts_fingerprint(), "4ed86f0c1c154918");
    assert_ne!(cleaner::built_in_prompts_fingerprint(), cleaner::built_in_prompts_fingerprint_es());
}

/// espagnol-003 : tout ce qui précède la dictée est identique d'une dictée à l'autre (mémoire du serveur), pour chaque mode.
#[test]
fn espagnol_003_everything_before_the_dictation_is_the_same_in_spanish() {
    let words = vec!["Claude Code".to_string()];
    for mode in RewriteMode::ALL {
        let a = messages_for_mode_in("eh primera dictada", &words, mode, PromptLanguage::ES);
        let b = messages_for_mode_in("segunda dictada muy distinta de la primera", &words, mode, PromptLanguage::ES);
        assert_eq!(a.len(), b.len(), "{mode:?}");
        assert_eq!(a[..a.len() - 1], b[..b.len() - 1], "{mode:?}");
        assert_ne!(a.last(), b.last());
    }
}

/// espagnol-007 : « plusieurs langues » garde la consigne française, octet pour octet, et le préchauffage la lit.
#[test]
fn espagnol_007_multi_keeps_the_french_prompt() {
    assert_eq!(PromptLanguage::of(DictationLanguage::MULTI), PromptLanguage::FR);
    assert_eq!(PromptLanguage::of(DictationLanguage::FR), PromptLanguage::FR);
    assert_eq!(PromptLanguage::of(DictationLanguage::EN), PromptLanguage::FR);
    assert_eq!(PromptLanguage::of(DictationLanguage::ES), PromptLanguage::ES);
    let multi = AppSettings { language: DictationLanguage::MULTI, ..AppSettings::default() };
    let fr = AppSettings::default();
    assert_eq!(warm_up_messages(&multi, &[], None), warm_up_messages(&fr, &[], None));
    let profile = RewriteMode::Formal.profile();
    assert_eq!(
        messages_in("dictée", &[], &profile, PromptLanguage::of(DictationLanguage::MULTI)),
        cleaner::messages("dictée", &[], &profile)
    );
}

/// espagnol-022 : « resté tel quel » se mesure dans la langue de la dictée.
#[test]
fn espagnol_022_a_translation_left_in_spanish_is_refused() {
    let guesser = LinguaGuesser::default();
    let dictated = "eh puedes enviarme el informe mañana por la tarde";
    let left_as_is = "¿Podrías mandarme el documento mañana por la tarde?";
    assert!(!cleaner::accepts_translation_from(dictated, left_as_is, TranslationLanguage::En, DictationLanguage::ES, &guesser));
    let translated = "Can you send me the report tomorrow afternoon?";
    assert!(cleaner::accepts_translation_from(dictated, translated, TranslationLanguage::En, DictationLanguage::ES, &guesser));
    // Vers l'espagnol depuis une dictée espagnole : le texte laissé en espagnol n'est pas une faute.
    assert!(cleaner::accepts_translation_from(dictated, left_as_is, TranslationLanguage::Es, DictationLanguage::ES, &guesser));
    // Dictée française : comme avant (les cas `translation_guard-*` le rejouent).
    let french = "euh tu peux m'envoyer le rapport demain après-midi";
    assert!(!cleaner::accepts_translation_from(
        french,
        "Peux-tu m'adresser le document demain dans l'après-midi ?",
        TranslationLanguage::En,
        DictationLanguage::FR,
        &guesser
    ));
}

#[test]
fn a_built_in_style_is_written_in_spanish_but_a_personal_sentence_stays_as_written() {
    let formal = messages_for_mode_in("dictado", &[], RewriteMode::Formal, PromptLanguage::ES);
    assert!(formal[0].content.contains("- Estilo: Escribe en un español culto y elegante"), "{}", formal[0].content);
    assert!(!formal[0].content.contains("Écris"));
    let mut custom = CustomMode::new("Mío", "Escribe como un pirata.", Fidelity::Reformulated).profile();
    custom.examples = scriibe_core::modes::Examples::None;
    let sent = messages_in("dictado", &[], &custom, PromptLanguage::ES);
    assert!(sent[0].content.contains("- Estilo: Escribe como un pirata. Puedes reformular"), "{}", sent[0].content);
    // Un mode fidèle avec une consigne en plus : « Indicación adicional », puis la ligne de fidélité.
    let faithful = CustomMode::new("Fiel", "Tutea siempre.", Fidelity::Light).profile();
    let sent = messages_in("dictado", &[], &faithful, PromptLanguage::ES);
    assert!(sent[0].content.contains("- Indicación adicional: Tutea siempre.\n- Conserva el sentido"), "{}", sent[0].content);
    assert!(sent[0].content.contains("- Elimina solo las vacilaciones"));
}

#[test]
fn calm_mode_gets_its_spanish_examples_and_the_french_ones_stay_french() {
    let es = messages_for_mode_in("dictado", &[], RewriteMode::Calm, PromptLanguage::ES);
    assert_eq!(es.len(), 2 + 3 * 2);
    assert!(es[1].content.contains("nunca estás cuando te necesito"), "{}", es[1].content);
    assert!(es[0].content.contains("comunicación no violenta"));
    let fr = messages_for_mode_in("dictée", &[], RewriteMode::Calm, PromptLanguage::FR);
    assert!(fr[1].content.contains("t'es jamais là"));
}

#[test]
fn spanish_gets_the_gender_line_before_the_language_line_only_in_a_mode_that_rewrites() {
    let mut profile = RewriteMode::Tech.profile();
    profile.speaker = scriibe_core::modes::Gender::Masculine;
    let prompt = cleaner::system_prompt_in(&[], &profile, PromptLanguage::ES);
    assert!(prompt.contains("es un hombre: concuerda en masculino"), "{prompt}");
    let mut simple = RewriteMode::Simple.profile();
    simple.speaker = scriibe_core::modes::Gender::Feminine;
    assert!(!cleaner::system_prompt_in(&[], &simple, PromptLanguage::ES).contains("una mujer"));
}

#[test]
fn spanish_vocabulary_and_wrapping() {
    let words = vec!["Claude Code".to_string(), String::new()];
    let sent = messages_for_mode_in("hola", &words, RewriteMode::Simple, PromptLanguage::ES);
    assert!(sent[0].content.contains("escríbelo exactamente así: Claude Code. Nunca añadas un término que no esté en el dictado."));
    assert!(sent.last().unwrap().content.starts_with("<dictado>\nhola\n</dictado>\nReescribe este dictado de forma limpia."));
    let styled = messages_for_mode_in("hola", &[], RewriteMode::Sales, PromptLanguage::ES);
    assert!(styled.last().unwrap().content.contains("Reescribe este dictado con el estilo pedido, sin añadir nada."));
}

#[test]
fn the_guard_reads_spanish_questions_and_ignores_the_opening_marks() {
    use cleaner::accepts_for_mode_in as accepts;
    let es = DictationLanguage::ES;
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
        DictationLanguage::FR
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
    assert_eq!(apply_for(said, ListBullet::Dash, true, Active::of(DictationLanguage::ES)), said);
}

// ---- Tâche 15 : signes dictés et commandes vocales espagnols ----

use scriibe_core::commands::{self, Lang};
use scriibe_core::spoken_signs::{apply_for, spanish_list_items, Active, ListBullet};

fn signs(text: &str, language: DictationLanguage) -> String {
    let lists = !matches!(language, DictationLanguage::EN | DictationLanguage::ES);
    apply_for(text, ListBullet::Dash, lists, Active::of(language))
}

/// espagnol-132 : aucune phrase de commande (normalisée, sans accent) n'est commune à deux langues ni à deux commandes du programme :
/// en `multi` les trois catalogues sont actifs, une phrase commune ferait gagner le hasard.
#[test]
fn espagnol_132_no_command_phrase_is_shared_between_two_languages_or_two_commands() {
    let mut defs = commands::builtin();
    defs.extend(scriibe_core::web_search::builtin_defs());
    defs.extend(scriibe_core::mail::defs());
    defs.extend(scriibe_core::rewrite::defs());
    let mut seen: Vec<(String, String, &str)> = Vec::new();
    for def in &defs {
        for (lang, phrases) in [("fr", def.phrases_in(Lang::FR)), ("en", def.phrases_in(Lang::EN)), ("es", def.phrases_in(Lang::ES))] {
            for phrase in phrases {
                let n = commands::normalize(phrase);
                if let Some((_, other, other_lang)) = seen.iter().find(|(p, _, _)| *p == n) {
                    panic!("« {phrase} » ({} {lang}) est déjà la phrase de {other} ({other_lang})", def.id);
                }
                seen.push((n, def.id.clone(), lang));
            }
        }
    }
    // Chaque commande du programme a ses phrases espagnoles.
    for def in &defs {
        assert!(!def.phrases_in(Lang::ES).is_empty(), "{} n'a pas de phrase espagnole", def.id);
    }
    // « entre paréntesis » et « entre parenthèses » ne se confondent pas une fois normalisés.
    assert_ne!(commands::normalize("entre paréntesis"), commands::normalize("entre parenthèses"));
}

/// espagnol-133 : « entre comillas » entoure la sélection de guillemets espagnols collés ; le français garde ses espaces insécables.
#[test]
fn espagnol_133_the_spanish_quotes_are_glued() {
    assert_eq!(commands::surround("entourer.guillemets", Lang::ES, "hola").as_deref(), Some("«hola»"));
    assert_eq!(commands::surround("entourer.guillemets", Lang::FR, "hola").as_deref(), Some("«\u{a0}hola\u{a0}»"));
    assert_eq!(commands::surround("entourer.guillemets", Lang::EN, "hola").as_deref(), Some("\"hola\""));
}

/// espagnol-134 : appliquer deux fois les signes espagnols donne le même texte qu'une fois (cas 101, 104, 110 et 112).
#[test]
fn espagnol_134_spanish_signs_are_idempotent() {
    for said in [
        "Hola punto y aparte nos vemos mañana",
        "el precio abre paréntesis sin IVA cierra paréntesis es bajo",
        "Compras nueva línea guion pan nueva línea guion leche",
        "ana arroba gmail punto com",
    ] {
        for language in [DictationLanguage::ES, DictationLanguage::MULTI] {
            let once = signs(said, language);
            assert_ne!(once, said, "{said}");
            assert_eq!(signs(&once, language), once, "{said} ({language:?})");
        }
    }
}

#[test]
fn the_spanish_signs_are_active_in_spanish_and_in_multi_only() {
    let said = "Hola punto y aparte nos vemos";
    assert_eq!(signs(said, DictationLanguage::ES), "Hola.\nNos vemos");
    assert_eq!(signs(said, DictationLanguage::MULTI), "Hola.\nNos vemos");
    for language in [DictationLanguage::FR, DictationLanguage::EN] {
        assert_eq!(signs(said, language), said, "{language:?}");
    }
    // Aucun signe espagnol n'est actif dans le texte traduit ou de langue inconnue.
    assert_eq!(apply_for(said, ListBullet::Dash, true, Active::NEUTRAL), said);
}

#[test]
fn the_remaining_spanish_signs_say_what_they_write() {
    let es = DictationLanguage::ES;
    for (said, written) in [
        ("uno punto y seguido dos", "uno. dos"),
        ("Nota dos puntos", "Nota:"),
        ("espera puntos suspensivos fin", "espera… fin"),
        ("abre corchete uno cierra corchete", "[uno]"),
        ("abre llave uno cierra llave", "{uno}"),
        ("abre exclamación hola cierra exclamación", "¡hola!"),
        ("vienes signo de interrogación", "vienes?"),
        ("hola signo de exclamación", "hola!"),
        ("ruta barra diagonal casa", "ruta/casa"),
        ("ruta barra invertida casa", "ruta\\casa"),
        ("nota asterisco", "nota*"),
        ("etiqueta almohadilla scriibe", "etiqueta #scriibe"),
        ("tom ampersand jerry", "tom & jerry"),
        ("cuenta punto org", "cuenta.org"),
        ("web punto es barra diagonal inicio", "web.es/inicio"),
        ("web punto es.", "web.es."),
        ("Salto de línea más", "\nMás"),
        ("abre las comillas hola cierra las comillas", "«hola»"),
        // L'exemple de l'Aide (`langues/fr/aide.md`, « Signes dictés »).
        ("El precio abre paréntesis sin IVA cierra paréntesis es bajo punto y aparte gracias", "El precio (sin IVA) es bajo.\nGracias"),
    ] {
        assert_eq!(signs(said, es), written, "{said}");
    }
}

#[test]
fn ordinary_spanish_sentences_keep_their_words() {
    let es = DictationLanguage::ES;
    for text in [
        "El punto es que no vino.",
        "Dame un punto y una coma por favor",
        "La coma es un signo.",
        "Marcó dos puntos de ventaja en el segundo tiempo.",
        "Los dos puntos de la lista son claros.",
        "Con dos puntos más ganamos.",
        "Voy a abrir la llave del agua.",
        "Tengo que cerrar el paréntesis más tarde y que decirte algo.",
        "Un buen guion vale oro.",
        "Dame otro guion corto.",
        "Cada guion cuenta.",
        "Una arroba de aceite.",
        "Escribió una nueva línea de código.",
    ] {
        assert_eq!(signs(text, es), text, "{text}");
    }
}

#[test]
fn the_spanish_guion_is_a_bullet_a_hyphen_or_the_noun() {
    // Début de ligne (ou de dictée) : la puce du réglage, comme « tiret ».
    assert_eq!(spanish_list_items("guion pan\nguion leche", ListBullet::Dash), "- pan\n- leche");
    assert_eq!(spanish_list_items("Guion: pan", ListBullet::Star), "* pan");
    assert_eq!(spanish_list_items("guion pan", ListBullet::Dot), "• pan");
    // Rien derrière, ou le nom en début de phrase : du texte.
    assert_eq!(spanish_list_items("Guion.", ListBullet::Dash), "Guion.");
    assert_eq!(spanish_list_items("Guion de la película", ListBullet::Dash), "Guion de la película");
    assert_eq!(spanish_list_items("guion bajo", ListBullet::Dash), "- bajo", "« guion bajo » est un signe, remplacé avant ce passage");
    assert_eq!(signs("guion bajo archivo", DictationLanguage::ES), "_archivo");
    // Les listes françaises restent coupées en es : « tiret » est du texte.
    assert_eq!(signs("tiret du lait", DictationLanguage::ES), "tiret du lait");
    // En multi, « guion » met aussi une puce et « tiret » en met une aussi.
    assert_eq!(signs("Compras nueva línea guion pan", DictationLanguage::MULTI), "Compras\n- pan");
}

#[test]
fn the_french_and_english_signs_do_not_take_spanish_words_in_multi() {
    let multi = DictationLanguage::MULTI;
    for text in [
        "He fell into a coma.",
        "Cristóbal Colón llegó en 1492.",
        "ganamos por dos puntos",
        "j'ai marqué deux points",
        "El punto es que no vino.",
    ] {
        assert_eq!(signs(text, multi), text, "{text}");
    }
    // Et les signes français et anglais marchent toujours à côté des espagnols.
    assert_eq!(signs("ouvrez la parenthèse x fermez la parenthèse y abre paréntesis z cierra paréntesis", multi), "(x) y (z)");
    assert_eq!(signs("open bracket x close bracket", multi), "[x]");
}

#[test]
fn spanish_commands_are_only_read_in_spanish_and_in_multi() {
    use scriibe_core::commands::{recognize_for, Context};
    let phrase = "pon en negrita";
    let with = |language| AppSettings { language, ..AppSettings::default() };
    for language in [DictationLanguage::ES, DictationLanguage::MULTI] {
        let found = recognize_for(phrase, &with(language), Context::NoKey).expect("reconnue");
        assert_eq!((found.id.as_str(), found.lang), ("format.gras", Lang::ES), "{language:?}");
    }
    for language in [DictationLanguage::FR, DictationLanguage::EN] {
        assert!(recognize_for(phrase, &with(language), Context::NoKey).is_none(), "{language:?}");
    }
    // Les phrases françaises et anglaises ne sont pas lues en dictée espagnole seule.
    assert!(recognize_for("mets en gras", &with(DictationLanguage::ES), Context::NoKey).is_none());
    assert!(recognize_for("make it bold", &with(DictationLanguage::ES), Context::NoKey).is_none());
    // Les phrases de la personne valent dans les trois langues ; celles qu'elle règle en espagnol remplacent celles par défaut.
    let mut own = with(DictationLanguage::ES);
    own.voice_commands.for_language_mut(Lang::ES).insert("format.gras".into(), vec!["resalta esto".into()]);
    assert!(recognize_for("resalta esto", &own, Context::NoKey).is_some());
    assert!(recognize_for("pon en negrita", &own, Context::NoKey).is_none());
}
