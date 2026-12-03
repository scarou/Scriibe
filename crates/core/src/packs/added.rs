//! Les packs **ajoutés** : des dossiers `<dossier de données>/langues/<code>/` posés par la personne, lus au lancement sans recompiler (D4 du
//! cadrage). Un pack ajouté n'apporte que du texte et des motifs : il ne lit rien hors de son dossier (liens symboliques refusés, six
//! noms de fichiers connus, 8 Mo au plus chacun) et n'exécute rien.
//!
//! Il ne remplace **jamais** un pack livré (D5) : un code nouveau devient une langue ; un dossier qui porte le code d'un pack livré (`fr`, `en`,
//! `es`) ne fait que **compléter** les clés d'`interface.json` absentes du pack livré, tout le reste est ignoré. Un pack invalide est écarté
//! entier, avec sa raison ; le rapport de chacun ([`Report`]) sert au registre, à la carte « Langues » des Réglages et à `scriibe langue
//! verifier <dossier>`.

use super::{embedded_text, is_language_code, is_shipped, read_with, Language};
use crate::spoken_signs::Sign;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Les seuls fichiers qu'un pack ajouté peut apporter ; tout autre fichier du dossier est ignoré (et signalé).
pub const PACK_FILES: [&str; 6] = ["langue.json", "interface.json", "aide.md", "dictee.json", "consignes.json", "cas.json"];

/// Taille maximale d'un fichier de pack : un pack est du texte, pas des données.
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;

static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Dit où poser les packs ajoutés (`<dossier de données>/langues`). À appeler **avant** la première lecture du registre (au début de `main`) ;
/// `false` si le registre est déjà lu ou si le dossier est déjà dit : sans effet. Sans appel, il n'y a que les packs livrés.
pub fn set_added_folder(folder: PathBuf) -> bool {
    FOLDER.set(folder).is_ok()
}

pub fn added_folder() -> Option<&'static Path> {
    FOLDER.get().map(PathBuf::as_path)
}

/// Les fichiers d'un dossier de pack, lus en mémoire.
#[derive(Debug, Default, Clone)]
pub struct Folder {
    pub files: BTreeMap<String, String>,
    /// Les fichiers du dossier qui ne sont pas des fichiers de pack (jamais lus).
    pub ignored: Vec<String>,
}

/// Lit un dossier de pack : les six fichiers connus, en texte UTF-8 (un éventuel BOM est retiré). Ne suit aucun lien symbolique.
pub fn read_folder(dir: &Path) -> Result<Folder, String> {
    let meta = std::fs::symlink_metadata(dir).map_err(|e| format!("dossier illisible ({e})"))?;
    if meta.file_type().is_symlink() {
        return Err("le dossier est un lien symbolique : un pack ne peut pas pointer hors de son dossier".into());
    }
    if !meta.is_dir() {
        return Err("ce n'est pas un dossier".into());
    }
    let mut folder = Folder::default();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("dossier illisible ({e})"))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if !PACK_FILES.contains(&name.as_str()) {
            folder.ignored.push(name);
            continue;
        }
        let meta = std::fs::symlink_metadata(entry.path()).map_err(|e| format!("{name} illisible ({e})"))?;
        if meta.file_type().is_symlink() {
            return Err(format!("{name} est un lien symbolique : un pack ne peut pas lire hors de son dossier"));
        }
        if !meta.is_file() {
            return Err(format!("{name} n'est pas un fichier"));
        }
        if meta.len() > MAX_FILE_BYTES {
            return Err(format!("{name} est trop gros ({} Mo au plus)", MAX_FILE_BYTES / (1024 * 1024)));
        }
        let bytes = std::fs::read(entry.path()).map_err(|e| format!("{name} illisible ({e})"))?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{name} n'est pas du texte UTF-8"))?;
        folder.files.insert(name, text.trim_start_matches('\u{feff}').to_string());
    }
    folder.ignored.sort();
    Ok(folder)
}

/// La part de l'interface traduite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Coverage {
    pub translated: usize,
    pub total: usize,
}

impl Coverage {
    pub fn percent(self) -> usize {
        (self.translated * 100).checked_div(self.total).unwrap_or(100)
    }
}

/// Ce qu'on peut dire d'un pack : ce qui va, ce qui manque sans bloquer, ce qui bloque (le pack est alors écarté entier).
#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    pub code: String,
    pub ok: Vec<String>,
    pub missing: Vec<String>,
    pub blocking: Vec<String>,
    pub coverage: Option<Coverage>,
}

