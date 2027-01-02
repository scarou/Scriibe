//! Petites fonctions de texte partagées : comptage de mots, filtre des phrases inventées par Whisper.

use crate::packs::{self, slice};
use crate::re::{is_match, regex};
use crate::settings::DictationLanguage;
use std::collections::HashSet;

/// Nombre de mots, séparés par des blancs.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Ajoute `c` en minuscule et sans accent à `out` (œ → oe, æ → ae, ß → ss) ; les autres caractères restent tels quels, en minuscules.
/// L'unique table des accents du cœur : commandes vocales, contrôle mot à mot, garde-fou des consignes.
pub fn fold_char(c: char, out: &mut String) {
    for l in c.to_lowercase() {
        match l {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => out.push('a'),
            'ç' => out.push('c'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'î' | 'ï' | 'í' | 'ì' => out.push('i'),
            'ñ' => out.push('n'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => out.push('u'),
            'ÿ' | 'ý' => out.push('y'),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            'ß' => out.push_str("ss"),
            other => out.push(other),
        }
    }
}

/// Le texte en minuscules et sans accents (voir [`fold_char`]).
pub fn fold_accents(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| fold_char(c, &mut out));
    out
}

/// Forme de comparaison du filtre des phrases inventées (C2, tâche 4) : minuscules, sans accents, tout ce qui n'est ni lettre ni chiffre
/// devient une espace (apostrophes droite ou typographique, points, tirets, « ♪ », crochets), espaces réduites. « Merci. D’avoir
/// regarde » et « merci d'avoir regardé » ont la même forme.
fn hallucination_form(text: &str) -> String {
    let folded = fold_accents(text);
    // « ʼ » (U+02BC) est une lettre pour Unicode : c'est pourtant une apostrophe.
    let spaced: String = folded.chars().map(|c| if c.is_alphanumeric() && c != 'ʼ' { c } else { ' ' }).collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Les mots de `form` qui ne sont pas des mots de formule (« beaucoup », « cette », « vidéo », « à bientôt »…).
fn without_formula<'a>(form: &'a str, formula: &[String]) -> Vec<&'a str> {
    form.split(' ').filter(|w| !w.is_empty() && !formula.iter().any(|f| f == w)).collect()
}

/// Phrases que Whisper invente quand l'audio est vide ou ne contient que du bruit (il les a apprises dans les sous-titres de vidéos).
/// Les phrases viennent des packs (`hallucinations` de `dictee.json`, toutes langues), quelle que soit la langue dictée. À n'appliquer
/// qu'à Whisper. Comparaison sur [`hallucination_form`] (écriture, ponctuation et accents ne comptent pas). Une phrase connue d'au moins
/// deux mots allongée **seulement** de mots de formule (`hallucinations.formule`) est reconnue aussi, quelle que soit sa longueur ; un
/// seul autre mot (« Merci d'avoir regardé **le dossier** ») en fait une vraie dictée. Les fragments ne comptent que sur un texte court :
/// « Active les sous-titres par défaut dans VLC » reste une vraie dictée. Renvoie la phrase ou le fragment reconnu, ou `None`.
pub fn known_hallucination(text: &str) -> Option<String> {
    let t = hallucination_form(text);
    if t.is_empty() {
        // Ni lettre ni chiffre (« ... » sur un silence) : Whisper n'a rien entendu, on ne colle pas de ponctuation seule.
        let mark = text.trim();
        return (!mark.is_empty()).then(|| mark.to_string());
    }
    let (exact, fragments) = packs::hallucinations();
    if let Some(e) = exact.iter().find(|e| hallucination_form(e) == t) {
        return Some(e.to_string());
    }
    let formula: Vec<String> = packs::hallucination_formula().iter().map(|w| hallucination_form(w)).collect();
    let core = without_formula(&t, &formula);
    for e in exact {
        let known = hallucination_form(e);
        let known_core = without_formula(&known, &formula);
        if known_core.len() >= 2 && known_core == core {
            return Some(e.to_string());
        }
    }
    // Les mots comptés comme écrits (« d'Amara.org » est un mot), pas dans la forme de comparaison qui les coupe.
    if word_count(text) > 8 {
        return None;
    }
    let padded = format!(" {t} ");
    fragments.iter().find(|f| padded.contains(&format!(" {} ", hallucination_form(f)))).map(|f| f.to_string())
}

