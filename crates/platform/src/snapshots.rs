//! Instantané des réglages à chaque changement de version (docs/CADRAGE_MISES_A_JOUR.md § 2.2 (c), R9, R23, D5).
//!
//! Ce que l'on copie : `settings.json`, `ui-state.json` et le `profile.json` de chaque utilisateur, dans
//! `sauvegardes-versions/<de>-vers-<à>-<date>/`. **Jamais** l'historique, les totaux, le dictionnaire, `bancs/` ni
//! `utilisateurs-supprimes/` : ils se relisent avec tolérance, et les restaurer effacerait ce qui a été dicté ou ajouté depuis.
//!
//! Qui le prend : l'**ancienne** version, juste avant l'échange des programmes (`take`), et elle note dans `derniere-version.json` la
//! version qui tournait, celle qui arrive et le nom de l'instantané. La **nouvelle** contrôle au lancement, avant `restore::apply_pending` et
//! `migration::run`, que cet instantané existe, sinon elle le prend elle-même (`check_at_launch`). Une réinstallation (même version) n'en
//! prend aucun. Gardés : les 5 plus récents, et au moins le dernier de chaque version d'origine.
//!
//! Restauration : `stage_restore` prépare `.restauration/` (même mécanisme que la sauvegarde manuelle) ; `restore::apply_pending` l'applique
//! au lancement suivant, après avoir copié l'état courant. Seuls les fichiers de l'instantané sont remplacés, et seulement pour les
//! utilisateurs qui existent encore.

use crate::migration::{PROFILE_FILE, USERS_DIR};
use crate::restore::STAGING;
use crate::storage::{is_frozen, write_atomic};
use scriibe_core::settings::is_profile_id;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const FOLDER: &str = "sauvegardes-versions";
const META: &str = "instantane.json";
pub const MARK: &str = "derniere-version.json";
pub const KEEP: usize = 5;
const UI_STATE: &str = "ui-state.json";
const SETTINGS: &str = "settings.json";
/// Seconde ligne de la marque de `.restauration/` : la restauration est celle d'un instantané (et non d'une sauvegarde complète).
pub const RESTORE_LINE: &str = "instantane";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Nom du dossier.
    #[serde(skip)]
    pub name: String,
    #[serde(rename = "de")]
    pub from: String,
    #[serde(rename = "vers")]
    pub to: String,
    /// « 20261201-101500 » (UTC) : l'ordre des dates est celui du texte.
    pub date: String,
    /// Les fichiers copiés, relatifs au dossier de données.
    pub files: Vec<String>,
}

/// Ce que la version qui s'en va écrit : la dernière version qui a tourné (`derniereVersion`) et, si elle s'efface devant une autre, la version
/// qui arrive et le nom de l'instantané qu'elle a pris.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    #[serde(rename = "derniereVersion")]
    pub version: String,
    #[serde(rename = "vers", default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
}

pub fn read_mark(data: &Path) -> Option<Mark> {
    serde_json::from_str(&std::fs::read_to_string(data.join(MARK)).ok()?).ok()
}

pub fn write_mark(data: &Path, mark: &Mark) -> std::io::Result<()> {
    write_atomic(&data.join(MARK), &serde_json::to_string_pretty(mark).map_err(std::io::Error::other)?)
}

/// Une version ou un nom de dossier : lettres, chiffres, point, tiret (rien qui sorte du dossier).
fn plain(text: &str) -> bool {
    !text.is_empty() && text.len() <= 40 && text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
}

fn user_ids(data: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(data.join(USERS_DIR)) else { return Vec::new() };
    let mut ids: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|id| is_profile_id(id))
        .collect();
    ids.sort();
    ids
}

/// Les fichiers à copier qui existent, relatifs au dossier de données.
fn wanted(data: &Path) -> Vec<String> {
    let mut files = vec![SETTINGS.to_string(), UI_STATE.to_string()];
    files.extend(user_ids(data).into_iter().map(|id| format!("{USERS_DIR}/{id}/{PROFILE_FILE}")));
    files.retain(|f| data.join(f).is_file());
    files
}

/// Copie sous un nom temporaire puis renommage : un fichier visible est toujours complet.
fn copy_atomic(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temp = to.with_file_name(format!(".{}.tmp", to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
    std::fs::copy(from, &temp).and_then(|_| std::fs::rename(&temp, to)).inspect_err(|_| {
        let _ = std::fs::remove_file(&temp);
    })
}

/// Les instantanés présents, du plus récent au plus ancien. Un dossier sans `instantane.json` lisible n'est pas à nous : ignoré.
pub fn list(data: &Path) -> Vec<Snapshot> {
    let Ok(entries) = std::fs::read_dir(data.join(FOLDER)) else { return Vec::new() };
    let mut found: Vec<Snapshot> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            let text = std::fs::read_to_string(e.path().join(META)).ok()?;
            let mut snapshot: Snapshot = serde_json::from_str(&text).ok()?;
            snapshot.name = name;
            Some(snapshot)
        })
        .collect();
    found.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.name.cmp(&a.name)));
    found
}

