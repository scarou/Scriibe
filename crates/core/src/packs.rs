//! Les packs de langue livrés (dossier `langues/` du dépôt, embarqué dans l'exécutable) vus par le cœur : le **registre** qui valide un code de
//! langue (`DictationLanguage`, `Active`) et qui porte ce que la dictée lit dans `langue.json` (paramètres) et `dictee.json` (signes dictés,
//! mots descriptifs). `interface.json` et `aide.md` sont lus par `crates/cli/src/langues.rs`, qui passe par [`text`] et [`paths`] : le dossier
//! n'est embarqué qu'une fois.
//!
//! Le pack décrit, il ne programme pas : un motif de signe est une expression régulière, rien de plus. Un pack dont `langue.json` ou
//! `dictee.json` est illisible, dont un motif ne compile pas ou dont un signe cite des mots introuvables est **écarté entier** (raison dans
//! [`rejected`]) ; le code de langue d'un pack écarté est refusé partout.

use crate::re::compile_checked;
use crate::spoken_signs::{Kind, Sign, Words};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(rust_embed::RustEmbed)]
#[folder = "../../langues"]
#[allow_missing = true]
struct Embedded;

/// Le texte d'un fichier des packs livrés (`fr/langue.json`), `None` s'il n'existe pas ou n'est pas du texte.
pub fn text(path: &str) -> Option<String> {
    Embedded::get(path).and_then(|f| String::from_utf8(f.data.into_owned()).ok())
}

/// Les chemins de tous les fichiers des packs livrés.
pub fn paths() -> Vec<String> {
    Embedded::iter().map(|p| p.into_owned()).collect()
}

/// Un code de langue valide : deux ou trois lettres minuscules (« fr », « es », « fil »). Que le pack existe est une autre question ([`get`]).
pub fn is_language_code(code: &str) -> bool {
    (2..=3).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase())
}

/// Ce que la dictée sait d'une langue : ses paramètres (`langue.json`, clé `dictee`) et son contenu (`dictee.json`).
#[derive(Debug)]
pub struct Language {
    /// Le code, identique au nom du dossier (« fr »).
    pub code: &'static str,
    /// Le code seul, en liste (pour `Active`).
    pub just: &'static [&'static str],
    /// Entre dans `multi` (plusieurs langues à la fois, D7 du cadrage).
    pub multi: bool,
    /// Les signes « communs » (ceux du français historique de Scribe, que l'anglais partage) restent actifs quand cette langue est dictée.
    pub common_signs: bool,
    /// Les listes dictées (« tiret », « point un »…) sont actives.
    pub lists: bool,
    /// « à la ligne » dit seul coupe la ligne.
    pub lone_line: bool,
    /// Les amorces de recherche de cette langue (« nouvelle recherche ») comptent même quand elle n'est pas la langue dictée (Scribe : le
    /// français et l'anglais) ; sinon seulement quand elle l'est.
    pub search_leads_everywhere: bool,
    /// Les signes de la langue, dans l'ordre du fichier.
    pub signs: Vec<Sign>,
    /// Les mots que les signes de cette langue (ou d'une autre, `mots` d'un signe) consultent.
    pub words: Option<Words>,
    /// Les phrases par défaut des commandes intégrées dans cette langue : identifiant de la commande → phrases.
    pub commands: BTreeMap<String, Vec<String>>,
    /// Le modèle d'adresse de chaque site de recherche livré dans cette langue (Wikipédia change de langue) : identifiant → modèle.
    pub sites: BTreeMap<String, String>,
    /// Le début des phrases de recherche (« nouvelle recherche »), tel qu'écrit : une phrase qui commence ainsi sans site connu est une
    /// recherche inconnue, jamais une consigne.
    pub search_leads: Vec<&'static str>,
    /// Les mots qui, en tête du reste de « nouveau mail », annoncent l'objet (« objet », « sujet »).
    pub subject_leads: Vec<&'static str>,
    /// Mots pivots d'une commande sur sélection (formes normalisées) : une phrase qui en contient un est prise pour une commande mal dite.
    pub pivots: Vec<&'static str>,
    /// Les guillemets que la commande « entre guillemets » met autour de la sélection (ouvrant, fermant).
    pub quotes: Option<(&'static str, &'static str)>,
}

/// Ce que `dictee.json` apporte, lu.
#[derive(Default)]
struct Dictation {
    signs: Vec<Sign>,
    words: Option<Words>,
    commands: BTreeMap<String, Vec<String>>,
    sites: BTreeMap<String, String>,
    search_leads: Vec<&'static str>,
    subject_leads: Vec<&'static str>,
    pivots: Vec<&'static str>,
    quotes: Option<(&'static str, &'static str)>,
}

