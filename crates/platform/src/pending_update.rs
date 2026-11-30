//! `mise-a-jour.json` : l'état d'une mise à jour entre l'échange des programmes et le moment où la nouvelle version a prouvé qu'elle
//! démarre (docs/CADRAGE_MISES_A_JOUR.md § 3, R10 à R13, R24). Le fichier est écrit par trois acteurs :
//!
//! - l'**ancienne** version, juste après l'échange (`begin`) : phase `attente`, avec où sont les deux programmes ;
//! - la **nouvelle** version : son PID dès l'entrée dans `main` (`mark_alive`), puis `demarree` une fois le serveur, les réglages, la
//!   fenêtre, l'icône et le crochet clavier prêts (`mark_started`) ;
//! - le **veilleur** (`crate::watcher`, lancé depuis l'ancienne version) : `retournee` s'il a rétabli l'ancienne version, `abandonnee` s'il
//!   ne l'a pas pu ou pas voulu.
//!
//! Les versions refusées (`refusees`) y restent d'une mise à jour à l'autre : la vérification automatique ne les propose plus.

use crate::storage::write_atomic;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const FILE: &str = "mise-a-jour.json";

/// Au-delà, une mise à jour encore en attente n'est plus en cours : plus aucun veilleur ne la surveille.
const STALE_AFTER_SECS: u64 = 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// L'échange est fait, la nouvelle version n'a pas encore prouvé qu'elle démarre.
    Attente,
    /// La nouvelle version a démarré (serveur, réglages, fenêtre, icône, crochet clavier).
    Demarree,
    /// Le veilleur a rétabli l'ancienne version.
    Retournee,
    /// Rien ne tourne plus à surveiller : mise à jour interrompue, ou retour impossible.
    Abandonnee,
    /// Une phase d'une version plus récente : ignorée.
    #[serde(other)]
    Inconnue,
}

/// Pourquoi il y a un message : la page l'écrit dans la langue de l'utilisateur d'après ce code (le texte du fichier est pour le journal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// La nouvelle version n'a pas démarré : l'ancienne est rétablie.
    Returned,
    /// Elle n'a de nouveau pas démarré : pas de second retour automatique.
    AlreadyReturned,
    /// Le retour n'a pas pu se faire.
    ReturnFailed,
    /// La mise à jour n'a pas été menée à bout (coupure), ou est restée en attente.
    Interrupted,
    #[serde(other)]
    Other,
}

/// Le message de la page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub reason: Reason,
    pub from: String,
    pub to: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub phase: Phase,
    /// La version qui s'en va (celle du veilleur).
    #[serde(rename = "de")]
    pub from: String,
    /// La version qui arrive.
    #[serde(rename = "vers")]
    pub to: String,
    /// Le PID de la nouvelle version, écrit par elle : le premier signe de vie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// Secondes Unix de l'échange.
    #[serde(default)]
    pub date: u64,
    /// Ce qu'il faut lancer : le programme (Windows, Linux) ou `Scriibe.app` (Mac).
    #[serde(default, rename = "programme")]
    pub program: String,
    /// Où est la version qui s'en va : `scriibe.exe.old`, `scriibe.old`, ou `Scriibe.app.old`.
    #[serde(default, rename = "precedente")]
    pub previous: String,
    /// Le schéma des réglages de la nouvelle version n'est pas celui de l'ancienne : un retour restaure l'instantané.
    #[serde(default, rename = "schemaChange")]
    pub schema_change: bool,
    /// Le nom de l'instantané pris avant l'échange.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    /// Les versions refusées (retour automatique fait, ou version refusée par l'utilisateur), de la plus ancienne à la plus récente.
    #[serde(default)]
    pub refusees: Vec<String>,
    /// Ce que la page dit à l'utilisateur, jusqu'à ce qu'il l'ait lu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, rename = "raison", skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(default, rename = "messageVu")]
    pub message_seen: bool,
    /// Un retour choisi a programmé la restauration d'un instantané (`.restauration/`) pour le premier lancement de la version visée : si
    /// celle-ci ne démarre pas, le veilleur remet l'état d'avant le retour (`snapshot`) même si le schéma n'a pas changé.
    #[serde(default, rename = "restaurationProgrammee", skip_serializing_if = "std::ops::Not::not")]
    pub restore_staged: bool,
    /// Les champs qu'une version plus récente a ajoutés : relus et réécrits tels quels (sinon une version plus ancienne les efface au
    /// premier `mark_alive` ou `dismiss_notice`).
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

pub fn read(data: &Path) -> Option<Pending> {
    serde_json::from_str(&std::fs::read_to_string(data.join(FILE)).ok()?).ok()
}

