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
use crate::typography::{Quotes, Typography};
use fancy_regex::Regex;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

mod added;
pub use added::{
    added, added_folder, check_files, check_folder, coverage, interface_completion, set_added_folder, AddedKind, AddedPack, Coverage,
    Folder, Report, PACK_FILES,
};

#[derive(rust_embed::RustEmbed)]
#[folder = "../../langues"]
#[allow_missing = true]
struct Embedded;

/// Le texte d'un fichier d'un pack livré (embarqué), `None` s'il n'existe pas ou n'est pas du texte.
fn embedded_text(path: &str) -> Option<String> {
    Embedded::get(path).and_then(|f| String::from_utf8(f.data.into_owned()).ok())
}

fn embedded_paths() -> Vec<String> {
    Embedded::iter().map(|p| p.into_owned()).collect()
}

/// Le texte d'un fichier d'un pack (`fr/langue.json`) : celui du pack livré, sinon celui d'un pack **ajouté et accepté** (dossier de données,
/// `langues/<code>/`). Un pack ajouté ne remplace jamais un fichier d'un pack livré.
pub fn text(path: &str) -> Option<String> {
    embedded_text(path).or_else(|| registry().files.get(path).cloned())
}

/// Les chemins de tous les fichiers des packs livrés, puis de ceux des packs ajoutés et acceptés.
pub fn paths() -> Vec<String> {
    let mut all = embedded_paths();
    all.extend(registry().files.keys().cloned());
    all
}

/// Le code de ce pack est-il livré avec le programme ?
pub fn is_shipped(code: &str) -> bool {
    embedded_paths().iter().any(|p| p.split_once('/').is_some_and(|(dir, _)| dir == code))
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
    /// Le contrôle mot à mot de la sortie (`word_guard`, règles françaises) s'applique à une dictée dans cette langue (`motAMot`).
    pub word_check: bool,
    /// Ce pack donne les listes des langues qui n'en disent rien (`listesParDefaut`).
    pub default_lists: bool,
    /// Les trois paramètres de typographie (`typographie` de `langue.json`) ; `signesOuvrants` (« ¿ », « ¡ ») fait qu'ils ne comptent pas
    /// comme début de phrase ni de mot.
    pub typography: Typography,
    /// Les consignes de mise au propre du pack (`consignes.json`, facultatif : absent, c'est la consigne française, [`prompts`]).
    pub prompts: Option<&'static Prompts>,
    /// Les listes de mots (voir [`Lists`]), complétées par celles du pack par défaut.
    pub word_lists: Lists,
    /// Phrases inventées par Whisper : (phrases entières, fragments).
    pub hallucinations: (Vec<&'static str>, Vec<&'static str>),
    /// Mots de formule (`hallucinations.formule`) : ajoutés à une phrase connue, elle reste inventée (« merci **beaucoup** d'avoir
    /// regardé **cette vidéo et à bientôt** ») ; tout autre mot en fait une vraie dictée (C2, tâche 4).
    pub hallucination_formula: Vec<&'static str>,
    /// Les signes de la langue, dans l'ordre du fichier.
    pub signs: Vec<Sign>,
    /// Mots (minuscules) qu'une règle de cette langue ne lit qu'en contexte (« tiré » = puce après un saut de ligne seulement) : une
    /// entrée du dictionnaire dont l'« Entendu » est l'un d'eux s'applique partout (`dictionary::conflicts`). Jamais repris d'une autre langue.
    pub context_words: Vec<&'static str>,
    /// Pour certains de ces mots, une phrase courte où le mot est un mot courant (« J'ai tiré ») : sert d'exemple au signal ; sans elle, pas d'exemple.
    pub context_examples: Vec<(&'static str, &'static str)>,
    /// Les mots que les signes de cette langue (ou d'une autre, `mots` d'un signe) consultent.
    pub words: Option<Words>,
    /// Les phrases par défaut des commandes intégrées dans cette langue : identifiant de la commande → phrases.
    pub commands: BTreeMap<String, Vec<String>>,
    /// Le modèle d'adresse de chaque site de recherche livré dans cette langue (Wikipédia change de langue) : identifiant → modèle.
    pub sites: BTreeMap<String, String>,
    /// Le début des phrases de recherche (« nouvelle recherche »), tel qu'écrit : une phrase qui commence ainsi sans site connu est une
    /// recherche inconnue, jamais une consigne.
    pub search_leads: Vec<&'static str>,
    /// Les mots d'ouverture des applications (« ouvre », « lance »…), défaut du réglage `voiceAppOpeners` (`amorcesApplications`).
    pub app_openers: Vec<&'static str>,
    /// Les mots qui, en tête du reste de « nouveau mail », annoncent l'objet (« objet », « sujet »).
    pub subject_leads: Vec<&'static str>,
    /// Mots pivots d'une commande sur sélection (formes normalisées) : une phrase qui en contient un est prise pour une commande mal dite.
    pub pivots: Vec<&'static str>,
    /// Les guillemets que la commande « entre guillemets » met autour de la sélection (ouvrant, fermant).
    pub quotes: Option<(&'static str, &'static str)>,
    /// La consigne de la commande « Reformuler » dans cette langue (`consigneReformuler` de `dictee.json`) : envoyée au modèle avec la
    /// sélection, comme une consigne dite. Absente : celle du pack par défaut (le français), voir [`rephrase_instruction`].
    pub rephrase: Option<&'static str>,
}