/// Les langues livrées et valides : le français, l'anglais, puis les autres par code (c'est l'ordre d'application des signes).
fn registry() -> &'static (Vec<Language>, BTreeMap<String, String>) {
    static REGISTRY: OnceLock<(Vec<Language>, BTreeMap<String, String>)> = OnceLock::new();
    REGISTRY.get_or_init(load)
}

/// Les langues valides.
pub fn all() -> &'static [Language] {
    &registry().0
}

/// La langue de ce code, si son pack est valide.
pub fn get(code: &str) -> Option<&'static Language> {
    all().iter().find(|l| l.code == code)
}

/// Les packs écartés : code → pourquoi.
pub fn rejected() -> &'static BTreeMap<String, String> {
    &registry().1
}

/// Les codes des langues de `multi`, dans l'ordre du registre.
pub fn multi_codes() -> &'static [&'static str] {
    static MULTI: OnceLock<Vec<&'static str>> = OnceLock::new();
    MULTI.get_or_init(|| all().iter().filter(|l| l.multi).map(|l| l.code).collect())
}

/// Tous les signes, dans l'ordre où ils s'appliquent : par rang ( du fichier), puis langue après langue (le tri est stable).
pub fn signs() -> &'static [Sign] {
    static SIGNS: OnceLock<Vec<Sign>> = OnceLock::new();
    SIGNS.get_or_init(|| {
        let mut all: Vec<Sign> = all().iter().flat_map(|l| l.signs.iter().cloned()).collect();
        all.sort_by_key(|s| s.rank);
        all
    })
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn load() -> (Vec<Language>, BTreeMap<String, String>) {
    let mut codes: Vec<String> =
        paths().iter().filter_map(|p| p.split_once('/').map(|(dir, _)| dir.to_string())).filter(|c| is_language_code(c)).collect();
    codes.sort_by_key(|c| (c != "fr", c != "en", c.clone()));
    codes.dedup();
    let mut languages = Vec::new();
    let mut rejected = BTreeMap::new();
    for code in codes {
        match read(&code) {
            Ok(language) => languages.push(language),
            Err(why) => {
                rejected.insert(code, why);
            }
        }
    }
    // Un signe qui cite expressément les mots d'une autre langue (`mots`) : cette langue doit exister et en avoir.
    let has_words: Vec<&str> = languages.iter().filter(|l| l.words.is_some()).map(|l| l.code).collect();
    let mut invalid = Vec::new();
    for language in &languages {
        if let Some(sign) = language.signs.iter().find(|s| s.words != language.code && !has_words.contains(&s.words)) {
            invalid.push((
                language.code,
                format!("dictee.json : le signe « {} » cite des mots (« {} ») qui n'existent pas", sign.said, sign.words),
            ));
        }
    }
    languages.retain(|l| {
        let bad = invalid.iter().find(|(c, _)| *c == l.code);
        if let Some((c, why)) = bad {
            rejected.insert(c.to_string(), why.clone());
        }
        bad.is_none()
    });
    (languages, rejected)
}

fn nature(raw: &str) -> Option<Kind> {
    Some(match raw {
        "ouvrant" => Kind::Opening,
        "fermant" => Kind::Closing,
        "ligne" => Kind::Line,
        "collé" => Kind::Glued,
        "espacé" => Kind::Spaced,
        "suffixe" => Kind::Suffix,
        _ => return None,
    })
}

fn read(code: &str) -> Result<Language, String> {
    let identity: Value = serde_json::from_str(&text(&format!("{code}/langue.json")).ok_or("langue.json absent")?)
        .map_err(|e| format!("langue.json illisible ({e})"))?;
    if identity["code"].as_str() != Some(code) {
        return Err("le code de langue.json n'est pas celui du dossier".into());
    }
    // Paramètres de la dictée : un pack qui n'en dit rien reçoit le comportement neutre (aucun signe commun, ni liste, ni « à la ligne »).
    let flag = |key: &str| identity["dictee"][key].as_bool().unwrap_or(false);
    let code: &'static str = leak(code);
    let d = match text(&format!("{code}/dictee.json")) {
        None => Dictation::default(),
        Some(raw) => read_dictation(code, &raw)?,
    };
    Ok(Language {
        code,
        just: Box::leak(vec![code].into_boxed_slice()),
        multi: flag("multi"),
        common_signs: flag("signesCommuns"),
        lists: flag("listesDictees"),
        lone_line: flag("aLaLigneSeul"),
        search_leads_everywhere: flag("amorcesPartout"),
        signs: d.signs,
        words: d.words,
        commands: d.commands,
        sites: d.sites,
        search_leads: d.search_leads,
        subject_leads: d.subject_leads,
        pivots: d.pivots,
        quotes: d.quotes,
    })
}