/// Les versions refusées, même si le reste du fichier est illisible pour cette version (phase ou champ obligatoire manquant ou de
/// type inattendu) : seule la liste est lue, au plus juste. Un fichier absent ou qui n'est pas du JSON n'en a aucune.
fn refused_list(data: &Path) -> Vec<String> {
    if let Some(pending) = read(data) {
        return pending.refusees;
    }
    let Some(value) = std::fs::read_to_string(data.join(FILE)).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else {
        return Vec::new();
    };
    value["refusees"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

pub fn write(data: &Path, pending: &Pending) -> std::io::Result<()> {
    write_atomic(&data.join(FILE), &serde_json::to_string_pretty(pending).map_err(std::io::Error::other)?)
}

/// Où sont les deux programmes, pour `begin`.
pub struct Places {
    pub program: String,
    pub previous: String,
}

/// L'ancienne version, juste après l'échange : la nouvelle est attendue. Les versions refusées d'avant sont gardées (même si le fichier
/// est devenu illisible), ainsi que les champs inconnus d'un fichier lisible.
pub fn begin(
    data: &Path,
    from: &str,
    to: &str,
    places: Places,
    schema_change: bool,
    snapshot: Option<String>,
    now: u64,
) -> std::io::Result<Pending> {
    let extra = read(data).map(|p| p.extra).unwrap_or_default();
    let pending = Pending {
        phase: Phase::Attente,
        from: from.into(),
        to: to.into(),
        pid: None,
        date: now,
        program: places.program,
        previous: places.previous,
        schema_change,
        snapshot,
        refusees: refused_list(data),
        message: None,
        reason: None,
        message_seen: false,
        restore_staged: false,
        extra,
    };
    write(data, &pending)?;
    Ok(pending)
}

/// La nouvelle version, dès l'entrée dans `main` : son PID est le premier signe de vie (le chronomètre de 90 s du veilleur part de là ;
/// une analyse antivirus à la première exécution ne compte pas). Rend vrai si c'est bien la mise à jour attendue.
pub fn mark_alive(data: &Path, version: &str, pid: u32) -> bool {
    let Some(mut pending) = read(data) else { return false };
    if pending.phase != Phase::Attente || pending.to != version {
        return false;
    }
    pending.pid = Some(pid);
    write(data, &pending).is_ok()
}

/// La nouvelle version a démarré : serveur de la page, réglages, fenêtre, icône et crochet clavier sont prêts (R10). Écrit **avant** le
/// chargement des modèles, qui peut être long.
pub fn mark_started(data: &Path, version: &str) -> bool {
    let Some(mut pending) = read(data) else { return false };
    if pending.phase != Phase::Attente || pending.to != version {
        return false;
    }
    pending.phase = Phase::Demarree;
    write(data, &pending).is_ok()
}

/// Les numéros de version « x.y.z » comparés ; un format inconnu n'est jamais plus grand.
fn version_key(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u64>().ok());
    let key = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(key)
}

/// La vérification **automatique** propose-t-elle cette version ? Non si elle (ou une plus récente) a été refusée : seule une version
/// plus récente que la refusée est de nouveau proposée ; « réessayer » reste possible à la main.
pub fn auto_check_skips(data: &Path, candidate: &str) -> bool {
    let Some(candidate) = version_key(candidate) else { return false };
    refused_list(data).iter().filter_map(|v| version_key(v)).any(|refused| candidate <= refused)
}

/// Ce que le lancement doit savoir d'une mise à jour passée.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LaunchReport {
    /// À écrire au journal.
    pub messages: Vec<String>,
}

/// Au lancement de n'importe quelle version présente : traite un `mise-a-jour.json` périmé (R11).
/// - en attente, et c'est l'ancienne version qui se relance (coupure entre les deux renommages, puis réparation à la main) : la mise à
///   jour n'a pas eu lieu, on l'abandonne sans refuser la version ;
/// - en attente, ni l'une ni l'autre, depuis plus d'une heure : plus aucun veilleur, abandonnée ;
/// - la nouvelle version lancée sans veilleur (à la main) : `mark_alive` et `mark_started` s'en chargent, rien ici.
pub fn reconcile_at_launch(data: &Path, current: &str, now: u64) -> LaunchReport {
    let mut report = LaunchReport::default();
    let Some(mut pending) = read(data) else { return report };
    if pending.phase != Phase::Attente {
        return report;
    }
    let abandoned = if pending.from == current {
        Some(format!(
            "la mise à jour vers la version {} n'a pas été menée à bout (interrompue) : la version {current} continue",
            pending.to
        ))
    } else if pending.to != current && now.saturating_sub(pending.date) > STALE_AFTER_SECS {
        Some(format!("une mise à jour de la version {} vers {} est restée en attente : abandonnée", pending.from, pending.to))
    } else {
        None
    };
    if let Some(message) = abandoned {
        pending.phase = Phase::Abandonnee;
        pending.pid = None;
        pending.message = Some(message.clone());
        pending.reason = Some(Reason::Interrupted);
        pending.message_seen = false;
        match write(data, &pending) {
            Ok(()) => report.messages.push(message),
            Err(e) => report.messages.push(format!("{FILE} non écrit ({e})")),
        }
    }
    report
}