impl Report {
    pub fn accepted(&self) -> bool {
        self.blocking.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AddedKind {
    /// Un code nouveau : une langue de plus.
    New,
    /// Le code d'un pack livré : seules les clés d'interface absentes le complètent.
    Completes,
}

/// Un dossier posé par la personne, tel que le lancement l'a trouvé.
#[derive(Debug, Clone, Serialize)]
pub struct AddedPack {
    pub code: String,
    pub kind: AddedKind,
    pub report: Report,
}

/// Les packs ajoutés trouvés au lancement, par code (acceptés, complétant un pack livré, ou écartés avec leur raison).
pub fn added() -> &'static [AddedPack] {
    &super::registry().added
}

/// `interface.json` posé dans le dossier d'un code livré : les clés qu'il apporte en plus (le pack livré garde les siennes).
pub fn interface_completion(code: &str) -> Option<&'static str> {
    super::registry().completions.get(code).map(String::as_str)
}

/// Vérifie le dossier d'un pack, comme le lancement le ferait (c'est la même fonction) : `scriibe langue verifier <dossier>`. Le nom du
/// dossier est le code de la langue.
pub fn check_folder(dir: &Path) -> Report {
    let code =
        std::fs::canonicalize(dir).ok().as_deref().unwrap_or(dir).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = read_folder(dir);
    let others: Vec<&Language> = super::all().iter().filter(|l| l.code != code).collect();
    check(&code, &folder, &others).0
}

/// La même vérification sur des fichiers déjà lus (cas de `fixtures/langues.json`) : le rapport et, si le pack est accepté comme langue,
/// le code de la langue dont il prend la consigne de mise au propre (la sienne, ou le français sans `consignes.json`).
pub fn check_files(code: &str, files: &BTreeMap<String, String>) -> (Report, Option<&'static str>) {
    let others: Vec<&Language> = super::all().iter().filter(|l| l.code != code).collect();
    let (report, language) = check(code, &Ok(Folder { files: files.clone(), ignored: Vec::new() }), &others);
    (report, language.map(|l| if l.prompts.is_some() { l.code } else { super::default_language().code }))
}

/// Les dossiers du dossier des langues : nom → fichiers lus (ou raison de ne pas les lire). Les fichiers isolés et les dossiers cachés sont
/// laissés de côté sans rien dire.
fn scan(root: &Path) -> BTreeMap<String, Result<Folder, String>> {
    let mut out = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(root) else { return out };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(entry.path()) else { continue };
        if meta.file_type().is_symlink() {
            out.insert(name, Err("lien symbolique : un pack ne peut pas pointer hors de son dossier".into()));
        } else if meta.is_dir() {
            let folder = if is_language_code(&name) { read_folder(&entry.path()) } else { Ok(Folder::default()) };
            out.insert(name, folder);
        }
    }
    out
}

/// Ajoute au registre les packs du dossier des langues : les nouveaux codes valides entrent dans `languages` (après les livrés, par code) ;
/// les autres sont écartés (`rejected`, sauf un code livré : il ne perd jamais son pack). Rend le rapport de chacun, les fichiers des packs
/// acceptés et les `interface.json` qui complètent un pack livré.
pub(super) fn load_added(
    languages: &mut Vec<Language>,
    rejected: &mut BTreeMap<String, String>,
) -> (Vec<AddedPack>, BTreeMap<String, String>, BTreeMap<String, String>) {
    load_from(added_folder(), languages, rejected)
}

fn load_from(
    root: Option<&Path>,
    languages: &mut Vec<Language>,
    rejected: &mut BTreeMap<String, String>,
) -> (Vec<AddedPack>, BTreeMap<String, String>, BTreeMap<String, String>) {
    let (mut added, mut files, mut completions) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    for (code, folder) in root.map(scan).unwrap_or_default() {
        let shipped = is_language_code(&code) && is_shipped(&code);
        let (report, language) = {
            let others: Vec<&Language> = languages.iter().collect();
            check(&code, &folder, &others)
        };
        let kind = if shipped { AddedKind::Completes } else { AddedKind::New };
        if report.accepted() {
            if shipped {
                if let Some(raw) = folder.as_ref().ok().and_then(|f| f.files.get("interface.json")) {
                    completions.insert(code.clone(), raw.clone());
                }
            } else if let (Some(language), Ok(folder)) = (language, &folder) {
                languages.push(language);
                for (name, text) in &folder.files {
                    files.insert(format!("{code}/{name}"), text.clone());
                }
            }
        } else if !shipped {
            rejected.insert(code.clone(), report.blocking.join(" ; "));
        }
        added.push(AddedPack { code, kind, report });
    }
    (added, files, completions)
}