fn read_dictation(code: &'static str, raw: &str) -> Result<Dictation, String> {
    let file: Value = serde_json::from_str(raw).map_err(|e| format!("dictee.json illisible ({e})"))?;
    let words = match file.get("mots") {
        None => None,
        Some(w) => {
            let describing = w["descriptifs"].as_array().ok_or("dictee.json : « mots.descriptifs » manque")?;
            let describing: Vec<&'static str> = describing
                .iter()
                .map(|d| d.as_str().map(leak).ok_or("dictee.json : un mot descriptif n'est pas un texte"))
                .collect::<Result<_, _>>()?;
            let keeps = w["gardeVirgule"].as_str().ok_or("dictee.json : « mots.gardeVirgule » manque")?;
            compile_checked(keeps).map_err(|e| format!("dictee.json : « mots.gardeVirgule » ne compile pas ({e})"))?;
            Some(Words { describing, keeps: leak(keeps) })
        }
    };
    let mut signs = Vec::new();
    for (i, entry) in file["signes"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().enumerate() {
        let text = |key: &str| entry[key].as_str().ok_or_else(|| format!("dictee.json : signe {} : « {key} » manque", i + 1));
        let said = text("dit")?;
        let kind = nature(text("nature")?).ok_or_else(|| format!("dictee.json : « {said} » : nature inconnue"))?;
        let isolated = entry["seul"].as_bool().unwrap_or(false);
        let pattern = if isolated { entry["motif"].as_str().unwrap_or("") } else { text("motif")? };
        if !isolated {
            compile_checked(&format!("(?i)({pattern})")).map_err(|e| format!("dictee.json : « {said} » : motif invalide ({e})"))?;
        }
        let bare = entry["nu"].as_bool().unwrap_or(false);
        signs.push(Sign {
            said: leak(said),
            pattern: leak(pattern),
            written: leak(text("ecrit")?),
            kind,
            isolated,
            lang: code,
            common: entry["commun"].as_bool().unwrap_or(false),
            bare,
            words: entry["mots"].as_str().map(leak).unwrap_or(code),
            rank: entry["rang"].as_u64().and_then(|r| u32::try_from(r).ok()).unwrap_or(u32::MAX),
        });
    }
    let texts = |key: &str| -> Result<Vec<&'static str>, String> {
        match file.get(key) {
            None => Ok(Vec::new()),
            Some(list) => list
                .as_array()
                .ok_or_else(|| format!("dictee.json : « {key} » n'est pas une liste"))?
                .iter()
                .map(|t| t.as_str().map(leak).ok_or_else(|| format!("dictee.json : « {key} » : un élément n'est pas un texte")))
                .collect(),
        }
    };
    let mut commands = BTreeMap::new();
    for (id, list) in file.get("commandes").and_then(Value::as_object).into_iter().flatten() {
        let phrases = list.as_array().ok_or_else(|| format!("dictee.json : « commandes.{id} » n'est pas une liste"))?;
        let phrases: Vec<String> = phrases
            .iter()
            .map(|p| {
                p.as_str().map(str::to_string).ok_or_else(|| format!("dictee.json : « commandes.{id} » : une phrase n'est pas un texte"))
            })
            .collect::<Result<_, _>>()?;
        commands.insert(id.clone(), phrases);
    }
    let mut sites = BTreeMap::new();
    for (id, url) in file.get("sites").and_then(Value::as_object).into_iter().flatten() {
        sites.insert(id.clone(), url.as_str().ok_or_else(|| format!("dictee.json : « sites.{id} » n'est pas un texte"))?.to_string());
    }
    let quotes = match file.get("guillemets") {
        None => None,
        Some(q) => match (q["ouvrant"].as_str(), q["fermant"].as_str()) {
            (Some(open), Some(close)) => Some((leak(open), leak(close))),
            _ => return Err("dictee.json : « guillemets » veut « ouvrant » et « fermant »".into()),
        },
    };
    Ok(Dictation {
        signs,
        words,
        commands,
        sites,
        search_leads: texts("amorcesRecherche")?,
        subject_leads: texts("objetsCourriel")?,
        pivots: texts("pivots")?,
        quotes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_languages_are_valid_and_ordered() {
        assert!(rejected().is_empty(), "{:?}", rejected());
        let codes: Vec<&str> = all().iter().map(|l| l.code).collect();
        assert_eq!(codes, ["fr", "en", "es"]);
        assert_eq!(multi_codes(), ["fr", "en", "es"]);
        assert_eq!(signs().len(), 89);
    }

    #[test]
    fn the_parameters_of_the_dictation_are_those_of_scribe() {
        let flags = |c: &str| {
            let l = get(c).unwrap();
            (l.common_signs, l.lists, l.lone_line)
        };
        assert_eq!(flags("fr"), (true, true, true));
        assert_eq!(flags("en"), (true, false, true));
        assert_eq!(flags("es"), (false, false, false));
    }

    #[test]
    fn a_language_code_is_two_or_three_lowercase_letters() {
        assert!(is_language_code("fr") && is_language_code("fil"));
        assert!(!is_language_code("") && !is_language_code("f") && !is_language_code("FR") && !is_language_code("multi"));
        assert!(get("de").is_none());
    }

    #[test]
    fn a_bad_dictation_file_rejects_the_whole_pack() {
        let bad = |json: &str| read_dictation("xx", json).err().unwrap_or_default();
        assert!(bad("pas du json").contains("illisible"));
        assert!(bad(r#"{"signes": [{"dit": "a", "motif": "(", "ecrit": "x", "nature": "ligne"}]}"#).contains("motif invalide"));
        assert!(bad(r#"{"signes": [{"dit": "a", "motif": "a", "ecrit": "x", "nature": "rond"}]}"#).contains("nature inconnue"));
        assert!(bad(r#"{"signes": [{"dit": "a", "motif": "a", "nature": "ligne"}]}"#).contains("« ecrit » manque"));
        assert!(bad(r#"{"mots": {"descriptifs": ["a"], "gardeVirgule": "("}}"#).contains("ne compile pas"));
        assert!(read_dictation("xx", r#"{"signes": [{"dit": "a", "motif": "a", "ecrit": "x", "nature": "ligne"}]}"#).is_ok());
    }
    #[test]
    fn the_89_signs_of_scribe_and_scriibe_are_shared_out_by_language() {
        let count = |code: &str| get(code).unwrap().signs.len();
        assert_eq!((count("fr"), count("en"), count("es")), (33, 23, 33));
        assert_eq!(signs().iter().filter(|s| s.common).count(), 17);
        // Les signes communs sont écrits une fois, dans le pack français (leurs motifs sont français) ; l'anglais lit les mots du français.
        assert!(get("fr").unwrap().signs.iter().filter(|s| s.common).count() == 17);
        assert!(get("en").unwrap().signs.iter().all(|s| s.words == "fr" && !s.common));
        assert_eq!(signs().iter().filter(|s| s.isolated).count(), 1);
        assert_eq!(signs().iter().filter(|s| s.bare).map(|s| s.said).collect::<Vec<_>>(), ["guion bajo"]);
    }

    #[test]
    fn a_dictation_language_is_a_pack_code_or_multi() {
        use crate::settings::DictationLanguage as D;
        for (raw, language) in [("fr", D::FR), ("en", D::EN), ("es", D::ES), ("multi", D::MULTI)] {
            assert_eq!(serde_json::from_str::<D>(&format!("\"{raw}\"")).unwrap(), language);
            assert_eq!(serde_json::to_string(&language).unwrap(), format!("\"{raw}\""));
            assert_eq!(language.raw(), raw);
        }
        assert_eq!(D::default(), D::FR);
        for refused in ["de", "FR", "", "multi ", "fr-FR", "français"] {
            assert!(serde_json::from_str::<D>(&format!("\"{refused}\"")).is_err(), "{refused:?}");
        }
        assert!(serde_json::from_str::<D>("3").is_err());
    }

    #[test]
    fn the_active_signs_follow_the_language_and_the_pack_parameters() {
        use crate::settings::DictationLanguage as D;
        use crate::spoken_signs::Active;
        assert_eq!(Active::of(D::FR), Active::FR);
        assert_eq!(Active::of(D::EN), Active::EN);
        assert_eq!(Active::of(D::ES), Active::ES);
        assert_eq!(Active::of(D::MULTI), Active::BOTH);
        let common = signs().iter().find(|s| s.common).unwrap();
        let spanish = signs().iter().find(|s| s.lang == "es").unwrap();
        let english = signs().iter().find(|s| s.lang == "en").unwrap();
        for (active, with_common, with_es, with_en) in [
            (Active::FR, true, false, false),
            (Active::EN, true, false, true),
            (Active::ES, false, true, false),
            (Active::BOTH, true, true, true),
            // Texte traduit : seuls les signes communs.
            (Active::NEUTRAL, true, false, false),
        ] {
            assert_eq!(active.allows(common), with_common, "{active:?} commun");
            assert_eq!(active.allows(spanish), with_es, "{active:?} es");
            assert_eq!(active.allows(english), with_en, "{active:?} en");
        }
    }

    #[test]
    fn the_dictated_lists_and_the_lone_line_follow_the_pack() {
        use crate::settings::{AppSettings, DictationLanguage as D};
        let lists = |language| AppSettings { language, ..AppSettings::default() }.lists_on();
        assert_eq!((lists(D::FR), lists(D::EN), lists(D::ES), lists(D::MULTI)), (true, false, false, true));
        assert_eq!(
            crate::spoken_signs::apply_for("Les courses, à la ligne, du lait", Default::default(), false, crate::spoken_signs::Active::ES),
            "Les courses, à la ligne, du lait"
        );
        assert_eq!(
            crate::spoken_signs::apply_for("Les courses, à la ligne, du lait", Default::default(), false, crate::spoken_signs::Active::EN),
            "Les courses\nDu lait"
        );
    }
    #[test]
    fn every_pack_gives_phrases_to_every_builtin_command_and_a_url_to_every_site() {
        use crate::commands::{builtin, Lang};
        let mut ids: Vec<String> = builtin().into_iter().map(|d| d.id).collect();
        ids.extend(crate::web_search::builtin_defs().into_iter().map(|d| d.id));
        ids.extend(crate::mail::defs().into_iter().map(|d| d.id));
        assert_eq!(ids.len(), 13);
        for language in all() {
            let mut have: Vec<&String> = language.commands.keys().collect();
            have.sort();
            let mut want: Vec<&String> = ids.iter().collect();
            want.sort();
            assert_eq!(have, want, "{}", language.code);
            assert_eq!(language.sites.len(), 4, "{}", language.code);
            let lang = Lang::from_code(language.code).unwrap();
            for id in &ids {
                assert!(!crate::commands::builtin()
                    .iter()
                    .chain(&crate::web_search::builtin_defs())
                    .chain(&crate::mail::defs())
                    .find(|d| &d.id == id)
                    .unwrap()
                    .phrases_in(lang)
                    .is_empty());
            }
        }
    }

    #[test]
    fn the_pivots_the_quotes_and_the_leads_come_from_the_packs() {
        let g = |c: &str| get(c).unwrap();
        assert_eq!((g("fr").pivots.len(), g("en").pivots.len(), g("es").pivots.len()), (12, 14, 12));
        assert_eq!(g("fr").quotes, Some(("«\u{a0}", "\u{a0}»")));
        assert_eq!(g("en").quotes, Some(("\"", "\"")));
        assert_eq!(g("es").quotes, Some(("«", "»")));
        assert_eq!(g("es").search_leads, ["nueva búsqueda"]);
        assert_eq!(crate::web_search::search_leads(&[]).len(), 2, "le français et l'anglais comptent toujours");
        assert_eq!(crate::web_search::search_leads(&[crate::commands::Lang::ES]), ["nouvelle recherche", "new search", "nueva busqueda"]);
        let subjects: Vec<&str> = all().iter().flat_map(|l| l.subject_leads.iter().copied()).collect();
        assert_eq!(subjects, ["objet", "sujet", "subject", "asunto"]);
    }

    #[test]
    fn the_phrases_of_the_person_are_written_one_key_per_known_language() {
        use crate::commands::{Lang, VoicePhrases};
        assert_eq!(serde_json::to_string(&VoicePhrases::default()).unwrap(), r#"{"fr":{},"en":{},"es":{}}"#);
        let mut own = VoicePhrases::default();
        own.for_language_mut(Lang::EN).insert("format.gras".into(), vec!["bold please".into()]);
        let json = serde_json::to_string(&own).unwrap();
        assert_eq!(json, r#"{"fr":{},"en":{"format.gras":["bold please"]},"es":{}}"#);
        assert_eq!(serde_json::from_str::<VoicePhrases>(&json).unwrap(), own);
        // Une langue vide vaut une langue absente ; une langue sans pack est ignorée.
        assert_eq!(serde_json::from_str::<VoicePhrases>(r#"{"fr":{},"de":{"x":["y z"]}}"#).unwrap(), VoicePhrases::default());
        assert!(serde_json::from_str::<VoicePhrases>(r#"{"fr":3}"#).is_err());
    }
}
