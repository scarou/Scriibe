//! Applications ouvertes à la voix (chantier 6, étape 3) : sous la touche de commande, une phrase choisie (« ouvre le navigateur ») lance une
//! application de la **liste autorisée** de la personne. Couche pure : on ne dit ici que **quelle** application est demandée ; l'énumération
//! des applications installées et le lancement vivent dans `crates/platform` (`installed_apps`), l'aiguillage dans `crates/pipeline`.
//!
//! **Sécurité** : aucune commande système, aucun script, aucun argument. Le réglage ne garde
//! qu'un **identifiant** d'application (identifiant de bundle sur Mac, nom du fichier `.desktop` sous Linux, chemin relatif du raccourci du
//! menu Démarrer sous Windows). À **chaque** lancement, `crates/platform` retrouve cet identifiant dans une énumération fraîche des
//! applications installées et ne lance que ce que **cette liste** désigne : un `voiceApps` écrit à la main ne permet donc rien de plus.
//!
//! Champ **d'ordinateur** (jamais exporté) : les identifiants ne valent que sur ce système. Le journal n'a que `appli.<n>` (ni le nom de
//! l'application, ni les phrases) ; `Debug` masque le nom, l'identifiant et les phrases.

use serde::{Deserialize, Serialize};

use crate::commands::{normalize, Argument, CommandDef, Needs, Scope};
use crate::import_commands::{MAX_PHRASE, MAX_PHRASES};
use crate::settings::AppSettings;

/// Préfixe des identifiants des applications : `appli.<n>` (n ≥ 1). Le journal ne garde que cet identifiant.
pub const PREFIX: &str = "appli.";
/// Identifiant que la page donne à une application pas encore créée, pour contrôler sa première phrase (`commands::validate_phrase`).
pub const NEW: &str = "appli.nouveau";
/// Nombre maximal d'applications.
pub const MAX_APPS: usize = 30;
/// Longueur maximale (en caractères) du nom affiché.
pub const MAX_NAME: usize = 100;
/// Longueur maximale (en caractères) de l'identifiant d'application.
pub const MAX_APP_ID: usize = 300;

/// Nombre maximal de noms à dire par application.
pub const MAX_NAMES: usize = 10;
/// Nombre maximal de mots d'ouverture communs, et longueur maximale (en caractères) de l'un d'eux.
pub const MAX_OPENERS: usize = 30;
pub const MAX_OPENER: usize = 40;

/// Une application de la liste autorisée : un nom (pour s'y retrouver dans la page), l'identifiant système choisi dans la liste des
/// applications installées, des phrases (« ouvre le navigateur ») et des noms à dire (C11 tâche 2). Les phrases valent pour toutes les
/// langues de dictée.
///
/// Les phrases **calculées** ne sont jamais rangées : mots d'ouverture communs × noms (« ouvre » + « Safari » → « ouvre Safari »), voir
/// [`calculated`]. `phrases` ne garde que celles que la personne a écrites ; elles restent valables telles quelles.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceApp {
    pub id: String,
    pub name: String,
    #[serde(rename = "appId")]
    pub app_id: String,
    #[serde(default)]
    pub phrases: Vec<String>,
    /// Les noms ou orthographes à dire (« Word », « le traitement de texte »). Vide : le nom de l'application, par défaut.
    #[serde(default)]
    pub names: Vec<String>,
}

/// Le nom, l'identifiant d'application, les noms à dire et les phrases n'ont rien à faire dans un `{:?}` perdu (journal, message d'erreur).
impl std::fmt::Debug for VoiceApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceApp")
            .field("id", &self.id)
            .field("name", &"<nom>")
            .field("app_id", &"<identifiant>")
            .field("phrases", &self.phrases.len())
            .field("names", &self.names.len())
            .finish()
    }
}

/// Les mots d'ouverture communs choisis par la personne (« ouvre », « lance »…). Absents des réglages (`None`) : ceux des packs de langue
/// ([`default_openers`]). Propre à l'ordinateur, comme `voiceApps`. `Debug` ne montre que leur nombre.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(transparent)]
pub struct Openers(pub Vec<String>);

impl std::fmt::Debug for Openers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Openers({})", self.0.len())
    }
}

/// Les mots d'ouverture par défaut : ceux de chaque pack de langue (`amorcesApplications`), dans l'ordre des packs, sans doublon.
pub fn default_openers() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for lead in crate::packs::all().iter().flat_map(|l| l.app_openers.iter()) {
        if !out.iter().any(|o| normalize(o) == normalize(lead)) {
            out.push((*lead).to_string());
        }
    }
    out
}

/// Les mots d'ouverture en vigueur : ceux de la personne, sinon ceux des packs. Une liste vide choisie par la personne est respectée
/// (seules les phrases écrites restent).
pub fn openers(settings: &AppSettings) -> Vec<String> {
    settings.voice_app_openers.as_ref().map_or_else(default_openers, |o| o.0.clone())
}