/// Les listes de mots que la mise au propre et le filtre de Whisper consultent (clé `listes` de `dictee.json`). Une clé absente du pack
/// est reprise du pack par défaut (`listesParDefaut` de `langue.json`, le français) : c'est ce que font l'anglais, `multi` et toute langue
/// qui n'en dit rien. Une liste vide (`[]`) est une réponse : la langue n'a pas ce mécanisme (l'espagnol n'a pas de reprises).
/// Les listes d'une langue sont complètes, jamais ajoutées à celles du français.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lists {
    /// Mot seul qui est une hésitation (« euh », « euuh »), motif complet entre `^` et `$`.
    pub hesitation: Option<&'static Regex>,
    /// Mots à prendre aussi pour une hésitation (« enfin » corrige souvent ce qui précède).
    pub hesitation_words: Option<&'static [&'static str]>,
    /// Tournures d'une reprise (« non pardon », « , tu vois »).
    pub restarts: Option<&'static [&'static str]>,
    /// Mots qui se répètent légitimement (« oui oui », « sí sí »).
    pub repeats_allowed: Option<&'static [&'static str]>,
    /// Début de phrase mal découpé par Whisper (minuscule après une fin de phrase).
    pub badly_split: Option<&'static Regex>,
    /// Question finie par un point (« est-ce que … . »).
    pub asks_with_period: Option<&'static Regex>,
    /// Hésitations qui ne comptent pas dans le contrôle d'une dictée courte.
    pub short_fillers: Option<&'static [&'static str]>,
    /// Mots passés en tête de réponse pour lire le premier mot qui compte.
    pub leading_skipped: Option<&'static [&'static str]>,
    /// Mots d'ouverture d'une réponse du modèle (« Oui, … », « Voici … »).
    pub openers: Option<&'static [&'static str]>,
    /// Mots de signes dictés, ignorés dans la part de mots gardés.
    pub sign_words: Option<&'static [&'static str]>,
    /// Hésitations ignorées dans le recouvrement dictée / sortie (toutes langues : lues dans le pack par défaut).
    pub fillers: Option<&'static [&'static str]>,
    /// Nombres en lettres et heures que le modèle peut écrire en chiffres (lus dans le pack par défaut).
    pub numbers: Option<&'static [&'static str]>,
}

impl Lists {
    fn or(self, d: &Lists) -> Lists {
        Lists {
            hesitation: self.hesitation.or(d.hesitation),
            hesitation_words: self.hesitation_words.or(d.hesitation_words),
            restarts: self.restarts.or(d.restarts),
            repeats_allowed: self.repeats_allowed.or(d.repeats_allowed),
            badly_split: self.badly_split.or(d.badly_split),
            asks_with_period: self.asks_with_period.or(d.asks_with_period),
            short_fillers: self.short_fillers.or(d.short_fillers),
            leading_skipped: self.leading_skipped.or(d.leading_skipped),
            openers: self.openers.or(d.openers),
            sign_words: self.sign_words.or(d.sign_words),
            fillers: self.fillers.or(d.fillers),
            numbers: self.numbers.or(d.numbers),
        }
    }
}