/// Ce qu'on fait des réglages en revenant à une version plus ancienne (D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsChoice {
    /// Garder les réglages actuels (la version visée sait les lire).
    Keep,
    /// Reprendre ceux que l'utilisateur avait en quittant la version visée (instantané pris à ce moment-là).
    FromSnapshot,
}

/// Les deux choix possibles au retour vers une version, et celui qui est proposé d'abord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReturnOptions {
    pub default: SettingsChoice,
    /// L'instantané pris en quittant la version visée (le plus récent) ; `None` : il n'y en a pas, seul « garder » reste possible.
    pub snapshot: Option<Snapshot>,
    /// La version visée sait lire les réglages actuels (son schéma est au moins celui de la version qui tourne). Faux : elle les afficherait
    /// en lecture seule (`storage.rs`), sans pouvoir enregistrer un réglage.
    pub target_reads_current: bool,
}

/// Le choix des réglages au retour vers `target` (§ 2.2, D4) : par défaut on garde les réglages actuels si la version visée sait les lire
/// (`target_schema` du manifeste, au moins `current_schema`), sinon on reprend ceux de l'instantané pris en la quittant. L'autre choix reste
/// proposé s'il existe. Sans instantané, « garder » reste le seul choix, même si la version visée ne sait pas les lire (lecture seule).
pub fn return_options(data: &Path, target: &str, target_schema: u64, current_schema: u64) -> ReturnOptions {
    let snapshot = list(data).into_iter().find(|s| s.from == target);
    let target_reads_current = target_schema >= current_schema;
    let default = if !target_reads_current && snapshot.is_some() { SettingsChoice::FromSnapshot } else { SettingsChoice::Keep };
    ReturnOptions { default, snapshot, target_reads_current }
}

/// Prend l'instantané de la montée (ou du retour) `from` → `to`. `None` : rien à copier, même version (réinstallation), ou écritures coupées.
pub fn take(data: &Path, from: &str, to: &str, stamp: &str) -> Result<Option<Snapshot>, String> {
    if from == to || is_frozen() {
        return Ok(None);
    }
    if !plain(from) || !plain(to) || !plain(stamp) {
        return Err("numéro de version illisible : instantané impossible".into());
    }
    let name = format!("{from}-vers-{to}-{stamp}");
    let (folder, done) = (data.join(FOLDER), data.join(FOLDER).join(&name));
    if let Some(existing) = list(data).into_iter().find(|s| s.name == name) {
        return Ok(Some(existing));
    }
    let files = wanted(data);
    if files.is_empty() {
        return Ok(None);
    }
    let temp = folder.join(format!(".{name}.tmp"));
    let _ = std::fs::remove_dir_all(&temp);
    let result = (|| -> std::io::Result<()> {
        for file in &files {
            copy_atomic(&data.join(file), &temp.join(file))?;
        }
        let snapshot = Snapshot { name: name.clone(), from: from.into(), to: to.into(), date: stamp.into(), files: files.clone() };
        std::fs::write(temp.join(META), serde_json::to_string_pretty(&snapshot).map_err(std::io::Error::other)?)?;
        // Le dossier n'apparaît sous son vrai nom que complet.
        std::fs::rename(&temp, &done)
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&temp);
        return Err(format!("instantané des réglages impossible ({e})"));
    }
    prune(data);
    Ok(list(data).into_iter().find(|s| s.name == name))
}

/// Garde les `KEEP` plus récents et, de chaque version d'origine, le plus récent (R23) ; supprime les autres.
pub fn prune(data: &Path) {
    let all = list(data);
    let mut seen = std::collections::HashSet::new();
    for (i, snapshot) in all.iter().enumerate() {
        let newest_of_its_version = seen.insert(snapshot.from.clone());
        if i >= KEEP && !newest_of_its_version && plain(&snapshot.name) {
            let _ = std::fs::remove_dir_all(data.join(FOLDER).join(&snapshot.name));
        }
    }
}