// Scriibe (S15) : un code épelé (« zéro neuf deux six F A 6 ») que Whisper lit comme un nombre décimal et écrit « 0,926FA6 ».
// Un chiffre, une virgule, puis au moins cinq caractères hexadécimaux mêlant chiffres et lettres, collés : ce n'est pas un nombre.
regex!(SPELLED_CODE, r"(?<![\p{L}\p{N},.])(\d),((?=[0-9A-Fa-f]*[A-Fa-f])(?=[0-9A-Fa-f]*\d)[0-9A-Fa-f]{5,})(?![\p{L}\p{N}])");

/// Recolle un code épelé que Whisper a coupé d'une virgule décimale : « 0,926FA6 » → « 0926FA6 ». Un nombre (« 3,14159 »,
/// « 1,5 Mo ») ou un code court (« 3,5db ») reste tel quel.
pub fn join_spelled_code(text: &str) -> String {
    SPELLED_CODE.replace_all(text, "$1$2").into_owned()
}

regex!(WHITESPACE_RUN, r"\s+");

/// Whisper a déjà ponctué et découpé, et rien ne demande le modèle : ni hésitation, ni reprise (« non pardon », « lundi, enfin mardi »,
/// « à 10 h, non, à 11 h »), ni répétition d'un ou deux mots, ni question finie par un point, ni texte assez long pour être découpé
/// en paragraphes. Dans le doute, le modèle est appelé : on perd du temps, pas du sens.
pub fn looks_clean(text: &str) -> bool {
    looks_clean_in(text, DictationLanguage::FR)
}

/// Comme [`looks_clean`], pour la langue de dictée. Seul l'espagnol change quelque chose : « ¿ » et « ¡ » ouvrent légitimement une
/// phrase, et sont exigés avec « ? » et « ! » ; hésitations et mots de question espagnols ; les reprises et « enfin » français ne
/// servent à rien dans une dictée espagnole.
pub fn looks_clean_in(text: &str, language: DictationLanguage) -> bool {
    // Les listes viennent du pack de la langue ; `signesOuvrants` (« ¿ », « ¡ ») est un paramètre de typographie du pack.
    let lists = packs::lists(language.raw());
    let opening = crate::typography::of(language).opening_signs;
    let trimmed = text.trim();
    let skipped_at_start = if opening { "«(\"“ ¿¡" } else { "«(\"“ " };
    let Some(first) = trimmed.chars().find(|c| !skipped_at_start.contains(*c)) else { return false };
    let Some(last) = trimmed.chars().last() else { return false };
    if !(first.is_uppercase() || first.is_numeric()) || !".?!…»)\"”".contains(last) || word_count(trimmed) > 60 {
        return false;
    }
    let lower = trimmed.to_lowercase().replace('’', "'");
    if opening {
        let count = |c: char| trimmed.chars().filter(|x| *x == c).count();
        // « ? » sans « ¿ » (ou « ! » sans « ¡ ») : Whisper n'a pas ouvert la phrase, le modèle doit le faire.
        if count('?') > count('¿') || count('!') > count('¡') {
            return false;
        }
    }
    // Phrase mal découpée : minuscule après une fin de phrase ou un retour à la ligne (« … » peut être suivi d'une minuscule).
    if lists.badly_split.is_some_and(|re| is_match(re, trimmed)) {
        return false;
    }
    // Question finie par un point.
    if lists.asks_with_period.is_some_and(|re| is_match(re, &lower)) {
        return false;
    }
    // Reprises : ces tournures s'entourent de virgules quand on se corrige.
    let spaced = WHITESPACE_RUN.replace_all(&lower, " ");
    if slice(lists.restarts).iter().any(|r| spaced.contains(r)) {
        return false;
    }
    // Hésitations, y compris allongées (« euuh », « hmm »), et mots répétés, phrase par phrase.
    let repeats_allowed = slice(lists.repeats_allowed);
    let hesitation_words = slice(lists.hesitation_words);
    for sentence in lower.split(|c| ".?!…\n".contains(c)).filter(|s| !s.is_empty()) {
        let words: Vec<&str> = sentence.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-').filter(|w| !w.is_empty()).collect();
        // « enfin » corrige souvent ce qui précède (« lundi enfin mardi »), même sans virgule : dans le doute, le modèle.
        if words.iter().any(|w| lists.hesitation.is_some_and(|re| is_match(re, w)) || hesitation_words.contains(w)) {
            return false;
        }
        if words.windows(2).any(|p| p[0] == p[1] && !repeats_allowed.contains(&p[0])) {
            return false;
        }
        if words.len() >= 4 && (0..words.len() - 3).any(|i| words[i] == words[i + 2] && words[i + 1] == words[i + 3]) {
            return false;
        }
    }
    true
}