/// La liste (vide si absente) d'une clé de [`Lists`].
pub fn slice(list: Option<&'static [&'static str]>) -> &'static [&'static str] {
    list.unwrap_or(&[])
}

/// Le contrôle mot à mot s'applique-t-il à cette langue ? Oui pour `multi` et un code sans pack (comme avant) ; sinon selon son pack.
pub fn word_check(code: &str) -> bool {
    get(code).is_none_or(|l| l.word_check)
}

/// Les listes de cette langue (ou celles du pack par défaut pour `multi` et un code sans pack).
pub fn lists(code: &str) -> &'static Lists {
    match get(code) {
        Some(l) => &l.word_lists,
        None => default_lists(),
    }
}

/// Les listes du pack par défaut (`listesParDefaut`), celles qui valent pour toutes les langues quand le pack n'en dit rien.
pub fn default_lists() -> &'static Lists {
    all().iter().find(|l| l.default_lists).or_else(|| all().first()).map(|l| &l.word_lists).unwrap_or(&NO_LISTS)
}

static NO_LISTS: Lists = Lists {
    hesitation: None,
    hesitation_words: None,
    restarts: None,
    repeats_allowed: None,
    badly_split: None,
    asks_with_period: None,
    short_fillers: None,
    leading_skipped: None,
    openers: None,
    sign_words: None,
    fillers: None,
    numbers: None,
};

/// Phrases que Whisper invente sur un audio vide, de toutes les langues : (phrases entières, fragments). Appliquées quelle que soit la
/// langue dictée, dans l'ordre du registre.
pub fn hallucinations() -> &'static (Vec<&'static str>, Vec<&'static str>) {
    static H: OnceLock<(Vec<&'static str>, Vec<&'static str>)> = OnceLock::new();
    H.get_or_init(|| {
        let exact = all().iter().flat_map(|l| l.hallucinations.0.iter().copied()).collect();
        let fragments = all().iter().flat_map(|l| l.hallucinations.1.iter().copied()).collect();
        (exact, fragments)
    })
}

/// Mots de formule de toutes les langues (voir [`Language::hallucination_formula`]).
pub fn hallucination_formula() -> &'static [&'static str] {
    static F: OnceLock<Vec<&'static str>> = OnceLock::new();
    F.get_or_init(|| all().iter().flat_map(|l| l.hallucination_formula.iter().copied()).collect())
}

/// Ce que `dictee.json` apporte, lu.
#[derive(Default)]
struct Dictation {
    lists: Lists,
    hallucinations: (Vec<&'static str>, Vec<&'static str>),
    hallucination_formula: Vec<&'static str>,
    signs: Vec<Sign>,
    context_words: Vec<&'static str>,
    context_examples: Vec<(&'static str, &'static str)>,
    words: Option<Words>,
    commands: BTreeMap<String, Vec<String>>,
    sites: BTreeMap<String, String>,
    search_leads: Vec<&'static str>,
    app_openers: Vec<&'static str>,
    subject_leads: Vec<&'static str>,
    pivots: Vec<&'static str>,
    quotes: Option<(&'static str, &'static str)>,
    rephrase: Option<&'static str>,
}

/// Les langues valides : le français, l'anglais, les autres packs livrés par code, puis les packs ajoutés par code (c'est l'ordre
/// d'application des signes).
struct Registry {
    languages: Vec<Language>,
    /// Les packs écartés (livrés ou ajoutés) : code (ou nom du dossier) → pourquoi. Jamais le code d'un pack livré.
    rejected: BTreeMap<String, String>,
    /// Ce que la personne a posé dans le dossier des langues, avec le rapport de chacun.
    added: Vec<AddedPack>,
    /// Les fichiers des packs ajoutés **acceptés** (`it/langue.json` → texte), servis par [`text`].
    files: BTreeMap<String, String>,
    /// `interface.json` d'un pack ajouté qui porte le code d'un pack livré : ses clés absentes complètent le pack livré.
    completions: BTreeMap<String, String>,
}

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(load)
}