/// Au lancement, **avant** `restore::apply_pending` et `migration::run` : l'instantané de la version qu'on remplace existe-t-il ? Sinon on le
/// prend ici, avant toute écriture. Note ensuite cette version comme la dernière qui a tourné. Rend des messages pour le journal.
pub fn check_at_launch(data: &Path, current: &str, stamp: &str) -> Vec<String> {
    let mut messages = Vec::new();
    let mark = read_mark(data);
    if mark.as_ref().is_some_and(|m| m.version == current) {
        return messages;
    }
    let from = mark.as_ref().map_or("inconnue", |m| m.version.as_str());
    let announced = mark.as_ref().filter(|m| m.to.as_deref() == Some(current)).and_then(|m| m.snapshot.as_deref());
    if announced.is_some_and(|name| list(data).iter().any(|s| s.name == name)) {
        messages.push(format!("instantané des réglages de la version {from} : présent"));
    } else {
        match take(data, from, current, stamp) {
            Ok(Some(s)) => messages.push(format!("instantané des réglages de la version {from} pris au lancement : {}", s.name)),
            Ok(None) => {}
            Err(e) => messages.push(format!("{e} ; la version continue sans filet pour les réglages")),
        }
    }
    if let Err(e) = write_mark(data, &Mark { version: current.into(), to: None, snapshot: None }) {
        messages.push(format!("{MARK} non écrit ({e})"));
    }
    messages
}

/// Prépare la restauration de l'instantané `name` : dans `.restauration/`, ses fichiers (seulement ceux des utilisateurs qui existent encore) et
/// la marque ; `restore::apply_pending` l'applique au prochain lancement, après avoir copié l'état courant dans `avant-import-<stamp>/`.
pub fn stage_restore(data: &Path, name: &str, stamp: &str) -> Result<(), String> {
    if !plain(name) || !plain(stamp) {
        return Err("nom d'instantané invalide".into());
    }
    let snapshot = list(data).into_iter().find(|s| s.name == name).ok_or("cet instantané n'existe plus")?;
    let source = data.join(FOLDER).join(&snapshot.name);
    let staging = data.join(STAGING);
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| format!("ancien dossier de travail : {e}"))?;
    }
    let users = user_ids(data);
    for file in &snapshot.files {
        let user_file = file.strip_prefix(&format!("{USERS_DIR}/")).and_then(|rest| rest.split('/').next());
        let allowed = match user_file {
            Some(id) => users.iter().any(|u| u == id) && file == &format!("{USERS_DIR}/{id}/{PROFILE_FILE}"),
            None => file == SETTINGS || file == UI_STATE,
        };
        if allowed && source.join(file).is_file() {
            copy_atomic(&source.join(file), &staging.join(file)).map_err(|e| format!("préparation de {file} : {e}"))?;
        }
    }
    // La marque est posée en dernier : sans elle, le dossier de travail est ignoré.
    std::fs::write(staging.join("ok"), format!("avant-import-{stamp}\n{RESTORE_LINE}")).map_err(|e| format!("marque : {e}"))
}

/// Annule ce que `stage_restore` a préparé (un échange de programme raté après la préparation : lot 2 des mises à jour, M8).
pub fn unstage_restore(data: &Path) -> Result<(), String> {
    let staging = data.join(STAGING);
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| format!("dossier de travail : {e}"))?;
    }
    Ok(())
}

/// Applique ce que `stage_restore` a préparé (appelé par `restore::apply_pending`). Copie d'abord l'état courant, une seule fois ; une
/// reprise après interruption repart de là sans rien perdre.
pub(crate) fn apply_staged(folder: &Path, staging: &Path, copy_name: &str) -> String {
    let before = folder.join(copy_name);
    let mut staged: Vec<String> = vec![SETTINGS.into(), UI_STATE.into()];
    staged.extend(user_ids(folder).into_iter().map(|id| format!("{USERS_DIR}/{id}/{PROFILE_FILE}")));
    staged.retain(|f| staging.join(f).is_file());
    for file in &staged {
        let (current, copy) = (folder.join(file), before.join(file));
        if current.is_file() && !copy.exists() {
            if let Err(e) = copy_atomic(&current, &copy) {
                let _ = std::fs::remove_dir_all(staging);
                return format!("restauration: copie de {file} impossible ({e}), rien n'a changé ; recommence la restauration");
            }
        }
    }
    let mut replaced = Vec::new();
    for file in &staged {
        match std::fs::rename(staging.join(file), folder.join(file)) {
            Ok(()) => replaced.push(file.clone()),
            Err(e) => return format!("restauration: {file} n'a pas pu être remplacé ({e}) ; elle sera reprise au prochain lancement"),
        }
    }
    let _ = std::fs::remove_dir_all(staging);
    format!("restauration des réglages d'un instantané : {} remplacé(s) ; état précédent copié dans {copy_name}", replaced.join(", "))
}