/// Les mots d'ouverture lus dans un fichier de réglages : espaces ramenés à un, vides, trop longs et doublons écartés, 30 au plus.
pub fn clean_openers(list: Vec<String>) -> Openers {
    let mut out: Vec<String> = Vec::new();
    for lead in list {
        let lead = lead.split_whitespace().collect::<Vec<_>>().join(" ");
        let n = normalize(&lead);
        if out.len() < MAX_OPENERS && !n.is_empty() && lead.chars().count() <= MAX_OPENER && !out.iter().any(|o| normalize(o) == n) {
            out.push(lead);
        }
    }
    Openers(out)
}

/// Les noms à dire de l'application : ceux de la liste, sinon son nom.
pub fn names_of(app: &VoiceApp) -> Vec<&str> {
    if app.names.is_empty() {
        vec![app.name.as_str()]
    } else {
        app.names.iter().map(String::as_str).collect()
    }
}

/// Une phrase calculée écartée parce qu'elle appartient déjà à autre chose : l'application, la phrase (affichée à la personne seulement),
/// et ce qui la détient (identifiant d'une commande ou d'une application ; `signe` pour un signe dicté, avec sa formule dans `taken_name`).
/// `Debug` masque la phrase et la formule (comme le reste du module).
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Conflict {
    pub app: String,
    pub phrase: String,
    pub taken_by: String,
    pub taken_name: Option<String>,
}

impl std::fmt::Debug for Conflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Conflict")
            .field("app", &self.app)
            .field("phrase", &"<phrase>")
            .field("taken_by", &self.taken_by)
            .field("taken_name", &self.taken_name.as_ref().map(|_| "<formule>"))
            .finish()
    }
}

/// Une phrase calculée **gardée**, mais qui commence comme une commande à complément (« nouveau mail » + objet, « recherche Google » + mots) :
/// dite avec un reste, la plus longue phrase l'emporte, donc celle de l'application masque la commande pour ces phrases-là. La règle de
/// reconnaissance ne change pas : la carte le signale seulement. `command` est l'identifiant de la commande masquée.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Shadowing {
    pub app: String,
    pub phrase: String,
    pub command: String,
}

impl std::fmt::Debug for Shadowing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shadowing").field("app", &self.app).field("phrase", &"<phrase>").field("command", &self.command).finish()
    }
}

/// Les phrases calculées de chaque application (dans l'ordre de `settings.voice_apps`), les doublons écartés et les phrases qui masquent
/// le début d'une commande à complément. `Debug` ne montre que les nombres.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Calculated {
    pub phrases: Vec<Vec<String>>,
    pub conflicts: Vec<Conflict>,
    pub shadowing: Vec<Shadowing>,
}

impl std::fmt::Debug for Calculated {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Calculated")
            .field("apps", &self.phrases.len())
            .field("phrases", &self.phrases.iter().map(Vec::len).sum::<usize>())
            .field("conflicts", &self.conflicts.len())
            .field("shadowing", &self.shadowing.len())
            .finish()
    }
}

/// Calcule les phrases : mots d'ouverture × noms, pour chaque application. Une phrase déjà prise est écartée et signalée : par une commande
/// du programme ou de la personne (phrases en vigueur), un signe dicté (« ouvrir la parenthèse »), une phrase **écrite** d'une application
/// (elles restent valables telles quelles et passent avant), ou une phrase calculée d'une application précédente.
pub fn calculated(settings: &AppSettings) -> Calculated {
    use crate::commands::{effective_phrases, other_defs, Lang};
    let leads = openers(settings);
    let mut taken: std::collections::BTreeMap<String, (String, Option<String>)> = std::collections::BTreeMap::new();
    // Les phrases (normalisées) des commandes à complément, avec leur identifiant : une phrase calculée qui en prolonge une les masque.
    let mut with_rest: Vec<(String, String)> = Vec::new();
    for def in other_defs(settings) {
        for lang in Lang::all() {
            for p in effective_phrases(&def, &settings.voice_commands, lang) {
                let n = normalize(&p);
                if def.argument != Argument::None && !n.is_empty() {
                    with_rest.push((n.clone(), def.id.clone()));
                }
                taken.entry(n).or_insert((def.id.clone(), None));
            }
        }
    }
    for sign in crate::packs::all().iter().flat_map(|l| l.signs.iter()) {
        taken.entry(normalize(sign.said)).or_insert(("signe".into(), Some(sign.said.to_string())));
    }
    for app in &settings.voice_apps {
        for p in &app.phrases {
            taken.entry(normalize(p)).or_insert((app.id.clone(), None));
        }
    }
    let mut out = Calculated::default();
    for app in &settings.voice_apps {
        let mut mine: Vec<String> = Vec::new();
        for lead in &leads {
            for name in names_of(app) {
                let phrase = format!("{lead} {name}").split_whitespace().collect::<Vec<_>>().join(" ");
                let n = normalize(&phrase);
                if n.is_empty() {
                    continue;
                }
                match taken.get(&n) {
                    Some((by, _)) if *by == app.id => {}
                    Some((by, named)) => {
                        out.conflicts.push(Conflict { app: app.id.clone(), phrase, taken_by: by.clone(), taken_name: named.clone() })
                    }
                    None => {
                        if let Some((_, id)) =
                            with_rest.iter().find(|(p, _)| n.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with(' ')))
                        {
                            out.shadowing.push(Shadowing { app: app.id.clone(), phrase: phrase.clone(), command: id.clone() });
                        }
                        taken.insert(n, (app.id.clone(), None));
                        mine.push(phrase);
                    }
                }
            }
        }
        out.phrases.push(mine);
    }
    out
}