/// Les langues valides.
pub fn all() -> &'static [Language] {
    &registry().languages
}

/// La langue de ce code, si son pack est valide.
pub fn get(code: &str) -> Option<&'static Language> {
    all().iter().find(|l| l.code == code)
}

/// Les packs écartés : code → pourquoi.
pub fn rejected() -> &'static BTreeMap<String, String> {
    &registry().rejected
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

fn load() -> Registry {
    let mut codes: Vec<String> =
        embedded_paths().iter().filter_map(|p| p.split_once('/').map(|(dir, _)| dir.to_string())).filter(|c| is_language_code(c)).collect();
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
    check_words(&mut languages, &mut rejected);
    let (added, files, completions) = added::load_added(&mut languages, &mut rejected);
    complete_default_lists(&mut languages);
    Registry { languages, rejected, added, files, completions }
}

/// Un signe qui cite expressément les mots d'une autre langue (`mots`) : cette langue doit exister et en avoir. Sinon le pack est écarté entier.
fn check_words(languages: &mut Vec<Language>, rejected: &mut BTreeMap<String, String>) {
    let has_words: Vec<&str> = languages.iter().filter(|l| l.words.is_some()).map(|l| l.code).collect();
    let mut invalid = Vec::new();
    for language in languages.iter() {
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
}

/// Les listes qu'un pack n'écrit pas sont celles du pack par défaut (`listesParDefaut`, le français).
fn complete_default_lists(languages: &mut [Language]) {
    let default = languages.iter().find(|l| l.default_lists).or_else(|| languages.first()).map(|l| l.word_lists).unwrap_or_default();
    for language in languages.iter_mut() {
        language.word_lists = language.word_lists.or(&default);
    }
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

/// Lit un pack livré (embarqué).
fn read(code: &str) -> Result<Language, String> {
    read_with(code, &|name| embedded_text(&format!("{code}/{name}")))
}

/// Lit un pack dont `get` donne les fichiers (`langue.json`…) : un pack livré, ou le dossier d'un pack ajouté, déjà lu en mémoire.
fn read_with(code: &str, get: &dyn Fn(&str) -> Option<String>) -> Result<Language, String> {
    let identity: Value =
        serde_json::from_str(&get("langue.json").ok_or("langue.json absent")?).map_err(|e| format!("langue.json illisible ({e})"))?;
    if identity["code"].as_str() != Some(code) {
        return Err("le code de langue.json n'est pas celui du dossier".into());
    }
    // Paramètres de la dictée : un pack qui n'en dit rien reçoit le comportement neutre (aucun signe commun, ni liste, ni « à la ligne »).
    let flag = |key: &str| identity["dictee"][key].as_bool().unwrap_or(false);
    let typography = read_typography(&identity["typographie"])?;
    let code: &'static str = leak(code);
    let prompts = match get("consignes.json") {
        None => None,
        Some(raw) => Some(read_prompts(&raw)?),
    };
    let d = match get("dictee.json") {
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
        default_lists: flag("listesParDefaut"),
        word_check: flag("motAMot"),
        typography,
        prompts,
        word_lists: d.lists,
        hallucinations: d.hallucinations,
        hallucination_formula: d.hallucination_formula,
        signs: d.signs,
        context_words: d.context_words,
        context_examples: d.context_examples,
        words: d.words,
        commands: d.commands,
        sites: d.sites,
        search_leads: d.search_leads,
        app_openers: d.app_openers,
        subject_leads: d.subject_leads,
        pivots: d.pivots,
        quotes: d.quotes,
        rephrase: d.rephrase,
    })
}

/// Les trois paramètres de `typographie` ; une clé absente est neutre, une valeur de guillemets inconnue écarte le pack.
fn read_typography(raw: &Value) -> Result<Typography, String> {
    let flag = |key: &str| raw[key].as_bool().unwrap_or(false);
    let quotes = match raw["guillemets"].as_str() {
        None => Quotes::Free,
        Some(style) => {
            Quotes::from_raw(style).ok_or_else(|| format!("langue.json : guillemets « {style} » inconnu (libre, espaces ou colles)"))?
        }
    };
    Ok(Typography { nbsp_before: flag("espaceInsecableAvant"), quotes, opening_signs: flag("signesOuvrants") })
}

/// Les consignes de mise au propre d'une langue (`consignes.json`) : les lignes de la consigne au modèle, dans l'ordre où l'assemblage les
/// pose, les phrases de style des modes, les exemples. Une seule fonction d'assemblage (`cleaner::system_prompt_in`) les lit : le pack
/// donne les mots, jamais l'ordre ni la logique (« seulement » avant la fin, tutoiement ou vouvoiement, genre, vocabulaire).
/// Le gabarit de la dictée porte `{dictation}` et `{how}`. Tous les champs sont obligatoires, sauf `infinitif` (absent : pas de ligne), `styles` (une phrase absente reste celle
/// du français) et `exemples.apaise` (absent : les exemples du mode Apaisé restent ceux du français).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prompts {
    pub tete: String,
    pub question: String,
    pub supprime_debut: String,
    pub supprime_seulement: String,
    pub supprime_fin: String,
    pub personnes_debut: String,
    pub personnes_vouvoiement: String,
    pub personnes_tutoiement: String,
    pub garde_reecriture: String,
    pub garde_fidele: String,
    pub reprise: String,
    pub ponctuation: String,
    pub signes: String,
    /// Ligne propre à Scriibe, posée juste après `signes` (son exception) : un titre cité entendu à l'impératif s'écrit à l'infinitif.
    /// Absente ou vide : pas de ligne (l'empreinte de Scribe se calcule sans elle).
    #[serde(default)]
    pub infinitif: String,
    pub typographie: String,
    pub langue: String,
    pub genre_masculin: String,
    pub genre_feminin: String,
    pub vocabulaire_debut: String,
    pub vocabulaire_fin: String,
    pub fin: String,
    pub ligne_fidele: String,
    pub style_reecrit_debut: String,
    pub style_reecrit_fin: String,
    pub style_fidele_debut: String,
    pub comment_reecrit: String,
    pub comment_fidele: String,
    pub gabarit: String,
    /// Phrase de style de chaque mode livré qui en a une (clé = identifiant du mode : `formal`, `wellness`, `tech`, `letter`, `sales`, `calm`).
    #[serde(default)]
    pub styles: BTreeMap<String, String>,
    pub exemples: PromptExamples,
}

