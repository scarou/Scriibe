//! Signes dictés : « ouvrez la parenthèse » → « ( ». Whisper écrit ces commandes de bien des façons
//! (« Ouvre la parenthèse, », « fermez parenthèse. »…) : chaque signe accepte ces variantes et recolle les espaces.
//! Port de `SpokenSigns.swift` (Scribe).

use crate::re::{cached, is_match, matches_with_group, regex};
use serde::{Deserialize, Serialize};

/// Ouvrant : collé au mot qui suit. Fermant : collé au mot qui précède. Ligne : coupe la ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Opening,
    Closing,
    Line,
    /// Collé des deux côtés : « jean arobase gmail » → « jean@gmail ».
    Glued,
    /// Espace de chaque côté : « tom esperluette jerry » → « tom & jerry ».
    Spaced,
    /// Collé au mot qui précède : « gmail point com » → « gmail.com ».
    Suffix,
}

/// Un signe dicté, tel que le pack de sa langue le décrit (`langues/<code>/dictee.json`, voir [`crate::packs`]).
#[derive(Debug, Clone)]
pub struct Sign {
    pub said: &'static str,
    pub pattern: &'static str,
    pub written: &'static str,
    pub kind: Kind,
    /// Reconnu seulement quand il est dit seul, entre deux ponctuations (voir [`lone_line`]) : `pattern` n'est pas utilisé.
    pub isolated: bool,
    /// Le code de la langue dont le pack porte le signe : il n'est actif que si cette langue est dictée (S18 : les signes anglais ne
    /// s'appliquent pas à une dictée française), sauf s'il est `common`.
    pub lang: &'static str,
    /// Signe commun : actif en dictée de toute langue dont le pack dit `signesCommuns`, et sans langue (texte traduit). Ce sont les signes de
    /// Scribe (français historique, plus les symboles que le français et l'anglais disent pareil) : jamais actifs en dictée espagnole seule.
    pub common: bool,
    /// Sans mot descriptif : le signe est assez net pour ne pas s'écarter derrière « mi », « el »… (« mi guion bajo archivo »).
    pub bare: bool,
    /// Signe ajouté après Scribe (`cede` dans le fichier, C2) : il s'efface devant une entrée « Entendu → Écrit » de l'utilisateur dont
    /// l'« Entendu » le contient et qui écrit autre chose (« slash » → « barre ») : une entrée faite avant lui garde son effet.
    pub yields: bool,
    /// Le code de la langue dont le pack fournit les mots descriptifs et ceux qui gardent la virgule (la sienne, sauf `mots` dans le fichier :
    /// les signes anglais de Scribe se lisent avec la liste française, qui contient aussi des mots anglais).
    pub words: &'static str,
    /// Rang d'application parmi les signes de toutes les langues (`rang` dans le fichier) : en `multi`, l'ordre peut changer le résultat
    /// (« exclamation mark point com »). Sans rang, après tous les autres, dans l'ordre des langues puis du fichier.
    pub rank: u32,
}

/// Quelles langues de signes sont actives : des codes de langue (le français seul, `multi` = les langues de `multi`). `NEUTRAL` : texte
/// traduit, aucune langue : seuls les signes communs s'appliquent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Active(&'static [&'static str]);

impl Active {
    pub const NEUTRAL: Active = Active(&[]);
    pub const FR: Active = Active(&["fr"]);
    pub const EN: Active = Active(&["en"]);
    pub const ES: Active = Active(&["es"]);
    pub const BOTH: Active = Active(&["fr", "en", "es"]);

    /// Les signes de la langue dictée ; `multi` : ceux de toutes les langues de `multi`. Pas de signe espagnol en dictée française, ni
    /// l'inverse.
    pub fn of(language: crate::settings::DictationLanguage) -> Active {
        if language.is_multi() {
            return Active(crate::packs::multi_codes());
        }
        crate::packs::get(language.raw()).map_or(Active::NEUTRAL, |l| Active(l.just))
    }

    /// Cette langue est-elle active ?
    pub fn has(self, code: &str) -> bool {
        self.0.contains(&code)
    }

    /// Aucune langue : texte traduit.
    pub fn is_neutral(self) -> bool {
        self.0.is_empty()
    }

    /// Les packs des langues actives (aucun pour `NEUTRAL`).
    pub(crate) fn languages(self) -> impl Iterator<Item = &'static crate::packs::Language> {
        self.0.iter().filter_map(|c| crate::packs::get(c))
    }

    fn any(self, test: impl Fn(&crate::packs::Language) -> bool) -> bool {
        self.0.iter().filter_map(|c| crate::packs::get(c)).any(test)
    }

    pub(crate) fn allows(self, sign: &Sign) -> bool {
        if sign.common {
            // `NEUTRAL` (texte traduit) garde les signes communs ; l'espagnol seul les écarte (son pack n'a pas `signesCommuns`).
            self.is_neutral() || self.any(|l| l.common_signs)
        } else {
            self.has(sign.lang)
        }
    }

    /// « à la ligne » dit seul coupe la ligne (pack : `aLaLigneSeul`) ; en dictée espagnole seule, il reste du texte.
    fn lone_line(self) -> bool {
        self.is_neutral() || self.any(|l| l.lone_line)
    }
}