/// Les clés de `interface.json` du français vers l'anglais : la référence de la couverture (les 1 4xx textes de la page et de Rust).
fn reference_keys() -> BTreeSet<String> {
    embedded_text("en/interface.json")
        .and_then(|raw| serde_json::from_str::<Map<String, Value>>(&raw).ok())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

/// La part de l'interface que ce pack traduit (les textes non vides parmi ceux de l'anglais, la référence).
pub fn coverage(translations: &BTreeMap<String, String>) -> Coverage {
    let reference = reference_keys();
    Coverage {
        translated: reference.iter().filter(|k| translations.get(*k).is_some_and(|v| !v.trim().is_empty())).count(),
        total: reference.len(),
    }
}

/// Les noms entre accolades d'un texte (`{count}`).
fn placeholders(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) if !after[..end].is_empty() && after[..end].chars().all(|c| c.is_alphanumeric() || c == '_') => {
                found.insert(after[..end].to_string());
                rest = &after[end + 1..];
            }
            _ => rest = after,
        }
    }
    found
}

/// `interface.json` lu : la traduction de chaque texte, ou pourquoi il est refusé.
fn read_interface(raw: &str) -> Result<BTreeMap<String, String>, String> {
    let value: Value = serde_json::from_str(raw).map_err(|e| format!("interface.json illisible ({e})"))?;
    let map = value.as_object().ok_or("interface.json : un objet « texte français » → traduction est attendu")?;
    let mut out = BTreeMap::new();
    for (french, translation) in map {
        let translation =
            translation.as_str().ok_or_else(|| format!("interface.json : la traduction de « {french} » n'est pas un texte"))?;
        out.insert(french.clone(), translation.to_string());
    }
    Ok(out)
}

/// La phrase sans accents, en minuscules, espaces simples : « Entre guillemets » = « entre  guillemets ».
fn norm(text: &str) -> String {
    crate::text::fold_accents(text).split_whitespace().collect::<Vec<_>>().join(" ")
}

fn limited(mut list: Vec<String>, what: &str) -> Vec<String> {
    const MAX: usize = 5;
    if list.len() > MAX {
        let more = list.len() - MAX;
        list.truncate(MAX);
        list.push(format!("… et {more} autre(s) {what}"));
    }
    list
}

/// Doublons dans le pack : (ce qui bloque, ce qui est seulement redondant).
fn duplicates(language: &Language) -> (Vec<String>, Vec<String>) {
    let (mut blocking, mut notes) = (Vec::new(), Vec::new());
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for (id, phrases) in &language.commands {
        for phrase in phrases {
            let key = norm(phrase);
            match seen.get(&key) {
                _ if key.is_empty() => {}
                Some(other) if other != id => {
                    blocking.push(format!("la phrase « {phrase} » est donnée à deux commandes ({other} et {id})"))
                }
                Some(_) => notes.push(format!("la phrase « {phrase} » est écrite deux fois pour {id}")),
                None => {
                    seen.insert(key, id);
                }
            }
        }
    }
    let mut written: BTreeMap<String, &Sign> = BTreeMap::new();
    for sign in &language.signs {
        match written.get(&norm(sign.said)) {
            Some(first) if first.written != sign.written => {
                blocking
                    .push(format!("le signe « {} » est écrit de deux façons (« {} » et « {} »)", sign.said, first.written, sign.written));
            }
            Some(_) => {}
            None => {
                written.insert(norm(sign.said), sign);
            }
        }
    }
    (limited(blocking, "doublon(s)"), limited(notes, "doublon(s)"))
}