/// Cet identifiant est-il celui d'une application ?
pub fn is_app(id: &str) -> bool {
    number(id).is_some()
}

/// Le numéro d'un identifiant d'application (`appli.12` → 12), au moins 1.
fn number(id: &str) -> Option<u32> {
    let digits = id.strip_prefix(PREFIX)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok().filter(|n| *n >= 1)
}

/// L'identifiant système de l'application `id`. `None` : application disparue des réglages.
pub fn app_id_of<'a>(id: &str, settings: &'a AppSettings) -> Option<&'a str> {
    settings.voice_apps.iter().find(|a| a.id == id).map(|a| a.app_id.as_str())
}

/// Les fiches de toutes les applications en vigueur (sous la touche seulement, sans complément : la phrase est toute la transcription).
pub fn defs(settings: &AppSettings) -> Vec<CommandDef> {
    let computed = calculated(settings);
    settings
        .voice_apps
        .iter()
        .zip(&computed.phrases)
        .map(|(a, calc)| {
            let all: Vec<String> = a.phrases.iter().chain(calc).cloned().collect();
            CommandDef::same_everywhere(a.id.clone(), Scope::UnderKey, Needs::Nothing, Argument::None, &all)
        })
        .collect()
}

/// Un identifiant d'application lu dans un fichier de réglages : non vide, au plus [`MAX_APP_ID`] caractères, sans caractère de contrôle.
/// Ce n'est qu'un contrôle de forme : ce qui se lance vient de la liste fraîche des applications installées, jamais de cette chaîne.
pub fn is_plausible_app_id(app_id: &str) -> bool {
    !app_id.is_empty() && app_id.chars().count() <= MAX_APP_ID && !app_id.chars().any(char::is_control) && app_id == app_id.trim()
}

/// Les noms à dire lus dans un fichier : espaces ramenés à un, vides, trop longs et doublons écartés, [`MAX_NAMES`] au plus.
fn clean_names(list: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in list {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let n = normalize(&name);
        if out.len() < MAX_NAMES && !n.is_empty() && name.chars().count() <= MAX_NAME && !out.iter().any(|o| normalize(o) == n) {
            out.push(name);
        }
    }
    out
}

impl VoiceApp {
    /// Le prochain identifiant libre.
    pub fn next_id(existing: &[VoiceApp]) -> String {
        let n = existing.iter().filter_map(|a| number(&a.id)).max().map_or(1, |m| m + 1);
        format!("{PREFIX}{n}")
    }