/// Les exemples de la consigne : paires (dictée, texte attendu).
#[derive(Debug, Deserialize)]
pub struct PromptExamples {
    /// Mises au propre fidèles (modes Simple, Littéral et personnels fidèles).
    pub fideles: Vec<(String, String)>,
    /// Modes de style.
    pub style: Vec<(String, String)>,
    /// Mode Apaisé ; vide : ceux du français.
    #[serde(default)]
    pub apaise: Vec<(String, String)>,
}

fn read_prompts(raw: &str) -> Result<&'static Prompts, String> {
    let prompts: Prompts = serde_json::from_str(raw).map_err(|e| format!("consignes.json illisible ({e})"))?;
    if !prompts.gabarit.contains("{dictation}") || !prompts.gabarit.contains("{how}") {
        return Err("consignes.json : le gabarit doit contenir {dictation} et {how}".into());
    }
    if prompts.exemples.fideles.is_empty() || prompts.exemples.style.is_empty() {
        return Err("consignes.json : exemples.fideles et exemples.style ne peuvent pas être vides".into());
    }
    Ok(Box::leak(Box::new(prompts)))
}

/// Les consignes de cette langue ; celles du français quand son pack n'en a pas (`en`, `multi`, un code sans pack, une langue ajoutée
/// sans `consignes.json`).
pub fn prompts(code: &str) -> &'static Prompts {
    get(code).and_then(|l| l.prompts).unwrap_or_else(default_prompts)
}

/// La langue des consignes pour ce code : lui-même si son pack en a, sinon le pack par défaut (le français).
pub fn prompts_code(code: &str) -> &'static str {
    get(code).filter(|l| l.prompts.is_some()).map_or_else(|| default_language().code, |l| l.code)
}

fn default_language() -> &'static Language {
    all().iter().find(|l| l.default_lists).or_else(|| all().first()).expect("aucun pack de langue valide")
}