/// Le caractère mis devant un élément de liste dicté (« tiret du lait » → « - du lait »).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListBullet {
    #[default]
    Dash,
    Dot,
    Star,
}

impl ListBullet {
    pub fn symbol(self) -> &'static str {
        match self {
            ListBullet::Dash => "-",
            ListBullet::Dot => "•",
            ListBullet::Star => "*",
        }
    }
}

const BLANK: &str = r"[ \t\x{00A0}\x{202F}]";

/// Nombres en lettres reconnus après « point » (du plus long au plus court : l'ordre n'a pas d'effet sur le résultat, il rend le motif stable).
const NUMBER_WORDS: [(&str, u32); 13] = [
    ("quatre", 4),
    ("douze", 12),
    ("trois", 3),
    ("onze", 11),
    ("deux", 2),
    ("cinq", 5),
    ("sept", 7),
    ("huit", 8),
    ("neuf", 9),
    ("une", 1),
    ("six", 6),
    ("dix", 10),
    ("un", 1),
];

fn number_words_alternation() -> String {
    NUMBER_WORDS.iter().map(|(w, _)| *w).collect::<Vec<_>>().join("|")
}

fn number_of_word(word: &str) -> Option<u32> {
    NUMBER_WORDS.iter().find(|(w, _)| *w == word).map(|(_, n)| *n)
}

// Début de dictée, fin de phrase ou saut de ligne devant (ou une ponctuation déjà absorbée par le « à la ligne » d'avant : deux de suite
// font deux coupures) ; ponctuation (ou fin) derrière. La virgule de Whisper devant saute, et les sauts de ligne qu'il a mis lui-même
// autour (un par segment, deux après une longue pause) sont absorbés : « à la ligne » donne une seule coupure.
// (Le moteur n'accepte pas une assertion arrière de longueur variable : « {0,2} » blancs est écrit en trois assertions de longueur fixe.)
regex!(
    LONE_LINE,
    format!(
        r"(?i)(^|[,.;:!?…]|\n|(?:(?<=[,.;:!?…\n])|(?<=[,.;:!?…\n][ \t])|(?<=[,.;:!?…\n][ \t]{{2}})))(?>(?:{b}|\n)*)[àa]{b}+la{b}+ligne(?![\p{{L}}\p{{N}}])(?={b}*(?:[,.;:…]|\n|$)){b}*(?:\.{{1,3}}|…|[,;:])?(?:{b}|\n)*",
        b = BLANK
    )
);

// Whisper n'écrit parfois aucune ponctuation (« Ma liste à la ligne tirée du lait à la ligne tirée du pain »), constaté avec la voix de
// L'auteur : « à la ligne » devant un début d'élément de liste (« tiret », « puce », « numéro suivant », « point 2 ») est alors une
// commande aussi. Devant un autre mot, rien ne le distingue de « aller à la ligne 5 » : il reste du texte (« retour à la ligne » marche partout).
fn list_start() -> String {
    let b = BLANK;
    format!(
        r"(?:(?:tir(?:et|er|ez|ée|é)|puce|num[ée]ro{b}+suivant)(?![\p{{L}}\p{{N}}'’-])|point{b}+(?:\d{{1,2}}|(?:{words})(?={b}*[,.:;]))(?![\p{{L}}\p{{N}}]|[.,]\d|{b}+\d))(?={b}*[,.:;–—]?{b}*[\p{{L}}\p{{N}}])",
        words = number_words_alternation()
    )
}
regex!(
    LONE_LINE_BEFORE_LIST,
    format!(
        r"(?i)(?>(?:{b}|\n)*),?(?>(?:{b}|\n)*)(?<![\p{{L}}\p{{N}}'’])à{b}+la{b}+ligne(?![\p{{L}}\p{{N}}])(?:{b}|\n)*(?={ls})",
        b = BLANK,
        ls = list_start()
    )
);

/// Remplace les signes dictés de la liste intégrée, puis les débuts d'éléments de liste (« tiret », « point un »…).
pub fn apply(text: &str, bullet: ListBullet, lists: bool) -> String {
    apply_for(text, bullet, lists, Active::FR)
}

/// Comme [`apply`], avec les signes des langues `active` (français seul pour `apply`, qui garde le comportement de Scribe).
pub fn apply_for(text: &str, bullet: ListBullet, lists: bool, active: Active) -> String {
    apply_skipping(text, bullet, lists, active, &|_| false)
}