    /// Les applications lues dans un fichier de réglages écrit à la main : nom et identifiant d'application plausible exigés (une application
    /// sans phrase écrite se dit par les mots d'ouverture et son nom, voir [`calculated`]) ; identifiants `appli.<n>` uniques ; au plus [`MAX_APPS`]. Une application mal écrite est écartée seule. Une phrase vide, trop
    /// longue, déjà prise par une commande du programme ou par une application précédente est écartée (un mot seul est permis : la phrase
    /// doit être toute la transcription).
    pub fn cleaned(list: Vec<VoiceApp>) -> Vec<VoiceApp> {
        let taken = crate::commands::program_phrases();
        let mut seen_phrases: Vec<String> = Vec::new();
        let mut out: Vec<VoiceApp> = Vec::new();
        for mut app in list {
            if out.len() >= MAX_APPS {
                break;
            }
            app.name = app.name.split_whitespace().collect::<Vec<_>>().join(" ");
            app.names = clean_names(std::mem::take(&mut app.names));
            let mut mine: Vec<String> = Vec::new();
            app.phrases = app
                .phrases
                .into_iter()
                .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|p| {
                    let n = normalize(p);
                    let keep = !n.is_empty()
                        && p.chars().count() <= MAX_PHRASE
                        && !taken.contains(&n)
                        && !seen_phrases.contains(&n)
                        && !mine.contains(&n);
                    if keep {
                        mine.push(n);
                    }
                    keep
                })
                .take(MAX_PHRASES)
                .collect();
            if is_app(&app.id)
                && !app.name.is_empty()
                && app.name.chars().count() <= MAX_NAME
                && is_plausible_app_id(&app.app_id)
                && !out.iter().any(|o| o.id == app.id)
            {
                seen_phrases.extend(mine);
                out.push(app);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{recognize_for, route_under_key, validate_phrase, Context, Lang, PhraseError, Route};
    use crate::settings::DictationLanguage;

    fn app(id: &str, name: &str, app_id: &str, phrases: &[&str]) -> VoiceApp {
        VoiceApp {
            id: id.into(),
            name: name.into(),
            app_id: app_id.into(),
            phrases: phrases.iter().map(|p| (*p).to_string()).collect(),
            names: Vec::new(),
        }
    }

    fn with(list: Vec<VoiceApp>) -> AppSettings {
        AppSettings { voice_apps: VoiceApp::cleaned(list), language: DictationLanguage::MULTI, ..AppSettings::default() }
    }

    /// Une application se lit comme une commande sous la touche seulement ; la phrase est toute la transcription ; un mot seul est permis.
    #[test]
    fn commands_541_an_app_phrase_is_a_command_under_the_key_only() {
        let settings = with(vec![
            app("appli.1", "Safari", "com.apple.Safari", &["ouvre le navigateur", "navigateur"]),
            app("appli.2", "Notes", "com.apple.Notes", &["ouvre mes notes"]),
        ]);
        for (spoken, id) in [
            ("ouvre le navigateur", "appli.1"),
            ("Ouvre le navigateur.", "appli.1"),
            ("Navigateur", "appli.1"),
            ("ouvre mes notes", "appli.2"),
        ] {
            let found = recognize_for(spoken, &settings, Context::UnderKey).unwrap_or_else(|| panic!("{spoken}"));
            assert_eq!(found.id, id, "{spoken}");
            assert_eq!((found.needs, found.argument), (Needs::Nothing, None), "{spoken}");
        }
        // La phrase doit être toute la transcription.
        assert!(recognize_for("ouvre le navigateur web", &settings, Context::UnderKey).is_none());
        assert!(recognize_for("je dis navigateur", &settings, Context::UnderKey).is_none());
        // Sans la touche : jamais (non-régression : c'est du texte).
        assert!(settings.voice_commands_enabled);
        for spoken in ["ouvre le navigateur", "navigateur", "ouvre mes notes"] {
            assert!(recognize_for(spoken, &settings, Context::NoKey).is_none(), "{spoken}");
        }
        assert!(matches!(route_under_key("navigateur", &settings), Route::Command(c) if c.id == "appli.1"));
        assert_eq!(app_id_of("appli.2", &settings), Some("com.apple.Notes"));
        assert_eq!(app_id_of("appli.9", &settings), None);
    }

    /// Une application mal écrite est écartée seule ; les phrases prises, doublons et excès aussi ; `Debug` ne montre rien.
    #[test]
    fn commands_542_apps_are_cleaned_when_the_settings_are_read() {
        let kept = VoiceApp::cleaned(vec![
            app("appli.1", "  Safari  ", "com.apple.Safari", &["  ouvre   le navigateur ", "OUVRE LE NAVIGATEUR", ""]),
            app("appli.1", "Doublon", "com.x", &["autre phrase"]),
            app("perso.1", "Mauvais préfixe", "com.x", &["phrase un"]),
            app("appli.0", "Zéro", "com.x", &["phrase zéro"]),
            app("appli.2", "", "com.x", &["sans nom"]),
            app("appli.3", "Sans identifiant", "", &["sans identifiant"]),
            app("appli.4", "Identifiant à contrôle", "com.x\n-a calc", &["identifiant piégé"]),
            app("appli.5", "Sans phrase", "com.x", &[]),
            app("appli.6", "Phrase du programme", "com.x", &["mettre en gras", "nouvelle recherche google", "nouveau mail"]),
            app("appli.7", "Phrase déjà prise", "com.x", &["ouvre le navigateur"]),
            app("appli.8", "n".repeat(MAX_NAME + 1).as_str(), "com.x", &["nom trop long"]),
            app("appli.9", "Bonne", "com.bonne", &["ouvre bonne"]),
        ]);
        let ids: Vec<&str> = kept.iter().map(|a| a.id.as_str()).collect();
        // Depuis C11 (tâche 2), une application sans phrase écrite reste (elle se dit par ses mots d'ouverture et son nom) : seules les
        // phrases prises sont écartées, jamais l'application.
        assert_eq!(ids, ["appli.1", "appli.5", "appli.6", "appli.7", "appli.9"]);
        assert_eq!(kept[0].name, "Safari");
        assert_eq!(kept[0].phrases, ["ouvre le navigateur"]);
        assert!(kept[1].phrases.is_empty(), "sans phrase écrite");
        assert!(kept[2].phrases.is_empty(), "les phrases du programme ne sont pas reprises");
        assert!(kept[3].phrases.is_empty(), "une phrase déjà prise n'est pas reprise");
        let many: Vec<VoiceApp> = (1..=40).map(|n| app(&format!("appli.{n}"), "A", "com.a", &[&format!("phrase numéro {n}")])).collect();
        assert_eq!(VoiceApp::cleaned(many).len(), MAX_APPS);
        let shown = format!("{:?}", app("appli.1", "SECRET-NOM", "SECRET-ID", &["SECRET-PHRASE"]));
        assert!(!shown.contains("SECRET"), "{shown}");
    }

    /// Identifiants : seulement `appli.<n>`, n ≥ 1 ; le prochain est libre.
    #[test]
    fn commands_543_ids_and_next_id() {
        assert!(is_app("appli.1") && is_app("appli.42"));
        for no in ["appli.", "appli.0", "appli.-1", "appli.1a", "appli.nouveau", "extrait.1", "recherche.1", "appli", ""] {
            assert!(!is_app(no), "{no}");
        }
        let list = vec![app("appli.1", "A", "a", &["a b"]), app("appli.4", "B", "b", &["c d"])];
        assert_eq!(VoiceApp::next_id(&list), "appli.5");
        assert_eq!(VoiceApp::next_id(&[]), "appli.1");
    }

    /// Une phrase d'application ne peut pas être celle d'une autre commande : `validate_phrase` la refuse ; une application pas encore créée
    /// (`appli.nouveau`) se contrôle comme les autres, un mot seul permis.
    #[test]
    fn commands_544_a_phrase_belongs_to_one_command_only() {
        let settings = with(vec![app("appli.1", "Safari", "com.apple.Safari", &["ouvre le navigateur"])]);
        let defs = crate::commands::all_defs(&settings);
        let none = crate::commands::VoicePhrases::default();
        assert_eq!(validate_phrase("ouvre le navigateur", NEW, Lang::FR, &defs, &none), Err(PhraseError::Taken("appli.1".into())));
        assert_eq!(validate_phrase("nouveau mail", NEW, Lang::FR, &defs, &none), Err(PhraseError::Taken(crate::mail::ID.into())));
        assert_eq!(validate_phrase("mettre en gras", NEW, Lang::FR, &defs, &none), Err(PhraseError::Taken("format.gras".into())));
        assert!(validate_phrase("navigateur", NEW, Lang::FR, &defs, &none).is_ok());
        assert!(validate_phrase("ouvre le navigateur", "appli.1", Lang::FR, &defs, &none).is_ok(), "sa propre phrase");
        assert_eq!(validate_phrase("x", "appli.9", Lang::FR, &defs, &none), Err(PhraseError::UnknownCommand));
    }

    fn named(id: &str, name: &str, names: &[&str], phrases: &[&str]) -> VoiceApp {
        VoiceApp { names: names.iter().map(|n| (*n).to_string()).collect(), ..app(id, name, "com.x", phrases) }
    }

    /// C11 tâche 2 : les phrases sont **calculées** (mots d'ouverture × noms), jamais copiées dans les réglages ; elles se reconnaissent sous la
    /// touche seulement et ne lancent que l'application dont elles viennent.
    #[test]
    fn commands_546_phrases_are_computed_from_the_openers_and_the_names() {
        let settings =
            with(vec![named("appli.1", "Safari", &[], &[]), named("appli.2", "Notes", &["Notes", "le bloc-notes"], &["lance mon carnet"])]);
        assert!(settings.voice_apps[0].phrases.is_empty(), "rien n'est copié dans les réglages");
        for (spoken, id) in [
            ("ouvre Safari", "appli.1"),
            ("Ouvrez Safari.", "appli.1"),
            ("lancer safari", "appli.1"),
            ("chargez Safari", "appli.1"),
            ("ouvre notes", "appli.2"),
            ("lance le bloc-notes", "appli.2"),
            ("lance mon carnet", "appli.2"),
            ("open Safari", "appli.1"),
            ("abre Safari", "appli.1"),
        ] {
            let found = recognize_for(spoken, &settings, Context::UnderKey).unwrap_or_else(|| panic!("{spoken}"));
            assert_eq!(found.id, id, "{spoken}");
        }
        // Sans la touche, jamais ; un nom qui n'est pas dit, jamais ; une application inconnue ne se lance pas.
        assert!(recognize_for("ouvre Safari", &settings, Context::NoKey).is_none());
        assert!(recognize_for("ouvre Chrome", &settings, Context::UnderKey).is_none());
        assert!(recognize_for("ouvre Safari maintenant", &settings, Context::UnderKey).is_none());
        // Dès qu'un nom est donné, le nom de l'application n'est plus dit tel quel (la liste est celle de la personne).
        assert!(recognize_for("ouvre le bloc-notes", &settings, Context::UnderKey).is_some());
    }

    /// La liste commune se modifie : elle vaut aussitôt pour toutes les applications ; vide, seules les phrases écrites restent.
    #[test]
    fn commands_547_changing_the_openers_changes_every_app_at_once() {
        let mut settings = with(vec![named("appli.1", "Safari", &[], &["ouvre le navigateur"]), named("appli.2", "Notes", &[], &[])]);
        assert_eq!(default_openers().len(), 9 + 5 + 9);
        assert!(default_openers().starts_with(&["ouvre".to_string(), "ouvrir".to_string()]));
        settings.voice_app_openers =
            Some(clean_openers(vec!["  démarre ".into(), "DÉMARRE".into(), "".into(), "x".repeat(MAX_OPENER + 1)]));
        assert_eq!(openers(&settings), ["démarre"]);
        for (spoken, id) in [("démarre Safari", "appli.1"), ("démarre Notes", "appli.2")] {
            assert_eq!(recognize_for(spoken, &settings, Context::UnderKey).unwrap().id, id);
        }
        assert!(recognize_for("ouvre Safari", &settings, Context::UnderKey).is_none(), "les défauts ne comptent plus");
        assert!(recognize_for("ouvre le navigateur", &settings, Context::UnderKey).is_some(), "la phrase écrite reste valable");
        settings.voice_app_openers = Some(Openers(Vec::new()));
        assert!(recognize_for("démarre Safari", &settings, Context::UnderKey).is_none());
        assert!(recognize_for("ouvre le navigateur", &settings, Context::UnderKey).is_some());
        // Lu depuis un fichier : nettoyé ; absent ou illisible : les défauts.
        let read = |json: serde_json::Value| AppSettings::from_value(&json).unwrap().voice_app_openers;
        assert_eq!(read(serde_json::json!({"voiceAppOpeners": [" lance  ", "lance", 3]})), Some(Openers(vec!["lance".into()])));
        assert_eq!(read(serde_json::json!({})), None);
        assert_eq!(read(serde_json::json!({"voiceAppOpeners": "ouvre"})), None);
        assert_eq!(read(serde_json::json!({"voiceAppOpeners": null})), None);
        let shown = format!("{:?}", Some(Openers(vec!["SECRET-MOT".into()])));
        assert!(!shown.contains("SECRET"), "{shown}");
    }

    /// Une phrase calculée déjà prise est écartée et signalée avec ce qui la détient : une autre application (écrite ou calculée), une
    /// commande intégrée, un signe dicté. Les phrases écrites passent avant.
    #[test]
    fn commands_548_a_computed_phrase_that_is_taken_is_dropped_and_names_its_owner() {
        let settings = with(vec![
            named("appli.1", "Safari", &[], &["ouvre Safari web"]),
            // Même nom : toutes ses phrases calculées appartiennent déjà à l'application 1.
            named("appli.2", "safari", &[], &[]),
            // Une phrase écrite de l'application 3 est celle que l'application 4 calculerait : l'écrite l'emporte.
            named("appli.3", "Autre", &[], &["ouvre le traitement de texte"]),
            named("appli.4", "le traitement de texte", &[], &[]),
            // Une commande intégrée (« mettre en gras ») et un signe dicté (« ouvrir la parenthèse »).
            named("appli.5", "Pièges", &["en gras", "la parenthèse", "un nom sûr"], &[]),
        ]);
        let calc = calculated(&settings);
        assert_eq!(calc.phrases.len(), 5);
        assert!(calc.phrases[0].contains(&"ouvre Safari".to_string()) && !calc.phrases[0].contains(&"ouvre Safari web".to_string()));
        assert!(calc.phrases[1].is_empty(), "{:?}", calc.phrases[1]);
        assert!(calc.conflicts.iter().any(|c| c.app == "appli.2" && c.taken_by == "appli.1"), "{:?}", calc.conflicts);
        assert!(calc.phrases[3].is_empty() || !calc.phrases[3].contains(&"ouvre le traitement de texte".to_string()));
        assert!(calc.conflicts.iter().any(|c| c.app == "appli.4" && c.phrase == "ouvre le traitement de texte" && c.taken_by == "appli.3"));
        let sign = calc.conflicts.iter().find(|c| c.app == "appli.5" && c.taken_by == "signe").expect("le signe dicté est signalé");
        assert!(sign.phrase.ends_with("la parenthèse") && sign.taken_name.is_some(), "{sign:?}");
        // Une commande intégrée : avec le mot d'ouverture « nouveau », une application « mail » calculerait « nouveau mail ».
        let mut with_mail = with(vec![named("appli.1", "mail", &[], &[])]);
        with_mail.voice_app_openers = Some(Openers(vec!["nouveau".into()]));
        let calc_mail = calculated(&with_mail);
        assert!(calc_mail.phrases[0].is_empty());
        assert_eq!(calc_mail.conflicts.len(), 1);
        assert_eq!((calc_mail.conflicts[0].taken_by.as_str(), calc_mail.conflicts[0].app.as_str()), (crate::mail::ID, "appli.1"));
        assert_eq!(recognize_for("nouveau mail", &with_mail, Context::UnderKey).unwrap().id, crate::mail::ID);
        assert!(calc.phrases[4].contains(&"ouvre un nom sûr".to_string()), "une phrase libre reste");
        // La phrase écrite d'une application n'est jamais perdue, et la reconnaissance suit : « ouvre Safari web » est à l'application 1.
        assert_eq!(recognize_for("ouvre Safari web", &settings, Context::UnderKey).unwrap().id, "appli.1");
        assert_eq!(recognize_for("ouvre le traitement de texte", &settings, Context::UnderKey).unwrap().id, "appli.3");
        // Le contrôle d'une phrase écrite voit aussi les phrases calculées (autre application) : refusée avec son identifiant.
        let defs = crate::commands::all_defs(&settings);
        let none = crate::commands::VoicePhrases::default();
        assert_eq!(validate_phrase("ouvre Safari web", NEW, Lang::FR, &defs, &none), Err(PhraseError::Taken("appli.1".into())));
        assert_eq!(validate_phrase("lance Safari", NEW, Lang::FR, &defs, &none), Err(PhraseError::Taken("appli.1".into())), "calculée");
        assert!(validate_phrase("lance Safari", "appli.1", Lang::FR, &defs, &none).is_ok());
    }

    /// Un ancien fichier (sans noms ni mots d'ouverture) se lit sans perte : ses phrases restent, rien n'est copié, et les phrases qu'il
    /// gagne (« ouvre <nom> ») ne font jamais doublon.
    #[test]
    fn commands_549_an_old_file_reads_without_loss_and_gains_no_duplicate() {
        let old = serde_json::json!({"voiceApps": [
            {"id": "appli.1", "name": "Safari", "appId": "com.apple.Safari", "phrases": ["ouvre le navigateur", "navigateur"]},
            {"id": "appli.2", "name": "Safari", "appId": "com.autre.Safari", "phrases": ["ouvre safari"]},
        ]});
        let settings = AppSettings::from_value(&old).unwrap();
        assert_eq!(settings.voice_apps.len(), 2);
        assert_eq!(settings.voice_apps[0].phrases, ["ouvre le navigateur", "navigateur"]);
        assert!(settings.voice_apps[0].names.is_empty() && settings.voice_app_openers.is_none());
        // La phrase écrite « ouvre safari » de l'application 2 passe avant la phrase calculée de l'application 1.
        assert_eq!(recognize_for("ouvre safari", &settings, Context::UnderKey).unwrap().id, "appli.2");
        let defs = crate::commands::all_defs(&settings);
        let mut seen = std::collections::BTreeSet::new();
        for def in defs.iter().filter(|d| is_app(&d.id)) {
            for p in def.phrases_in(Lang::FR) {
                assert!(seen.insert(normalize(p)), "phrase en double : {p}");
            }
        }
        // Réécrit puis relu : identique (les noms restent, les phrases calculées ne sont jamais rangées).
        let rewritten = serde_json::to_value(&settings).unwrap();
        assert_eq!(rewritten["voiceApps"][0]["phrases"], serde_json::json!(["ouvre le navigateur", "navigateur"]));
        assert_eq!(AppSettings::from_value(&rewritten).unwrap().voice_apps, settings.voice_apps);
        let shown = format!("{:?}", named("appli.1", "SECRET-NOM", &["SECRET-ORTHO"], &["SECRET-PHRASE"]));
        assert!(!shown.contains("SECRET"), "{shown}");
    }

    /// Les mots d'ouverture sont, comme `voiceApps`, un champ **d'ordinateur** : jamais exportés, jamais repris d'un autre système.
    #[test]
    fn commands_550_the_openers_belong_to_the_computer_too() {
        use crate::settings::{owner_of, Owner};
        assert_eq!(owner_of("voiceAppOpeners"), Some(Owner::Computer));
        assert!(crate::backup::COMPUTER_FIELDS.contains(&"voiceAppOpeners"));
        let settings = AppSettings { voice_app_openers: Some(Openers(vec!["ouvre".into()])), ..AppSettings::default() };
        let (computer, user) = settings.split();
        assert!(computer.contains_key("voiceAppOpeners") && !user.contains_key("voiceAppOpeners"));
        let backup = serde_json::json!({"voiceAppOpeners": ["autre"], "language": "fr"});
        let current = serde_json::json!({"voiceAppOpeners": ["ouvre"]});
        let restored = crate::backup::restored_settings(&backup, Some(&current), false);
        assert_eq!(restored["voiceAppOpeners"], serde_json::json!(["ouvre"]));
    }

    /// `voiceApps` est un champ **d'ordinateur** : rangé côté ordinateur, jamais dans le fichier de l'utilisateur, ni dans ce qu'une
    /// sauvegarde d'un autre système restaure.
    #[test]
    fn commands_545_voice_apps_belong_to_the_computer_and_never_travel() {
        use crate::settings::{owner_of, Owner};
        assert_eq!(owner_of("voiceApps"), Some(Owner::Computer));
        assert!(crate::backup::COMPUTER_FIELDS.contains(&"voiceApps"));
        let settings = with(vec![app("appli.1", "Safari", "com.apple.Safari", &["ouvre le navigateur"])]);
        let (computer, user) = settings.split();
        assert!(computer.contains_key("voiceApps") && !user.contains_key("voiceApps"));
        // Relu depuis un fichier d'ordinateur, il est contrôlé comme les autres.
        let reread = AppSettings::from_value(&serde_json::Value::Object(computer)).unwrap();
        assert_eq!(reread.voice_apps.len(), 1);
        // Une sauvegarde d'un autre système ne remplace pas les applications de cet ordinateur.
        let backup =
            serde_json::json!({"voiceApps": [{"id": "appli.1", "name": "X", "appId": "x.y", "phrases": ["a b"]}], "language": "fr"});
        let current = serde_json::json!({"voiceApps": []});
        let restored = crate::backup::restored_settings(&backup, Some(&current), false);
        assert_eq!(restored["voiceApps"], serde_json::json!([]));
        assert_eq!(restored["language"], "fr");
    }

    /// C13 tâche 4 (M9) : une liste d'ouverture dont aucun mot n'est valable reprend les mots proposés ; une liste vidée exprès reste vide.
    #[test]
    fn commands_551_an_all_invalid_openers_list_falls_back_but_an_emptied_one_stays_empty() {
        let read = |list: serde_json::Value| AppSettings::from_value(&serde_json::json!({"voiceAppOpeners": list})).unwrap();
        assert_eq!(read(serde_json::json!([])).voice_app_openers, Some(Openers(vec![])), "vidée exprès : reste vide");
        assert!(openers(&read(serde_json::json!([]))).is_empty());
        let too_long = "x".repeat(MAX_OPENER + 1);
        for invalid in [serde_json::json!(["", "   "]), serde_json::json!([too_long]), serde_json::json!([1, 2])] {
            let settings = read(invalid);
            assert_eq!(settings.voice_app_openers, None);
            assert_eq!(openers(&settings), default_openers());
        }
        assert_eq!(read(serde_json::json!(["", "ouvre"])).voice_app_openers, Some(Openers(vec!["ouvre".into()])));
    }

    /// C13 tâche 4 (M7) : une phrase calculée qui commence comme une commande à complément est signalée ; la reconnaissance ne change pas.
    #[test]
    fn commands_552_a_computed_phrase_that_starts_like_a_command_with_a_rest_is_flagged() {
        let mut settings = with(vec![app("appli.1", "mail réunion", "x.y", &[])]);
        settings.voice_app_openers = Some(Openers(vec!["nouveau".into(), "ouvre".into()]));
        let computed = calculated(&settings);
        assert_eq!(computed.phrases[0], vec!["nouveau mail réunion".to_string(), "ouvre mail réunion".to_string()]);
        assert_eq!(computed.shadowing.len(), 1);
        assert_eq!(
            (computed.shadowing[0].phrase.as_str(), computed.shadowing[0].command.as_str()),
            ("nouveau mail réunion", "mail.nouveau")
        );
        // La règle ne change pas : la phrase de l'application, plus longue, l'emporte.
        let found = recognize_for("nouveau mail réunion", &settings, Context::UnderKey).unwrap();
        assert_eq!(found.id, "appli.1");
        // Les mots d'ouverture par défaut ne signalent rien.
        let plain = with(vec![app("appli.1", "Safari", "x.y", &[])]);
        assert!(calculated(&plain).shadowing.is_empty());
    }

    /// C13 tâche 4 (M10) : `Debug` de `Conflict`, `Shadowing` et `Calculated` ne montre ni phrase ni formule.
    #[test]
    fn commands_553_debug_of_the_conflicts_hides_the_phrases() {
        let conflict = Conflict {
            app: "appli.1".into(),
            phrase: "ouvre secretmot".into(),
            taken_by: "signe".into(),
            taken_name: Some("formulesecrete".into()),
        };
        let shadow = Shadowing { app: "appli.1".into(), phrase: "nouveau mail secretmot".into(), command: "mail.nouveau".into() };
        let calc = Calculated {
            phrases: vec![vec!["ouvre secretmot".into()]],
            conflicts: vec![conflict.clone()],
            shadowing: vec![shadow.clone()],
        };
        let shown = format!("{conflict:?} {shadow:?} {calc:?}");
        assert!(!shown.contains("secretmot") && !shown.contains("formulesecrete"), "{shown}");
        assert!(shown.contains("appli.1") && shown.contains("mail.nouveau"));
    }
}