/// Collisions avec les langues de `multi` : en `multi`, toutes sont actives à la fois, une même phrase qui ferait deux choses est refusée.
fn collisions(language: &Language, others: &[&Language]) -> Vec<String> {
    if !language.multi {
        return Vec::new();
    }
    let mut found = Vec::new();
    for other in others.iter().filter(|o| o.multi) {
        for mine in &language.signs {
            if let Some(theirs) = other.signs.iter().find(|t| norm(t.said) == norm(mine.said) && t.written != mine.written) {
                found.push(format!(
                    "le signe « {} » s'écrit « {} » ici et « {} » en {} (les deux sont actifs en « Plusieurs langues »)",
                    mine.said, mine.written, theirs.written, other.code
                ));
            }
        }
        for (id, phrases) in &language.commands {
            for phrase in phrases {
                let key = norm(phrase);
                if let Some((theirs, _)) = other.commands.iter().find(|(tid, ps)| *tid != id && ps.iter().any(|p| norm(p) == key)) {
                    found.push(format!(
                        "la phrase « {phrase} » (commande {id}) est déjà donnée à la commande {theirs} en {} (les deux sont actives en « Plusieurs langues »)",
                        other.code
                    ));
                }
            }
        }
    }
    limited(found, "collision(s)")
}

/// La vérification d'un pack : `others` = les langues déjà valides (livrées, puis ajoutées avant lui). Rend le rapport et, pour un code
/// nouveau sans rien qui bloque, la langue lue.
fn check(code: &str, folder: &Result<Folder, String>, others: &[&Language]) -> (Report, Option<Language>) {
    let mut r = Report { code: code.to_string(), ..Report::default() };
    if !is_language_code(code) {
        r.blocking.push(format!(
            "le nom du dossier « {code} » n'est pas un code de langue (2 ou 3 lettres minuscules : « it », « pt », « fil »)"
        ));
        return (r, None);
    }
    r.ok.push(format!("code de langue « {code} »"));
    let folder = match folder {
        Ok(folder) => folder,
        Err(why) => {
            r.blocking.push(why.clone());
            return (r, None);
        }
    };
    for name in &folder.ignored {
        r.missing.push(format!("« {name} » ignoré : ce n'est pas un fichier de pack ({})", PACK_FILES.join(", ")));
    }
    if is_shipped(code) {
        return (check_completion(r, folder), None);
    }

    // Identité : langue.json (lu avec les paramètres de la dictée), nom et nom en français (la liste des langues de la page les montre).
    let get = |name: &str| folder.files.get(name).cloned();
    let language = match read_with(code, &get) {
        Ok(language) => Some(language),
        Err(why) => {
            r.blocking.push(why);
            None
        }
    };
    if language.is_some() {
        let identity: Value = serde_json::from_str(&get("langue.json").unwrap_or_default()).unwrap_or(Value::Null);
        let named = |key: &str| identity[key].as_str().is_some_and(|n| !n.trim().is_empty());
        if named("nom") && named("nomFr") {
            r.ok.push(format!("langue.json lisible : « {} »", identity["nom"].as_str().unwrap_or_default()));
        } else {
            r.blocking.push("langue.json : « nom » (dans sa langue) et « nomFr » (en français) doivent être écrits".into());
        }
    }

    // Interface : obligatoire (le pack sert d'abord à l'interface), couverture sans bloquer.
    match get("interface.json") {
        None => {
            r.blocking.push("interface.json absent (un fichier qui contient {} suffit pour commencer : l'anglais complète le reste)".into())
        }
        Some(raw) => match read_interface(&raw) {
            Err(why) => r.blocking.push(why),
            Ok(map) => {
                let reference = reference_keys();
                let coverage = coverage(&map);
                r.ok.push(format!(
                    "interface.json lisible : {} texte(s) sur {} traduits ({} %)",
                    coverage.translated,
                    coverage.total,
                    coverage.percent()
                ));
                r.coverage = Some(coverage);
                if coverage.translated < coverage.total {
                    r.missing.push(format!(
                        "interface : {} texte(s) pas encore traduits (ils s'affichent en anglais)",
                        coverage.total - coverage.translated
                    ));
                }
                let unknown: Vec<&String> = map.keys().filter(|k| !reference.contains(*k)).collect();
                if !unknown.is_empty() {
                    r.missing.push(format!(
                        "interface : {} clé(s) inconnue(s) de Scriibe, jamais utilisées (ex. « {} »)",
                        unknown.len(),
                        unknown[0]
                    ));
                }
                let wrong: Vec<&String> = map.iter().filter(|(k, v)| placeholders(k) != placeholders(v)).map(|(k, _)| k).collect();
                if !wrong.is_empty() {
                    r.missing.push(format!(
                        "interface : {} traduction(s) dont les valeurs {{…}} diffèrent du texte français (ex. « {} »)",
                        wrong.len(),
                        wrong[0]
                    ));
                }
            }
        },
    }

    // Aide, cas : facultatifs.
    match get("aide.md") {
        Some(help) if !help.trim().is_empty() => {
            r.ok.push(format!("aide.md : {} rubrique(s)", help.lines().filter(|l| l.starts_with("## ")).count()));
        }
        _ => r.missing.push("aide.md absent : l'Aide anglaise est montrée à la place".into()),
    }
    if let Some(cases) = get("cas.json") {
        match serde_json::from_str::<Value>(&cases) {
            Ok(_) => r.ok.push("cas.json lisible".into()),
            Err(e) => r.blocking.push(format!("cas.json illisible ({e})")),
        }
    }

    let Some(mut language) = language else { return (r, None) };
    // Un pack ajouté ne peut pas devenir le pack par défaut (celui des listes de mots des autres langues) : c'est le français.
    if language.default_lists {
        language.default_lists = false;
        r.missing.push("langue.json : « listesParDefaut » ignoré (le pack par défaut est le français)".into());
    }
    // Dictée.
    if get("dictee.json").is_none() {
        r.missing.push("dictee.json absent : aucun signe dicté ni commande vocale dans cette langue".into());
    } else {
        r.ok.push(format!("dictee.json lisible : {} signe(s), {} commande(s)", language.signs.len(), language.commands.len()));
        let fr = others.iter().find(|o| o.code == "fr");
        if let Some(fr) = fr {
            let lacking: Vec<&str> = fr.commands.keys().filter(|id| !language.commands.contains_key(*id)).map(String::as_str).collect();
            if language.commands.is_empty() {
                r.missing.push("aucune commande vocale (« commandes » absent) : la langue n'en a pas, il n'y a pas de repli".into());
            } else if !lacking.is_empty() {
                r.missing.push(format!("{} commande(s) vocale(s) sans phrase : {}", lacking.len(), lacking.join(", ")));
            }
            let unknown: Vec<&str> = language.commands.keys().filter(|id| !fr.commands.contains_key(*id)).map(String::as_str).collect();
            if !unknown.is_empty() {
                r.missing.push(format!("commande(s) inconnue(s) de Scriibe, jamais utilisées : {}", unknown.join(", ")));
            }
        }
        if language.quotes.is_none() {
            r.missing.push("« guillemets » absent : la commande « entre guillemets » n'aura aucun effet".into());
        }
        let (blocking, notes) = duplicates(&language);
        r.blocking.extend(blocking);
        r.missing.extend(notes);
        // Les mots qu'un signe cite (`mots`) doivent exister.
        if let Some(sign) =
            language.signs.iter().find(|s| s.words != code && !others.iter().any(|o| o.code == s.words && o.words.is_some()))
        {
            r.blocking.push(format!("dictee.json : le signe « {} » cite des mots (« {} ») qui n'existent pas", sign.said, sign.words));
        }
    }
    match (get("consignes.json").is_some(), language.prompts.is_some()) {
        (true, true) => r.ok.push("consignes.json lisible : la mise au propre écrit dans cette langue".into()),
        _ => r.missing.push("consignes.json absent : la mise au propre reçoit la consigne française (le modèle écrit en français)".into()),
    }
    // `multi` : refus en cas de collision.
    if language.multi {
        let found = collisions(&language, others);
        if found.is_empty() {
            r.ok.push("« Plusieurs langues » : aucune collision avec fr, en, es".into());
        }
        r.blocking.extend(found);
    }
    let language = r.accepted().then_some(language);
    (r, language)
}