/// Vrai si `sign` (avec `cede`) s'efface devant la correction (`heard` → `written`) : l'« Entendu » contient le signe, et l'entrée
/// écrit autre chose que lui.
pub fn yields_to(sign: &Sign, heard: &str, written: &str) -> bool {
    if !sign.yields || sign.isolated || written.trim() == sign.written.trim() {
        return false;
    }
    cached(&format!(r"(?i)(?<![\p{{L}}\p{{N}}])(?:{})(?![\p{{L}}\p{{N}}])", sign.pattern)).is_some_and(|re| is_match(&re, heard))
}

/// Vrai si l'entrée « Entendu → Écrit » de l'utilisateur refait exactement un signe ajouté après Scribe (« Virgule » → « , » créée
/// avant C2) : le signe intégré, avec ses gardes de sens figuré (« en virgule flottante »), suffit ; l'entrée, appliquée sans
/// garde, les déferait (essai réel C2, tâche 6). Pas si le signe intégré cède lui-même (`skipped`) : l'entrée fait alors le travail. L'entrée n'est ni modifiée ni effacée.
pub fn duplicates_builtin(heard: &str, written: &str, active: Active, skipped: &dyn Fn(&Sign) -> bool) -> bool {
    crate::packs::signs().iter().any(|sign| {
        sign.yields
            && !sign.isolated
            && active.allows(sign)
            && !skipped(sign)
            && written.trim() == sign.written.trim()
            && cached(&format!(r"(?i)^(?:{})$", sign.pattern)).is_some_and(|re| is_match(&re, heard.trim()))
    })
}

/// Comme [`apply_for`], sans les signes pour lesquels `skip` est vrai (signes qui cèdent au dictionnaire, voir [`yields_to`]).
pub fn apply_skipping(text: &str, bullet: ListBullet, lists: bool, active: Active, skip: &dyn Fn(&Sign) -> bool) -> String {
    let mut t = text.to_string();
    let mut changed = false;
    for sign in crate::packs::signs().iter().filter(|s| !s.isolated && active.allows(s) && !skip(s)) {
        let (out, n) = replace_with(sign.pattern, sign.kind, sign.written, &t, sign.words_of());
        t = out;
        changed = changed || n > 0;
    }
    if !active.is_neutral() {
        let restored = restore_dropped_at(&t);
        if restored != t {
            t = restored;
            changed = true;
        }
    }
    // « à la ligne » dit seul : selon le pack de la langue dictée (en dictée espagnole seule, il reste du texte).
    if active.lone_line() {
        let alone = lone_line(&t);
        if alone != t {
            t = alone;
            changed = true;
        }
    }
    if lists {
        let listed = list_items(&t, bullet);
        if listed != t {
            t = listed;
            changed = true;
        }
    }
    // Liste espagnole : « guion » en début de ligne, même quand les listes françaises sont coupées.
    if active.has("es") {
        let listed = spanish_list_items(&t, bullet);
        if listed != t {
            t = listed;
            changed = true;
        }
    }
    if changed {
        tidy(&t)
    } else {
        t
    }
}

// Whisper efface souvent « arobase » et écrit « jean.gmail.com » (essai réel du 07/11/2026). Un site « jean.gmail.com » n'existe pas : une adresse
// d'un fournisseur de courriel courant, précédée d'un seul nom collé par un point, retrouve son « @ ». Hors « www », « mail », « accounts »…
regex!(
    DROPPED_AT,
    r"(?i)(?<![\p{L}\p{N}_.@%+-])(?!(?:www|mail|accounts|support|help)\.(?:gmail|googlemail|hotmail|icloud)\.)([\p{L}\p{N}_-]+(?:\.[\p{L}\p{N}_-]+)*)\.(gmail|googlemail|hotmail|icloud)\.(com|fr|net)(?![\p{L}\p{N}])"
);

fn restore_dropped_at(text: &str) -> String {
    if !text.contains('.') {
        return text.to_string();
    }
    let known = DROPPED_AT.replace_all(text, "${1}@${2}.${3}");
    restore_dropped_at_any(&known)
}

// C1 tâche 3 (2c) : même oubli de Whisper pour un domaine quelconque (« jean.exemple.fr »). Un nom à points se distingue d'un site
// seulement par la phrase : on ne rattrape donc que si les mots qui précèdent disent qu'il s'agit d'une adresse (voir `says_address`).
regex!(
    DROPPED_AT_ANY,
    r"(?i)(?<![\p{L}\p{N}_.@%+/-])([\p{L}\p{N}_-]+(?:\.[\p{L}\p{N}_-]+)*)\.([\p{L}\p{N}-]+)\.(fr|com|net|org|eu|be|ch|ca|io|info)(?![\p{L}\p{N}/])"
);
// Mots qui disent « adresse de courriel » (français, anglais, espagnol) ; « écris-moi à », « contactez-moi à » montrent la même chose.
regex!(
    ADDRESS_WORDS,
    r"(?i)(?<![\p{L}\p{N}])(?:adresses?|e-?mails?|mails?|courriels?|correos?|direcci[oó]n|address|(?:[ée]cri(?:s|vez|re)|contact(?:e|ez|er))(?:-(?:moi|nous|lui))?\s+(?:à|a))(?![\p{L}\p{N}])"
);
// Mots qui disent « un site » : la phrase parle d'une page, pas d'une personne (« l'adresse du site est docs.exemple.org »).
regex!(
    SITE_WORDS,
    r"(?i)(?<![\p{L}\p{N}])(?:sites?|web|url|liens?|pages?|blog|serveur|domaine|dossier|fichier|https?|www|api|d[ée]p[ôo]t|repo|ip|dns|h[ôo]te|host|wiki|portail|intranet|applis?|applications?|plateforme|sur\s+(?:le|la|l'|internet))(?![\p{L}\p{N}])"
);