/// Le message à montrer à l'utilisateur (retour automatique, mise à jour interrompue), tant qu'il n'est pas lu et qu'il concerne la
/// version qui tourne : après un retour, c'est l'ancienne version (`de`) ; après une interruption aussi.
pub fn notice(data: &Path, current: &str) -> Option<Notice> {
    let pending = read(data)?;
    // Après un retour, c'est l'ancienne version (`de`) qui tourne ; une mise à jour abandonnée peut laisser l'une ou l'autre.
    let concerns_this_version = match pending.phase {
        Phase::Retournee => pending.from == current,
        Phase::Abandonnee => pending.from == current || pending.to == current,
        _ => false,
    };
    if !concerns_this_version || pending.message_seen {
        return None;
    }
    Some(Notice { reason: pending.reason.unwrap_or(Reason::Other), from: pending.from, to: pending.to, message: pending.message? })
}

/// Un retour choisi vient de programmer la restauration d'un instantané : le veilleur le saura (voir `Pending::restore_staged`).
pub fn mark_restore_staged(data: &Path) -> std::io::Result<()> {
    let Some(mut pending) = read(data) else { return Ok(()) };
    pending.restore_staged = true;
    write(data, &pending)
}

/// L'utilisateur a lu le message.
pub fn dismiss_notice(data: &Path) -> std::io::Result<()> {
    let Some(mut pending) = read(data) else { return Ok(()) };
    pending.message_seen = true;
    write(data, &pending)
}