/// Un dossier qui porte le code d'un pack livré : il ne remplace rien ; seul `interface.json` complète les clés absentes.
fn check_completion(mut r: Report, folder: &Folder) -> Report {
    let code = r.code.clone();
    r.ok.push(format!("« {code} » est un pack livré : il n'est jamais remplacé"));
    for name in folder.files.keys().filter(|n| *n != "interface.json") {
        r.missing.push(format!("{name} ignoré : un pack livré garde ses propres fichiers"));
    }
    match folder.files.get("interface.json") {
        _ if code == "fr" => r.missing.push("interface.json ignoré : le français est la langue source, il n'y a rien à compléter".into()),
        None => r.missing.push("interface.json absent : rien à compléter".into()),
        Some(raw) => match read_interface(raw) {
            Err(why) => r.blocking.push(why),
            Ok(map) => {
                let shipped = embedded_text(&format!("{code}/interface.json"))
                    .and_then(|s| serde_json::from_str::<Map<String, Value>>(&s).ok())
                    .unwrap_or_default();
                let new = map.iter().filter(|(k, v)| !shipped.contains_key(*k) && !v.trim().is_empty()).count();
                r.ok.push(format!("interface.json lisible : {new} texte(s) absent(s) du pack livré, repris pour le compléter"));
            }
        },
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs;

    fn pack(files: &[(&str, &str)]) -> Result<Folder, String> {
        Ok(Folder { files: files.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect(), ignored: Vec::new() })
    }

    fn run(code: &str, folder: &Result<Folder, String>) -> (Report, Option<Language>) {
        let others: Vec<&Language> = packs::all().iter().collect();
        check(code, folder, &others)
    }

    const IDENTITY: &str = r#"{"code":"it","nom":"Italiano","nomFr":"italien","dictee":{"multi":false}}"#;

    #[test]
    fn a_minimal_pack_is_accepted_with_what_is_missing_said() {
        let folder = pack(&[("langue.json", IDENTITY), ("interface.json", r#"{"Accueil": "Home page"}"#)]);
        let (report, language) = run("it", &folder);
        assert!(report.accepted(), "{report:?}");
        assert!(language.is_some());
        assert_eq!(report.coverage.unwrap().translated, 1);
        let missing = report.missing.join("\n");
        assert!(
            missing.contains("pas encore traduits") && missing.contains("aide.md absent") && missing.contains("dictee.json absent"),
            "{missing}"
        );
        assert!(missing.contains("consignes.json absent"), "{missing}");
    }

    #[test]
    fn what_blocks_a_pack() {
        let blocking = |code: &str, folder: Result<Folder, String>| run(code, &folder).0.blocking.join(" | ");
        assert!(blocking("Italien", pack(&[])).contains("n'est pas un code de langue"));
        assert!(blocking("it", Err("dossier illisible".into())).contains("dossier illisible"));
        assert!(blocking("it", pack(&[("interface.json", "{}")])).contains("langue.json absent"));
        assert!(blocking("it", pack(&[("langue.json", "pas du json"), ("interface.json", "{}")])).contains("illisible"));
        assert!(blocking("it", pack(&[("langue.json", r#"{"code":"fr","nom":"x","nomFr":"y"}"#), ("interface.json", "{}")]))
            .contains("pas celui du dossier"));
        assert!(blocking("it", pack(&[("langue.json", r#"{"code":"it"}"#), ("interface.json", "{}")])).contains("« nom »"));
        assert!(blocking("it", pack(&[("langue.json", IDENTITY)])).contains("interface.json absent"));
        assert!(blocking("it", pack(&[("langue.json", IDENTITY), ("interface.json", r#"{"a": 3}"#)])).contains("n'est pas un texte"));
        let bad_sign = r#"{"signes": [{"dit": "a", "motif": "(", "ecrit": "x", "nature": "ligne"}]}"#;
        assert!(blocking("it", pack(&[("langue.json", IDENTITY), ("interface.json", "{}"), ("dictee.json", bad_sign)]))
            .contains("motif invalide"));
        assert!(
            blocking("it", pack(&[("langue.json", IDENTITY), ("interface.json", "{}"), ("cas.json", "[")])).contains("cas.json illisible")
        );
    }

    #[test]
    fn two_commands_cannot_share_a_phrase_and_a_sign_has_one_spelling() {
        let two_commands =
            r#"{"commandes": {"format.gras": ["in grassetto", "metti in grassetto"], "format.italique": ["In  Grassetto"]}}"#;
        let r = run("it", &pack(&[("langue.json", IDENTITY), ("interface.json", "{}"), ("dictee.json", two_commands)])).0;
        assert!(r.blocking.join("|").contains("donnée à deux commandes"), "{r:?}");
        let two_spellings = r#"{"signes": [
            {"dit": "virgola", "motif": "virgola", "ecrit": ",", "nature": "fermant"},
            {"dit": "Virgola", "motif": "virgola", "ecrit": ";", "nature": "fermant"}]}"#;
        let r = run("it", &pack(&[("langue.json", IDENTITY), ("interface.json", "{}"), ("dictee.json", two_spellings)])).0;
        assert!(r.blocking.join("|").contains("écrit de deux façons"), "{r:?}");
        // Deux fois la même phrase pour la même commande : redondant, pas bloquant.
        let twice = r#"{"commandes": {"format.gras": ["in grassetto", "in grassetto"]}}"#;
        let r = run("it", &pack(&[("langue.json", IDENTITY), ("interface.json", "{}"), ("dictee.json", twice)])).0;
        assert!(r.accepted() && r.missing.join("|").contains("écrite deux fois"), "{r:?}");
    }

    #[test]
    fn a_pack_in_multi_is_refused_when_a_phrase_does_two_things() {
        let multi = IDENTITY.replace(r#""multi":false"#, r#""multi":true"#);
        // « entre guillemets » est déjà la phrase de entourer.guillemets en français : ici elle mettrait en gras.
        let clash = r#"{"commandes": {"format.gras": ["entre guillemets"]}}"#;
        let r = run("it", &pack(&[("langue.json", &multi), ("interface.json", "{}"), ("dictee.json", clash)])).0;
        assert!(!r.accepted() && r.blocking.join("|").contains("Plusieurs langues"), "{r:?}");
        // Le même pack hors de `multi` n'a aucune collision à craindre : une langue à la fois.
        assert!(run("it", &pack(&[("langue.json", IDENTITY), ("interface.json", "{}"), ("dictee.json", clash)])).0.accepted());
        // Un signe déjà écrit autrement par une langue de `multi`.
        let sign = r#"{"signes": [{"dit": "point d'interrogation", "motif": "x", "ecrit": "?!", "nature": "fermant"}]}"#;
        let r = run("it", &pack(&[("langue.json", &multi), ("interface.json", "{}"), ("dictee.json", sign)])).0;
        assert!(r.blocking.join("|").contains("s'écrit"), "{r:?}");
    }

    #[test]
    fn a_pack_with_a_shipped_code_replaces_nothing() {
        let folder = pack(&[
            ("langue.json", r#"{"code":"es","nom":"X","nomFr":"x"}"#),
            ("dictee.json", r#"{"signes": []}"#),
            ("interface.json", r#"{"texte absent du pack livré": "Nuevo", "Historique": "Otro"}"#),
        ]);
        let (report, language) = run("es", &folder);
        assert!(report.accepted() && language.is_none(), "{report:?}");
        assert!(report.missing.join("|").contains("langue.json ignoré") && report.missing.join("|").contains("dictee.json ignoré"));
        assert!(report.ok.join("|").contains("1 texte(s) absent(s) du pack livré"), "{report:?}");
        assert!(run("fr", &pack(&[("interface.json", "{}")])).0.missing.join("|").contains("langue source"));
    }

    #[test]
    fn the_interface_values_and_unknown_keys_are_told_without_blocking() {
        let r = run(
            "it",
            &pack(&[
                ("langue.json", IDENTITY),
                ("interface.json", r#"{"{count} dictées": "dettature", "clé que personne n'utilise": "x"}"#),
            ]),
        )
        .0;
        assert!(r.accepted(), "{r:?}");
        let missing = r.missing.join("|");
        assert!(missing.contains("inconnue(s) de Scriibe") && missing.contains("valeurs {…} diffèrent"), "{missing}");
    }

    #[test]
    fn a_pack_cannot_be_the_default_pack() {
        let identity = r#"{"code":"it","nom":"Italiano","nomFr":"italien","dictee":{"listesParDefaut":true}}"#;
        let (report, language) = run("it", &pack(&[("langue.json", identity), ("interface.json", "{}")]));
        assert!(report.missing.join("|").contains("listesParDefaut"));
        assert!(!language.unwrap().default_lists);
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("scriibe-packs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_folder_of_the_languages_is_read_and_each_pack_is_judged_alone() {
        let root = scratch("load");
        let write = |path: &str, text: &str| {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        write("it/langue.json", IDENTITY);
        write("it/interface.json", r#"{"Accueil": "Home page"}"#);
        write("it/notes.txt", "pas un fichier de pack");
        write("pt/langue.json", "pas du json");
        write("pt/interface.json", "{}");
        write("es/interface.json", r#"{"texte absent du pack livré": "Nuevo"}"#);
        write("Italien/langue.json", IDENTITY);
        write("lisez-moi.txt", "un fichier isolé : laissé de côté");
        write(".cache/langue.json", "dossier caché : laissé de côté");
        let (mut languages, mut rejected) = (Vec::new(), BTreeMap::new());
        let (added, files, completions) = load_from(Some(&root), &mut languages, &mut rejected);
        let status: Vec<(&str, bool)> = added.iter().map(|a| (a.code.as_str(), a.report.accepted())).collect();
        assert_eq!(status, [("Italien", false), ("es", true), ("it", true), ("pt", false)]);
        assert_eq!(languages.iter().map(|l| l.code).collect::<Vec<_>>(), ["it"]);
        // Un code livré n'est jamais écarté ; un dossier mal nommé ou invalide l'est, avec sa raison.
        assert_eq!(rejected.keys().collect::<Vec<_>>(), ["Italien", "pt"]);
        assert!(rejected["pt"].contains("illisible"));
        assert_eq!(files.keys().collect::<Vec<_>>(), ["it/interface.json", "it/langue.json"]);
        assert_eq!(completions.keys().collect::<Vec<_>>(), ["es"]);
        assert!(added[2].report.missing.join("|").contains("« notes.txt » ignoré"));
        assert_eq!(added[1].kind, AddedKind::Completes);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_pack_cannot_read_outside_its_folder() {
        let root = scratch("link");
        let outside = scratch("outside");
        std::fs::write(outside.join("secret.json"), "{}").unwrap();
        std::fs::create_dir_all(root.join("it")).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.json"), root.join("it/langue.json")).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("pt")).unwrap();
        assert!(read_folder(&root.join("it")).unwrap_err().contains("lien symbolique"));
        let scanned = scan(&root);
        assert!(scanned["pt"].as_ref().unwrap_err().contains("lien symbolique"));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn a_folder_with_a_bom_a_big_file_or_a_binary_file() {
        let root = scratch("files");
        std::fs::write(root.join("langue.json"), format!("\u{feff}{IDENTITY}")).unwrap();
        assert_eq!(read_folder(&root).unwrap().files["langue.json"], IDENTITY);
        std::fs::write(root.join("aide.md"), [0xff, 0xfe, 0x00]).unwrap();
        assert!(read_folder(&root).unwrap_err().contains("UTF-8"));
        assert!(read_folder(&root.join("absent")).unwrap_err().contains("illisible"));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn test_packs() -> PathBuf {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/packs_ajoutes"))
    }

    #[test]
    fn the_minimal_italian_test_pack_is_accepted_and_becomes_a_language() {
        let report = check_folder(&test_packs().join("it"));
        assert!(report.accepted(), "{report:?}");
        assert_eq!(report.code, "it");
        assert!(report.ok.join("|").contains("3 signe(s), 13 commande(s)"), "{report:?}");
        assert!(report.missing.join("|").contains("consignes.json absent"));
        let (mut loaded, mut rejected) = (Vec::new(), BTreeMap::new());
        let (added, files, _) = load_from(Some(&test_packs()), &mut loaded, &mut rejected);
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!((added.len(), loaded.len()), (1, 1));
        assert_eq!(loaded[0].code, "it");
        assert!(loaded[0].prompts.is_none() && !loaded[0].multi);
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn the_registry_without_an_added_folder_is_the_shipped_packs_alone() {
        assert!(added().is_empty());
        assert!(interface_completion("es").is_none());
        assert_eq!(packs::paths().len(), packs::embedded_paths().len());
    }

    #[test]
    fn the_shipped_packs_pass_their_own_check() {
        // Les packs livrés sont des packs : la même vérification les accepterait (sans leur code : ce sont des codes livrés).
        for code in ["fr", "en", "es"] {
            let files: BTreeMap<String, String> =
                PACK_FILES.iter().filter_map(|n| embedded_text(&format!("{code}/{n}")).map(|t| (n.to_string(), t))).collect();
            let (report, _) = run(code, &Ok(Folder { files, ignored: Vec::new() }));
            assert!(report.accepted(), "{code}: {report:?}");
        }
        // Et s'ils portaient un autre code, `es` serait accepté comme langue : aucune collision en `multi` entre fr, en et es.
        let files: BTreeMap<String, String> = PACK_FILES
            .iter()
            .filter_map(|n| embedded_text(&format!("es/{n}")).map(|t| (n.to_string(), t.replace(r#""code": "es""#, r#""code": "pt""#))))
            .collect();
        let others: Vec<&Language> = packs::all().iter().filter(|l| l.code != "es").collect();
        let (report, language) = check("pt", &Ok(Folder { files, ignored: Vec::new() }), &others);
        assert!(report.accepted() && language.is_some(), "{report:?}");
        assert_eq!(report.coverage.unwrap().percent(), 100, "{report:?}");
    }
}