/// Les derniers mots (de la même phrase) avant `at` disent-ils qu'il s'agit d'une adresse de courriel, et non d'un site ?
fn says_address(text: &str, at: usize) -> bool {
    let before = &text[..at];
    // Dans la même phrase seulement ; six mots au plus, pour qu'« adresse » dit plus tôt ne qualifie pas n'importe quel nom à points.
    let sentence = before.rfind(['.', '!', '?', '\n']).map_or(before, |i| &before[i + 1..]);
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let near = words[words.len().saturating_sub(6)..].join(" ");
    is_match(&ADDRESS_WORDS, &near) && !is_match(&SITE_WORDS, &near)
}

fn restore_dropped_at_any(text: &str) -> String {
    let mut out = text.to_string();
    let found: Vec<_> = DROPPED_AT_ANY.captures_iter(text).filter_map(Result::ok).collect();
    // De la fin vers le début, pour que les positions restent justes.
    for c in found.into_iter().rev() {
        let (Some(whole), Some(local), Some(domain), Some(tld)) = (c.get(0), c.get(1), c.get(2), c.get(3)) else { continue };
        let first = local.as_str().split('.').next().unwrap_or("");
        if first.eq_ignore_ascii_case("www") || !says_address(text, whole.start()) {
            continue;
        }
        out.replace_range(whole.range(), &format!("{}@{}.{}", local.as_str(), domain.as_str(), tld.as_str()));
    }
    out
}

/// Un signe de ponctuation **dicté** (« virgule », « point d'interrogation ») et les mots qui l'entouraient dans la dictée, en minuscules
/// et sans accents (A3 du chantier fidélité : le modèle de mise au propre le retire parfois, voir `word_guard::restore_dictated_signs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictatedSign {
    pub before: String,
    pub sign: char,
    /// `None` : le signe terminait la dictée.
    pub after: Option<String>,
}

/// Repère interne : colle devant le signe écrit par la règle, pour le distinguer d'une ponctuation posée par Whisper.
const DICTATED_MARK: char = '\u{E000}';

fn is_dictated_punctuation(sign: &Sign, active: Active) -> bool {
    sign.kind == Kind::Closing && !sign.isolated && active.allows(sign) && matches!(sign.written.trim(), "," | ";" | ":" | "?" | "!" | "…")
}