/// La consigne de la commande « Reformuler » pour cette langue : celle de son pack, sinon celle du pack par défaut (le français).
pub fn rephrase_instruction(code: &str) -> &'static str {
    get(code)
        .and_then(|l| l.rephrase)
        .or_else(|| default_language().rephrase)
        .expect("le pack par défaut doit avoir une consigneReformuler")
}

/// Les consignes du pack par défaut (`listesParDefaut` : le français).
pub fn default_prompts() -> &'static Prompts {
    default_language().prompts.expect("le pack par défaut doit avoir un consignes.json")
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
            yields: entry["cede"].as_bool().unwrap_or(false),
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
    let optional = |key: &str, name: &str| -> Result<Option<&'static [&'static str]>, String> {
        match file["listes"].get(key) {
            None => Ok(None),
            Some(list) => {
                let items: Vec<&'static str> = list
                    .as_array()
                    .ok_or_else(|| format!("dictee.json : « {name}.{key} » n'est pas une liste"))?
                    .iter()
                    .map(|t| t.as_str().map(leak).ok_or_else(|| format!("dictee.json : « {name}.{key} » : un élément n'est pas un texte")))
                    .collect::<Result<_, _>>()?;
                Ok(Some(Box::leak(items.into_boxed_slice())))
            }
        }
    };
    let pattern = |key: &str| -> Result<Option<&'static Regex>, String> {
        match file["listes"].get(key) {
            None => Ok(None),
            Some(p) => {
                let p = p.as_str().ok_or_else(|| format!("dictee.json : « listes.{key} » n'est pas un texte"))?;
                let re = Regex::new(p).map_err(|e| format!("dictee.json : « listes.{key} » ne compile pas ({e})"))?;
                Ok(Some(Box::leak(Box::new(re))))
            }
        }
    };
    let lists = Lists {
        hesitation: pattern("hesitations")?,
        hesitation_words: optional("hesitationsMots", "listes")?,
        restarts: optional("reprises", "listes")?,
        repeats_allowed: optional("repetitionsPermises", "listes")?,
        badly_split: pattern("debutMalDecoupe")?,
        asks_with_period: pattern("questionsAvecPoint")?,
        short_fillers: optional("remplissagesCourts", "listes")?,
        leading_skipped: optional("ignoresEnTete", "listes")?,
        openers: optional("ouvertures", "listes")?,
        sign_words: optional("motsSignes", "listes")?,
        fillers: optional("remplissages", "listes")?,
        numbers: optional("nombres", "listes")?,
    };
    let hallucination_list = |key: &str| -> Result<Vec<&'static str>, String> {
        match file["hallucinations"].get(key) {
            None => Ok(Vec::new()),
            Some(list) => list
                .as_array()
                .ok_or_else(|| format!("dictee.json : « hallucinations.{key} » n'est pas une liste"))?
                .iter()
                .map(|t| {
                    t.as_str().map(leak).ok_or_else(|| format!("dictee.json : « hallucinations.{key} » : un élément n'est pas un texte"))
                })
                .collect(),
        }
    };
    let hallucinations = (hallucination_list("exactes")?, hallucination_list("fragments")?);
    let hallucination_formula = hallucination_list("formule")?;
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
    let context_words: Vec<&'static str> = match file.get("motsLusEnContexte") {
        None => Vec::new(),
        Some(list) => list
            .as_array()
            .ok_or("dictee.json : « motsLusEnContexte » n'est pas une liste")?
            .iter()
            .map(|t| {
                t.as_str().map(|w| leak(&w.to_lowercase())).ok_or("dictee.json : « motsLusEnContexte » : un élément n'est pas un texte")
            })
            .collect::<Result<_, _>>()?,
    };
    let mut context_examples = Vec::new();
    for (word, example) in file.get("exemplesLusEnContexte").and_then(Value::as_object).into_iter().flatten() {
        let example = example.as_str().ok_or_else(|| format!("dictee.json : « exemplesLusEnContexte.{word} » n'est pas un texte"))?;
        context_examples.push((leak(&word.to_lowercase()), leak(example)));
    }
    Ok(Dictation {
        lists,
        hallucinations,
        hallucination_formula,
        signs,
        context_words,
        context_examples,
        words,
        commands,
        sites,
        search_leads: texts("amorcesRecherche")?,
        app_openers: texts("amorcesApplications")?,
        subject_leads: texts("objetsCourriel")?,
        pivots: texts("pivots")?,
        quotes,
        rephrase: match file.get("consigneReformuler") {
            None => None,
            Some(text) => match text.as_str().map(str::trim).filter(|t| !t.is_empty()) {
                Some(text) => Some(leak(text)),
                None => return Err("dictee.json : « consigneReformuler » doit être un texte non vide".into()),
            },
        },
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
        assert_eq!(signs().len(), 93);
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
    fn the_93_signs_of_scribe_and_scriibe_are_shared_out_by_language() {
        let count = |code: &str| get(code).unwrap().signs.len();
        // Français : 33 + « virgule », « trait d'union », « point de suspension », « slash » (C2, tâches 2 et 5), qui cèdent au dictionnaire.
        assert_eq!((count("fr"), count("en"), count("es")), (37, 23, 33));
        assert_eq!(signs().iter().filter(|s| s.yields).count(), 4);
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
        ids.extend(crate::rewrite::defs().into_iter().map(|d| d.id));
        assert_eq!(ids.len(), 14);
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
                    .chain(&crate::rewrite::defs())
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

    #[test]
    fn the_word_lists_of_each_language_are_those_of_the_code_they_replace() {
        let n = |l: Option<&'static [&'static str]>| slice(l).len();
        let fr = lists("fr");
        assert_eq!(
            (n(fr.restarts), n(fr.repeats_allowed), n(fr.short_fillers), n(fr.leading_skipped), n(fr.openers), n(fr.sign_words)),
            (16, 6, 5, 11, 7, 37)
        );
        assert_eq!((n(fr.fillers), n(fr.numbers), n(fr.hesitation_words)), (6, 31, 1));
        let es = lists("es");
        assert_eq!(
            (n(es.restarts), n(es.repeats_allowed), n(es.short_fillers), n(es.leading_skipped), n(es.openers), n(es.sign_words)),
            (0, 4, 11, 16, 7, 84)
        );
        assert_eq!(n(es.hesitation_words), 0);
    }

    #[test]
    fn a_language_without_lists_takes_those_of_the_default_pack() {
        // L'anglais et `multi` (aucun pack) lisent les listes françaises, comme avant les packs.
        for code in ["en", "multi", "xx"] {
            assert_eq!(slice(lists(code).restarts), slice(lists("fr").restarts), "{code}");
            assert_eq!(slice(lists(code).openers), slice(lists("fr").openers), "{code}");
        }
        assert_ne!(slice(lists("es").openers), slice(lists("fr").openers));
        assert!(get("es").unwrap().typography.opening_signs && !get("fr").unwrap().typography.opening_signs);
    }

    #[test]
    fn whisper_inventions_of_every_language_are_listed() {
        let (exact, fragments) = hallucinations();
        assert_eq!((exact.len(), fragments.len()), (14, 5));
        assert!(exact.contains(&"thank you for watching") && exact.contains(&"música") && fragments.contains(&"amara.org"));
    }

    #[test]
    fn one_table_folds_the_accents_of_every_language() {
        assert_eq!(crate::text::fold_accents("Ça va, œuvre, Pingüino, ÑANDÚ, straße"), "ca va, oeuvre, pinguino, nandu, strasse");
    }
    #[test]
    fn a_pack_without_prompts_takes_the_french_prompt() {
        // Le français et l'espagnol ont leurs consignes ; l'anglais, `multi` et un code sans pack prennent celles du français (D6).
        assert_eq!((prompts_code("fr"), prompts_code("es")), ("fr", "es"));
        for code in ["en", "multi", "xx"] {
            assert_eq!(prompts_code(code), "fr", "{code}");
            assert!(std::ptr::eq(prompts(code), prompts("fr")), "{code}");
        }
        assert!(!std::ptr::eq(prompts("es"), prompts("fr")));
        assert!(get("en").unwrap().prompts.is_none());
    }

    #[test]
    fn every_shipped_pack_gives_the_instruction_of_the_rephrase_command() {
        for code in ["fr", "en", "es"] {
            let text = get(code).unwrap().rephrase.unwrap_or_else(|| panic!("{code} : consigneReformuler manque"));
            assert_eq!(rephrase_instruction(code), text);
            assert!(text.chars().count() < 400, "{code} : consigne courte (elle part avec chaque reformulation)");
        }
        assert!(rephrase_instruction("fr").starts_with("Reformule simplement"));
        assert!(rephrase_instruction("en").starts_with("Rephrase simply"));
        // Un code sans pack, ou un pack sans consigne, prend celle du français.
        assert_eq!(rephrase_instruction("xx"), rephrase_instruction("fr"));
        // Une consigne vide ou qui n'est pas un texte écarte le pack.
        assert!(read_dictation("fr", r#"{"consigneReformuler": "  "}"#).err().unwrap().contains("consigneReformuler"));
        assert!(read_dictation("fr", r#"{"consigneReformuler": 3}"#).err().unwrap().contains("consigneReformuler"));
        assert!(read_dictation("fr", "{}").unwrap().rephrase.is_none());
    }

    #[test]
    fn the_prompts_of_fr_and_es_have_the_same_shape() {
        for code in ["fr", "es"] {
            let p = prompts(code);
            assert_eq!(
                p.styles.keys().map(String::as_str).collect::<Vec<_>>(),
                ["calm", "formal", "letter", "sales", "tech", "wellness"],
                "{code}"
            );
            assert_eq!((p.exemples.fideles.len(), p.exemples.style.len(), p.exemples.apaise.len()), (6, 3, 3), "{code}");
            assert!(p.gabarit.contains("{dictation}") && p.gabarit.contains("{how}"), "{code}");
        }
    }

    #[test]
    fn the_typography_parameters_of_each_pack_are_those_of_the_code_they_replace() {
        let t = |code: &str| get(code).unwrap().typography;
        assert_eq!(t("fr"), Typography { nbsp_before: true, quotes: Quotes::Free, opening_signs: false });
        assert_eq!(t("es"), Typography { nbsp_before: false, quotes: Quotes::Free, opening_signs: true });
        assert_eq!(t("en"), Typography::default());
        // `multi` (plusieurs langues dans un texte) et un code sans pack : aucune retouche.
        assert_eq!(crate::typography::of(crate::settings::DictationLanguage::MULTI), Typography::default());
    }

    #[test]
    fn a_bad_prompts_or_typography_file_rejects_the_whole_pack() {
        let good: Value = serde_json::from_str(&text("fr/consignes.json").unwrap()).unwrap();
        let without = |key: &str| {
            let mut v = good.clone();
            v.as_object_mut().unwrap().remove(key);
            read_prompts(&v.to_string()).err().unwrap_or_default()
        };
        assert!(without("tete").contains("tete"));
        assert!(without("exemples").contains("exemples"));
        assert!(read_prompts("pas du json").err().unwrap().contains("illisible"));
        let mut template = good.clone();
        template["gabarit"] = "sans marques".into();
        assert!(read_prompts(&template.to_string()).err().unwrap().contains("gabarit"));
        let mut empty = good.clone();
        empty["exemples"]["fideles"] = Value::Array(Vec::new());
        assert!(read_prompts(&empty.to_string()).err().unwrap().contains("exemples"));
        // Les phrases de style et les exemples d'Apaisé sont facultatifs : le français les fournit.
        let mut partial = good.clone();
        partial.as_object_mut().unwrap().remove("styles");
        partial["exemples"].as_object_mut().unwrap().remove("apaise");
        assert!(read_prompts(&partial.to_string()).is_ok());
        assert!(read_typography(&serde_json::json!({"guillemets": "gothiques"})).err().unwrap().contains("gothiques"));
        assert_eq!(read_typography(&Value::Null).unwrap(), Typography::default());
    }

    #[test]
    fn the_word_check_follows_the_pack_and_defaults_to_yes_without_one() {
        assert!(word_check("fr") && word_check("en") && !word_check("es"));
        assert!(word_check("multi") && word_check("xx"));
    }
}