/// Une version refusée à la main (aucune version ne la propose plus d'elle-même) : utilisée par « revenir » (tâche 8) pour noter la version
/// qu'on quitte.
pub fn refuse(data: &Path, version: &str) -> std::io::Result<()> {
    let mut pending = read(data).unwrap_or_else(|| Pending {
        phase: Phase::Abandonnee,
        from: String::new(),
        to: version.into(),
        pid: None,
        date: 0,
        program: String::new(),
        previous: String::new(),
        schema_change: false,
        snapshot: None,
        refusees: refused_list(data),
        message: None,
        reason: None,
        message_seen: true,
        restore_staged: false,
        extra: serde_json::Map::new(),
    });
    if !pending.refusees.iter().any(|v| v == version) {
        pending.refusees.push(version.into());
        write(data, &pending)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("scriibe-pending-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn places() -> Places {
        Places { program: "/a/scriibe".into(), previous: "/a/scriibe.old".into() }
    }

    #[test]
    fn the_new_version_writes_its_pid_then_started_and_only_for_the_awaited_version() {
        let dir = temp("alive");
        begin(&dir, "0.14.0", "0.14.1", places(), false, None, 100).unwrap();
        assert!(!mark_alive(&dir, "0.14.0", 7), "l'ancienne version n'est pas celle qu'on attend");
        assert!(mark_alive(&dir, "0.14.1", 4242));
        assert_eq!(read(&dir).unwrap().pid, Some(4242));
        assert!(mark_started(&dir, "0.14.1"));
        assert_eq!(read(&dir).unwrap().phase, Phase::Demarree);
        assert!(!mark_started(&dir, "0.14.1"), "déjà démarrée : rien à refaire");
    }

    #[test]
    fn refused_versions_survive_the_next_update_and_only_a_newer_one_is_proposed() {
        let dir = temp("refused");
        begin(&dir, "0.14.0", "0.14.1", places(), false, None, 100).unwrap();
        refuse(&dir, "0.14.1").unwrap();
        assert!(auto_check_skips(&dir, "0.14.1"));
        assert!(!auto_check_skips(&dir, "0.14.2"), "une version plus récente est de nouveau proposée");
        assert!(!auto_check_skips(&dir, "pas-une-version"));
        begin(&dir, "0.14.0", "0.14.2", places(), false, None, 200).unwrap();
        assert_eq!(read(&dir).unwrap().refusees, vec!["0.14.1".to_string()], "la liste passe d'une mise à jour à l'autre");
    }

    #[test]
    fn an_update_left_waiting_when_the_old_version_restarts_is_abandoned_without_refusing_the_new_one() {
        let dir = temp("interrupted");
        begin(&dir, "0.14.0", "0.14.1", places(), false, None, 100).unwrap();
        let report = reconcile_at_launch(&dir, "0.14.0", 105);
        assert_eq!(report.messages.len(), 1);
        let pending = read(&dir).unwrap();
        assert_eq!(pending.phase, Phase::Abandonnee);
        assert!(pending.refusees.is_empty());
        let shown = notice(&dir, "0.14.0").unwrap();
        assert_eq!((shown.reason, shown.from.as_str(), shown.to.as_str()), (Reason::Interrupted, "0.14.0", "0.14.1"));
        dismiss_notice(&dir).unwrap();
        assert!(notice(&dir, "0.14.0").is_none());
    }

    #[test]
    fn a_stale_wait_is_abandoned_but_a_recent_one_and_the_new_version_itself_are_left_alone() {
        let dir = temp("stale");
        begin(&dir, "0.14.0", "0.14.1", places(), false, None, 100).unwrap();
        assert!(reconcile_at_launch(&dir, "0.14.1", 100 + STALE_AFTER_SECS + 5).messages.is_empty(), "la nouvelle version se lance");
        assert_eq!(read(&dir).unwrap().phase, Phase::Attente);
        assert!(reconcile_at_launch(&dir, "0.13.9", 150).messages.is_empty(), "récente : un veilleur peut encore la suivre");
        assert_eq!(reconcile_at_launch(&dir, "0.13.9", 100 + STALE_AFTER_SECS + 5).messages.len(), 1);
        assert_eq!(read(&dir).unwrap().phase, Phase::Abandonnee);
    }

    #[test]
    fn a_file_from_a_newer_version_with_unknown_phase_and_fields_is_read_and_left_alone() {
        let dir = temp("future");
        std::fs::write(dir.join(FILE), r#"{"phase":"quelquechose","de":"0.14.0","vers":"0.16.0","nouveau":{"a":1},"refusees":["0.15.0"]}"#)
            .unwrap();
        assert_eq!(read(&dir).unwrap().phase, Phase::Inconnue);
        assert!(reconcile_at_launch(&dir, "0.14.0", 1).messages.is_empty());
        assert!(auto_check_skips(&dir, "0.15.0"));
    }

    #[test]
    fn unknown_fields_survive_every_rewrite_and_the_next_update() {
        // M6 de la relecture du lot 1 : un champ ajouté par une version plus récente ne s'efface pas quand celle-ci écrit le fichier.
        let dir = temp("extra");
        std::fs::write(
            dir.join(FILE),
            r#"{"phase":"attente","de":"0.14.0","vers":"0.14.1","nouveau":{"a":1},"autre":"x","refusees":["0.15.0"]}"#,
        )
        .unwrap();
        assert!(mark_alive(&dir, "0.14.1", 9));
        assert!(mark_started(&dir, "0.14.1"));
        dismiss_notice(&dir).unwrap();
        refuse(&dir, "0.14.0").unwrap();
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["nouveau"]["a"], 1, "{text}");
        assert_eq!(value["autre"], "x", "{text}");
        begin(&dir, "0.14.1", "0.14.2", places(), false, None, 300).unwrap();
        let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join(FILE)).unwrap()).unwrap();
        assert_eq!(value["nouveau"]["a"], 1, "begin garde aussi les champs inconnus");
        assert_eq!(read(&dir).unwrap().refusees, vec!["0.15.0".to_string(), "0.14.0".to_string()]);
    }

    #[test]
    fn refused_versions_are_kept_when_the_file_cannot_be_read_as_a_whole() {
        // M6 : un fichier dont la phase manque (ou d'une forme inattendue) n'est pas lisible en entier, mais `refusees` l'est.
        let dir = temp("illisible");
        std::fs::write(dir.join(FILE), r#"{"vers":"0.14.1","refusees":["0.14.1","0.14.2",7]}"#).unwrap();
        assert!(read(&dir).is_none());
        assert!(auto_check_skips(&dir, "0.14.2"), "la liste est encore consultée");
        begin(&dir, "0.14.0", "0.14.3", places(), false, None, 100).unwrap();
        assert_eq!(read(&dir).unwrap().refusees, vec!["0.14.1".to_string(), "0.14.2".to_string()]);
        std::fs::write(dir.join(FILE), r#"{"phase":3,"refusees":["0.14.5"]}"#).unwrap();
        refuse(&dir, "0.14.6").unwrap();
        assert_eq!(read(&dir).unwrap().refusees, vec!["0.14.5".to_string(), "0.14.6".to_string()], "refuse() ne perd rien non plus");
        // Rien d'exploitable : liste vide, sans erreur.
        std::fs::write(dir.join(FILE), "pas du json").unwrap();
        begin(&dir, "0.14.0", "0.14.7", places(), false, None, 100).unwrap();
        assert!(read(&dir).unwrap().refusees.is_empty());
    }
}