/// Les signes de ponctuation que la personne a **dits** dans le texte brut de Whisper, avec le mot avant et le mot après. Jamais une
/// ponctuation posée par Whisper : seule une commande reconnue par les règles compte. Un signe collé à autre chose qu'un mot, ou suivi
/// d'un saut de ligne ou d'un autre signe, est laissé de côté.
pub fn dictated_signs(raw: &str, active: Active) -> Vec<DictatedSign> {
    // Les signes de ponctuation reçoivent un repère (à la place de leur écriture), puis les autres signes (« à la ligne », parenthèses…)
    // s'appliquent comme dans la dictée : « liste virgule à la ligne » garde sa virgule avant la coupure de ligne.
    let mut text = raw.to_string();
    for sign in crate::packs::signs().iter().filter(|s| is_dictated_punctuation(s, active)) {
        let marked = format!("{DICTATED_MARK}{}", sign.written.trim());
        text = replace_with(sign.pattern, Kind::Closing, &marked, &text, sign.words_of()).0;
    }
    let text = apply_skipping(&text, ListBullet::Dash, false, active, &|s| is_dictated_punctuation(s, active));
    let mut found = Vec::new();
    for (i, _) in text.match_indices(DICTATED_MARK) {
        let rest = &text[i + DICTATED_MARK.len_utf8()..];
        // Un autre signe a pu absorber le signe (« virgule retour à la ligne » : la virgule saute devant la coupure de ligne).
        let Some(sign) = rest.chars().next().filter(|c| ",;:?!…".contains(*c)) else { continue };
        let before: String = text[..i].chars().rev().take_while(|c| c.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
        if before.is_empty() {
            continue;
        }
        let tail = rest[sign.len_utf8()..].trim_start_matches([' ', '\t', '\u{a0}', '\u{202f}']);
        let after = if tail.is_empty() {
            None
        } else {
            let word: String = tail.chars().take_while(|c| c.is_alphanumeric()).collect();
            if word.is_empty() {
                continue;
            }
            Some(crate::text::fold_accents(&word))
        };
        found.push(DictatedSign { before: crate::text::fold_accents(&before), sign, after });
    }
    found
}

/// « à la ligne » dit seul (« Les courses, à la ligne, du lait ») coupe la ligne comme « retour à la ligne » ;
/// dans une phrase (« aller à la ligne 5 », « passer à la ligne suivante », « arrivé à la ligne d'arrivée ») il reste du texte.
pub fn lone_line(text: &str) -> String {
    if !text.to_lowercase().contains("ligne") {
        return text.to_string();
    }
    // D'abord sans ponctuation devant un début de liste, pour que le premier motif ne les voie pas.
    let mut out = text.to_string();
    for (whole, _) in matches_with_group(&LONE_LINE_BEFORE_LIST, text, 0).into_iter().rev() {
        out.replace_range(whole.0..whole.1, "\n");
    }
    if out != text {
        return lone_line(&out);
    }
    for (whole, before) in matches_with_group(&LONE_LINE, text, 1).into_iter().rev() {
        // Le signe qui précède reste s'il termine une phrase (« Bonjour. À la ligne » → « Bonjour. ⏎ ») ; la virgule saute.
        let before = &text[before.0..before.1];
        let keep = if before.is_empty() || ",\n".contains(before) { "" } else { before };
        out.replace_range(whole.0..whole.1, &format!("{keep}\n"));
    }
    out
}

// MARK: Listes à puces et numérotées

fn item_tail() -> String {
    format!(r"{b}*[,.:;–—]?{b}*(\S.*)$", b = BLANK)
}
regex!(BULLET_ITEM, format!(r"(?i)^{b}*(?:tiret|puce)(?![\p{{L}}\p{{N}}'’-]){t}", b = BLANK, t = item_tail()));
// Whisper entend parfois « tiret » comme « tirer », « tirez », « tiré » ou « tirée » : ces verbes ordinaires ne comptent
// qu'après un saut de ligne, jamais en tête de dictée (« Tirez la porte. »).
// Scriibe (S12) : Whisper écrit aussi « puce » en « + » ou « pus » (« retour à la ligne + du pain », « retour à la ligne, Pus du pain ») ; même règle, après un saut de ligne seulement
// (« +33 6… » et « 1 + 2 » ne sont jamais en tête de ligne suivie d'un blanc et d'un mot).
regex!(MISHEARD_BULLET, format!(r"(?i)^{b}*(?:tirer|tirez|tirée|tiré|pus|\+)(?![\p{{L}}\p{{N}}'’-]){t}", b = BLANK, t = item_tail()));
// « point 1 » mais pas « point 1,5 » (un nombre à virgule) ; en lettres, « point un, » demande sa ponctuation (« point un peu plus » reste du texte).
regex!(
    NUMBERED_ITEM,
    format!(
        r"(?i)^{b}*point{b}+(\d{{1,2}}|(?:{w})(?={b}*[,.:;]))(?![\p{{L}}\p{{N}}]|[.,]\d|{b}+\d){t}",
        b = BLANK,
        w = number_words_alternation(),
        t = item_tail()
    )
);
regex!(NEXT_ITEM, format!(r"(?i)^{b}*num[ée]ro{b}+suivant(?![\p{{L}}\p{{N}}]){t}", b = BLANK, t = item_tail()));
regex!(ANY_LIST_WORD, r"(?i)tir(?:et|er|ez|é)|puce|pus|point|num[ée]ro|\+");
regex!(NUMBERED_LINE, r"^[ \t]*(\d{1,2})\.[ \t]");

/// Au début d'une ligne seulement : « tiret » (ou « tirer », « tirez », « tiré », « tirée », « pus » ou « + » mal entendus, après un saut de ligne)
/// ou « puce » → le caractère de puce ; « point un » ou « point 2 » → « 1. », « 2. » ; « numéro suivant » → le numéro d'après
/// (1 si la ligne précédente n'est pas numérotée). Une commande sans rien derrière (« Tiret. ») ou au milieu d'une phrase
/// (« il a mis un tiret ») reste du texte. La majuscule n'est pas forcée.
pub fn list_items(text: &str, bullet: ListBullet) -> String {
    if !is_match(&ANY_LIST_WORD, text) {
        return text.to_string();
    }
    let mut previous_number: Option<u32> = None;
    let mut lines = Vec::new();
    for (index, line) in text.split('\n').enumerate() {
        // Un reste sans lettre ni chiffre (« Tiret. ») n'est pas un élément.
        let rest = |content: &str| content.chars().any(|c| c.is_alphanumeric()).then(|| content.to_string());
        // Une ligne vide (« nouveau paragraphe ») ne coupe pas la numérotation.
        if line.chars().all(char::is_whitespace) {
            lines.push(line.to_string());
            continue;
        }
        let group = |re: &fancy_regex::Regex, n: usize| -> Option<(String, Option<String>)> {
            let caps = re.captures(line).ok().flatten()?;
            let content = caps.get(n)?.as_str().to_string();
            let first = if n == 2 { caps.get(1).map(|m| m.as_str().to_string()) } else { None };
            Some((content, first))
        };
        let bulleted = group(&BULLET_ITEM, 1).or_else(|| if index > 0 { group(&MISHEARD_BULLET, 1) } else { None });
        if let Some(content) = bulleted.and_then(|(c, _)| rest(&c)) {
            previous_number = None;
            lines.push(format!("{} {}", bullet.symbol(), content));
            continue;
        }
        let mut number: Option<u32> = None;
        let mut content: Option<String> = None;
        if let Some((c, said)) = group(&NUMBERED_ITEM, 2) {
            if let Some(c) = rest(&c) {
                let said = said.unwrap_or_default().to_lowercase();
                number = said.parse().ok().or_else(|| number_of_word(&said));
                content = Some(c);
            }
        }
        if content.is_none() {
            if let Some((c, _)) = group(&NEXT_ITEM, 1) {
                if let Some(c) = rest(&c) {
                    number = Some(previous_number.unwrap_or(0) + 1);
                    content = Some(c);
                }
            }
        }
        if let (Some(number), Some(content)) = (number, content) {
            previous_number = Some(number);
            lines.push(format!("{number}. {content}"));
            continue;
        }
        // Une ligne déjà numérotée (« 3. café ») continue la suite ; toute autre ligne l'interrompt.
        previous_number = NUMBERED_LINE.captures(line).ok().flatten().and_then(|c| c.get(1)).and_then(|m| m.as_str().parse().ok());
        lines.push(line.to_string());
    }
    lines.join("\n")
}

regex!(GUION_ITEM, format!(r"(?i)^{b}*gui[oó]n(?![\p{{L}}\p{{N}}'’-]){t}", b = BLANK, t = item_tail()));

/// Premiers mots qui montrent que « guion » en tête de ligne est le nom (« Guion de la película… ») et non une puce.
const GUION_NOUN_FOLLOWERS: [&str; 11] = ["de", "del", "para", "que", "es", "era", "fue", "está", "esta", "estaba", "y"];

/// Espagnol : « guion » au début d'une ligne (ou de la dictée) → le caractère de puce, comme « tiret » en français (« guion pan » → « - pan »).
/// Une commande sans rien derrière (« Guion. ») reste du texte, ainsi qu'un début de phrase sur le nom (« Guion de la película… »).
pub fn spanish_list_items(text: &str, bullet: ListBullet) -> String {
    if !text.to_lowercase().contains("gui") {
        return text.to_string();
    }
    text.split('\n')
        .map(|line| {
            let Some(content) = GUION_ITEM.captures(line).ok().flatten().and_then(|c| c.get(1)).map(|m| m.as_str()) else {
                return line.to_string();
            };
            let first = content.split_whitespace().next().unwrap_or("").to_lowercase();
            if !content.chars().any(|c| c.is_alphanumeric()) || GUION_NOUN_FOLLOWERS.contains(&first.as_str()) {
                return line.to_string();
            }
            format!("{} {}", bullet.symbol(), content)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Une correction du dictionnaire qui n'écrit que de la ponctuation (« trois points d'exclamation » → « !!! »)
/// suit les mêmes règles d'espacement ; renvoie `None` pour une correction ordinaire (« pour cent » → « % » garde ses espaces).
pub fn kind_of(written: &str) -> Option<Kind> {
    let signs: Vec<char> = written.chars().filter(|c| *c != ' ' && *c != '\u{00A0}').collect();
    if signs.is_empty() {
        return None;
    }
    if signs.iter().all(|c| *c == '\n') {
        return Some(Kind::Line);
    }
    if signs.iter().all(|c| "([{«“".contains(*c)) {
        return Some(Kind::Opening);
    }
    if signs.iter().all(|c| ".,;:!?…)]}»”".contains(*c)) {
        return Some(Kind::Closing);
    }
    None
}

/// Ce qui change d'une langue de signes à l'autre dans [`replace_with`] (lu dans `mots` de `dictee.json`) : les mots qui, juste avant la
/// commande, montrent qu'on parle d'un signe au lieu de le dicter (« je ferme la parenthèse », « un nouveau paragraphe »,
/// « hay que cerrar paréntesis »), et les mots qui gardent la virgule de Whisper après un signe fermant (« fermez les guillemets, puis il
/// est parti »). La liste française reste celle de Scribe (elle contient aussi des mots anglais, S18) : la liste espagnole est propre à
/// Scriibe.
#[derive(Debug)]
pub struct Words {
    pub describing: Vec<&'static str>,
    pub keeps: &'static str,
}

/// Aucun mot : rien ne montre qu'on parle du signe, et la virgule saute toujours (`(?!)` ne correspond à rien).
const NO_WORDS: (&[&str], &str) = (&[], "(?!)");

impl Sign {
    /// `(mots descriptifs, mots qui gardent la virgule)` de ce signe, selon le pack qui les fournit.
    fn words_of(&self) -> (&[&'static str], &'static str) {
        let Some(words) = crate::packs::get(self.words).and_then(|l| l.words.as_ref()) else { return NO_WORDS };
        (if self.bare { &[] } else { &words.describing }, words.keeps)
    }
}

/// Remplace `core` (motif, sans tenir compte des majuscules) en absorbant la ponctuation que Whisper met autour.
/// Renvoie le nouveau texte et le nombre de remplacements.
pub fn replace(core: &str, kind: Kind, written: &str, text: &str) -> (String, usize) {
    let (describing, keeps) = crate::packs::get("fr").and_then(|l| l.words.as_ref()).map_or(NO_WORDS, |w| (&w.describing[..], w.keeps));
    replace_with(core, kind, written, text, (describing, keeps))
}

/// Guillemet ouvrant que Whisper a mis juste avant une commande de guillemets : posé en début de mot (après un blanc ou une ouverture),
/// jamais collé à la fin d'un mot ou d'une ponctuation (`"Bonjour" ouvrez les guillemets` garde les siens).
const WHISPER_QUOTE_BEFORE: &str = r#"(?:(?<![^\s(\[{])[«"“][ \t\n]*)?"#;
/// Guillemet fermant que Whisper a mis juste après la commande : suivi d'un blanc, d'une ponctuation ou de la fin du texte, jamais d'un mot
/// (`ouvrez les guillemets "bonjour` : c'est un guillemet ouvrant de la personne).
const WHISPER_QUOTE_AFTER: &str = r#"(?:[ \t]*[»"”](?![^\s.,;:!?)\]}]))?"#;

fn replace_with(core: &str, kind: Kind, written: &str, text: &str, (describing, keeps): (&[&str], &str)) -> (String, usize) {
    let (before, after) = match kind {
        Kind::Opening => (r"[ \t]*,?[ \t]*".to_string(), r"[ \t]*[,.;:]?[ \t]*".to_string()),
        Kind::Closing => {
            // « génial, trois points d'exclamation ! » → « génial!!! » : un point ou le même signe ajouté par Whisper ferait double emploi.
            // « fermez la parenthèse, est arrivé » : la virgule de Whisper après une parenthèse, un crochet ou des guillemets saute,
            // sauf devant un mot qui ouvre une nouvelle proposition (« fermez les guillemets, puis il est parti »).
            // C2 (écart voulu avec Scribe, docs/ECARTS.md) : après `! ? . … ; : ,` la virgule de Whisper saute aussi (« génial!, merci »
            // ne s'écrit jamais), sans exception de mot de liaison ; un saut de ligne que le moteur a mis autour du signe est absorbé.
            let last = written.chars().last().unwrap_or(' ');
            let after = if "!?.…".contains(last) {
                format!(r"(?:[ \t]*[{}])?", fancy_regex::escape(&format!(".{last},")))
            } else if ";:,".contains(last) {
                r"(?:[ \t]*,)?".to_string()
            } else if ")]»}".contains(last) {
                format!(r"(?:[ \t]*,(?=[ \t\n]+(?!{keeps}(?![\p{{L}}]))))?")
            } else {
                String::new()
            };
            // C2 (essai du 07/12) : le même `?` ou `!` mis par Whisper juste avant le signe dicté saute aussi (« vas-tu ? Point
            // d'interrogation. » donnait « vas-tu ?? »).
            let same = if "!?".contains(last) { last.to_string() } else { String::new() };
            (format!(r"(?>[ \t\n]*)[,.;{}]?(?>[ \t\n]*)", fancy_regex::escape(&same)), after)
        }
        // Collé : les blancs et les virgules de Whisper autour sont absorbés (C2 : « jean, arobase, gmail » → « jean@gmail ») ; le point
        // reste (la fin de phrase ne disparaît pas).
        Kind::Glued | Kind::Spaced => (r"[ \t]*,?[ \t]*".to_string(), r"[ \t]*(?:,[ \t]*)?".to_string()),
        Kind::Suffix => (r"[ \t]*,?[ \t]*".to_string(), String::new()),
        Kind::Line => {
            // Les sauts de ligne que Whisper a déjà mis autour de la commande (un par segment, deux après une pause) sont absorbés.
            // Atomiques : sans cela, une longue suite d'espaces et de sauts de ligne ralentit la recherche de façon cubique.
            let before = if written.starts_with('.') { r"(?>[ \t\n]*)[,.]?(?>[ \t\n]*)" } else { r"(?>[ \t\n]*),?(?>[ \t\n]*)" };
            (before.to_string(), r"(?>[ \t\n]*)[,.;:]?(?>[ \t\n]*)".to_string())
        }
    };
    // C1 tâche 3 (2a) : à la pause, Whisper met lui-même la commande entre guillemets (« « ouvrez les guillemets » ») ou ouvre un guillemet
    // droit avant la commande ouvrante et le ferme après la fermante. Ces guillemets-là font double emploi avec le signe écrit : ils sautent.
    // Rejeu du 14/12 : « « ouvrez les guillemets dossier » fermez les guillemets » : le guillemet fermant que Whisper a posé, après un blanc,
    // juste avant la commande fermante fait double emploi lui aussi (jamais collé à la fin d'un mot : `"bonjour" fermez…` garde le sien).
    let closing_quote = if matches!(kind, Kind::Closing) { r#"(?:(?<=\s)[»”"](?>[ \t\n]*))?"# } else { "" };
    let (before, after) = if matches!(kind, Kind::Opening | Kind::Closing) && matches!(written.trim(), "«" | "»" | "\"" | "“" | "”") {
        (format!("{before}{closing_quote}{WHISPER_QUOTE_BEFORE}"), format!("{WHISPER_QUOTE_AFTER}{after}"))
    } else {
        (before, after)
    };
    // Pas d'apostrophe juste avant : « j'ouvre une parenthèse » se raconte, ne se dicte pas.
    let pattern = format!(r"(?i){before}(?<![\p{{L}}\p{{N}}'’])({core})(?![\p{{L}}\p{{N}}]){after}");
    let Some(regex) = cached(&pattern) else { return (text.to_string(), 0) };
    let mut out = text.to_string();
    let mut count = 0;
    // De la fin vers le début, pour que les positions restent justes pendant les remplacements.
    for (whole, group) in matches_with_group(&regex, text, 1).into_iter().rev() {
        if describes(&text[..group.0], describing) {
            continue;
        }
        let preceding = text[..whole.0].chars().last();
        let replacement = match kind {
            Kind::Opening => format!(" {written}"),
            // Le même signe collé déjà écrit par Whisper juste avant ne se double pas (essai Windows C7 : « porte-traits d'union
            // monnaie » → « porte-monnaie », pas « porte--monnaie »).
            Kind::Glued if preceding.is_some_and(|p| written.chars().eq([p])) => String::new(),
            Kind::Glued | Kind::Suffix => written.to_string(),
            // Espace après seulement devant un mot : « tom & jerry », mais « tom & » en fin de phrase ou devant une ponctuation.
            Kind::Spaced => match text[whole.1..].chars().next() {
                Some(c) if c.is_alphanumeric() => format!(" {written} "),
                _ => format!(" {written}"),
            },
            // « Tu viens ? Point à la ligne » : le point d'interrogation suffit.
            Kind::Line if written.starts_with('.') && preceding.is_some_and(|p| "?!….".contains(p)) => written[1..].to_string(),
            _ => written.to_string(),
        };
        out.replace_range(whole.0..whole.1, &replacement);
        count += 1;
    }
    (out, count)
}

/// Vrai si le texte qui précède la commande se termine par un des mots `describing` (sans ponctuation entre les deux).
fn describes(before: &str, describing: &[&str]) -> bool {
    let Some(last) = before.chars().last() else { return false };
    if last != ' ' && last != '\t' {
        return false;
    }
    let trimmed = before.trim_matches(|c: char| c.is_whitespace() && c != '\n' && c != '\r');
    if !trimmed.chars().last().is_some_and(char::is_alphabetic) {
        return false;
    }
    // Le dernier mot entier : « rendez-vous » n'est pas « vous », « l'heure » n'est pas « heure ».
    let word = trimmed.split_whitespace().last().map(str::to_lowercase).unwrap_or_default();
    describing.contains(&word.as_str())
}

regex!(LEADING_BLANKS, r"(?m)^[ \t]+");
regex!(TRAILING_BLANKS, r"[ \t]+(?=\n)");
regex!(DOUBLE_SPACES, r"(?<=\S) {2,}");

/// Après remplacement : pas d'espace en début de ligne, pas d'espace double, majuscule en début de ligne.
pub fn tidy(text: &str) -> String {
    let t = LEADING_BLANKS.replace_all(text, "");
    let t = TRAILING_BLANKS.replace_all(&t, "");
    let t = DOUBLE_SPACES.replace_all(&t, " ");
    let mut out = String::with_capacity(t.len());
    let mut capitalize_next = false;
    for ch in t.chars() {
        if ch == '\n' {
            capitalize_next = true;
            out.push(ch);
            continue;
        }
        if capitalize_next && ch.is_alphabetic() {
            out.extend(ch.to_uppercase());
            capitalize_next = false;
            continue;
        }
        if !ch.is_whitespace() {
            capitalize_next = false;
        }
        out.push(ch);
    }
    out
}
