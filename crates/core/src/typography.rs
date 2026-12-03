//! Typographie de la langue dictée, d'après les trois paramètres de son pack (`typographie` de `langue.json`) : espace insécable avant
//! `? ! ; :` (et heures « 19 h »), style des guillemets, signes ouvrants `¿ ¡`. Le français est le seul pack qui retouche aujourd'hui.

use crate::re::regex;
use crate::settings::DictationLanguage;

const NBSP: &str = "\u{00A0}";

// Seulement en fin de mot (espace, fin, guillemet, autre ponctuation) : pas dans « page?id=3 » ni « ;) ».
regex!(BEFORE_SIGN, r#"(?<=[\p{L}\p{N}\)»"'’])[ \x{00A0}\x{202F}]*([?!;])(?=\s|$|[»"’?!.…])"#);
regex!(BEFORE_COLON, r#"(?<=[\p{L}\)»"'’])[ \x{00A0}\x{202F}]*:(?=\s|$)"#);
// Heures : un nombre de 0 à 24 seul, puis « h » seul ou suivi des minutes (pas « 2 hommes », ni « 100h »),
// hors noms de fichiers, options et mots-dièse (« rapport_19h.pdf », « t=1h », « #24h », « UTC+2h »).
regex!(
    HOUR_MINUTES,
    r"(?<![\p{L}\p{N}_/#=@+.])([01]?\d|2[0-4])[ \x{00A0}\x{202F}]?[hH][ \x{00A0}\x{202F}]?([0-5]\d)(?![\p{L}\p{N}_]|\.\p{L})"
);
regex!(HOUR, r"(?<![\p{L}\p{N}_/#=@+.])([01]?\d|2[0-4])[ \x{00A0}\x{202F}]?[hH](?![\p{L}\p{N}_]|\.\p{L})");
// Guillemets « » déjà présents : leurs espaces intérieures (jamais un saut de ligne).
regex!(OPENING_QUOTE, r"«[ \x{00A0}\x{202F}]*");
regex!(CLOSING_QUOTE, r"[ \x{00A0}\x{202F}]*»");

/// Les guillemets « » du texte final (`guillemets` du pack). Seuls ceux que le texte contient déjà sont retouchés, jamais ajoutés.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quotes {
    /// Tels que le modèle les a écrits (« libre ») : aucune retouche.
    #[default]
    Free,
    /// Une espace insécable à l'intérieur : « texte » (« espaces »).
    Spaced,
    /// Aucune espace à l'intérieur : «texte» (« colles »).
    Tight,
}

impl Quotes {
    /// La valeur écrite dans le pack ; `None` si elle est inconnue (le pack est alors écarté).
    pub fn from_raw(raw: &str) -> Option<Self> {
        Some(match raw {
            "libre" => Self::Free,
            "espaces" => Self::Spaced,
            "colles" => Self::Tight,
            _ => return None,
        })
    }
}

/// Les trois paramètres de typographie d'une langue. `Default` : aucune retouche (une langue dont le pack n'en dit rien, `multi`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Typography {
    /// Espace insécable avant `? ! ; :` et heures « 19 h » (`espaceInsecableAvant`).
    pub nbsp_before: bool,
    /// Style des guillemets (`guillemets`).
    pub quotes: Quotes,
    /// « ¿ » et « ¡ » ouvrent une phrase (`signesOuvrants`) : lu par `text::looks_clean_in`, aucune retouche ici (on n'en ajoute jamais).
    pub opening_signs: bool,
}

/// La typographie de la langue dictée : celle de son pack ; aucune pour `multi` (plusieurs langues dans un texte) ni un code sans pack.
pub fn of(language: DictationLanguage) -> Typography {
    crate::packs::get(language.raw()).map(|l| l.typography).unwrap_or_default()
}

/// Retouche le texte final selon la typographie de la langue dictée.
pub fn apply_for(language: DictationLanguage, text: &str) -> String {
    apply(text, &of(language))
}

/// Retouche le texte final : espace insécable avant `? ! ;` et avant `:` (sauf heures « 10:30 » et liens « https: »), et dans les heures de
/// Whisper (« 19h » → « 19 h », « 19h30 » → « 19 h 30 »), comme les écrit le modèle ; puis les guillemets déjà présents.
pub fn apply(text: &str, rules: &Typography) -> String {
    let mut t = text.to_string();
    if rules.nbsp_before {
        t = BEFORE_SIGN.replace_all(&t, format!("{NBSP}$1").as_str()).into_owned();
        t = BEFORE_COLON.replace_all(&t, format!("{NBSP}:").as_str()).into_owned();
        t = HOUR_MINUTES.replace_all(&t, format!("$1{NBSP}h{NBSP}$2").as_str()).into_owned();
        t = HOUR.replace_all(&t, format!("$1{NBSP}h").as_str()).into_owned();
    }
    match rules.quotes {
        Quotes::Free => t,
        Quotes::Spaced => {
            CLOSING_QUOTE.replace_all(&OPENING_QUOTE.replace_all(&t, format!("«{NBSP}").as_str()), format!("{NBSP}»").as_str()).into_owned()
        }
        Quotes::Tight => CLOSING_QUOTE.replace_all(&OPENING_QUOTE.replace_all(&t, "«"), "»").into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRENCH: Typography = Typography { nbsp_before: true, quotes: Quotes::Free, opening_signs: false };

    #[test]
    fn the_quotes_style_only_touches_quotes_already_there() {
        let spaced = Typography { quotes: Quotes::Spaced, ..Typography::default() };
        let tight = Typography { quotes: Quotes::Tight, ..Typography::default() };
        assert_eq!(apply("il dit «bonjour» puis « salut »", &spaced), "il dit «\u{a0}bonjour\u{a0}» puis «\u{a0}salut\u{a0}»");
        assert_eq!(apply("il dit « bonjour » puis «salut»", &tight), "il dit «bonjour» puis «salut»");
        assert_eq!(apply("«a» « b »", &Typography::default()), "«a» « b »");
        assert_eq!(apply("sans guillemets ?", &spaced), "sans guillemets ?");
    }

    #[test]
    fn without_the_space_rule_nothing_moves() {
        assert_eq!(apply("Quoi ? Oui : 19h", &Typography::default()), "Quoi ? Oui : 19h");
        assert_eq!(apply("Quoi ? Oui : 19h", &FRENCH), "Quoi\u{a0}? Oui\u{a0}: 19\u{a0}h");
    }
}