// Hésitations et nombres en lettres (le modèle a le droit de les écrire en chiffres) : listes du pack par défaut, pour toutes les langues.

fn significant_words(text: &str) -> HashSet<String> {
    significant_word_list(text).into_iter().collect()
}

/// Les mêmes mots significatifs, dans l'ordre du texte et **avec leurs répétitions** (pour compter les mots en trop).
pub fn significant_word_list(text: &str) -> Vec<String> {
    let lists = packs::default_lists();
    let (fillers, numbers) = (slice(lists.fillers), slice(lists.numbers));
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3 && !w.chars().next().is_some_and(char::is_numeric))
        .filter(|w| !fillers.contains(w) && !numbers.contains(w))
        .map(str::to_string)
        .collect()
}

/// Mots en commun entre la dictée et la sortie du modèle, pour repérer une réponse à la place d'une réécriture.
/// `kept` : part des mots de la dictée retrouvés dans la sortie ; `own` : part des mots de la sortie déjà présents dans la dictée.
/// On ne compte que les mots d'au moins trois lettres, hors hésitations et nombres (en chiffres ou en lettres).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Overlap {
    pub kept: f64,
    pub own: f64,
}

pub fn overlap(input: &str, output: &str) -> Overlap {
    overlap_without(input, output, &[]).0
}

/// Comme `overlap`, sans compter les mots de `ignored` (mots de commande dictés comme « parenthèse » ou « ligne », que
/// le modèle remplace par un signe). Renvoie aussi le nombre de mots significatifs de la dictée une fois ceux-là retirés.
pub fn overlap_without(input: &str, output: &str, ignored: &[&str]) -> (Overlap, usize) {
    let mut a = significant_words(input);
    let mut b = significant_words(output);
    a.retain(|w| !ignored.contains(&w.as_str()));
    b.retain(|w| !ignored.contains(&w.as_str()));
    let count = a.len();
    (overlap_of(&a, &b), count)
}

fn overlap_of(a: &HashSet<String>, b: &HashSet<String>) -> Overlap {
    if a.is_empty() || b.is_empty() {
        return Overlap { kept: if a.is_empty() { 1.0 } else { 0.0 }, own: if b.is_empty() { 1.0 } else { 0.0 } };
    }
    let common = a.intersection(b).count() as f64;
    Overlap { kept: common / a.len() as f64, own: common / b.len() as f64 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn c15_punctuation_alone_is_not_a_dictation() {
        assert_eq!(super::known_hallucination(" ... ").as_deref(), Some("..."));
        assert!(super::known_hallucination("…").is_some());
        assert!(super::known_hallucination("").is_none());
        assert!(super::known_hallucination("3.").is_none());
    }
}
