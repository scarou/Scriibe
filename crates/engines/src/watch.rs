//! Veille des nouvelles versions des moteurs (cadrage C3, § 6) : un bouton, jamais automatique, qui lit l'API des releases de GitHub
//! pour llama.cpp, whisper.cpp et le llama.cpp d'Unsloth. **Lecture seule** : la recherche ne télécharge et n'écrit rien. Installer une
//! version vue ici est un geste à part (`upstream.rs`) ; elle n'entre pas au catalogue du manifeste signé.
//! En « hors ligne strict », la veille est refusée **avant** toute requête (R7).
//!
//! Les requêtes passent par le trait `Http` : les tests comptent celles qui partent.

use crate::http::{Http, HttpRequest};
use crate::upstream::{parse_digest, Asset};
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::Duration;

/// Au plus cinq requêtes par clic : deux par dépôt de ggml-org (la dernière stable, les dernières builds), une pour Unsloth.
pub const REQUESTS_PER_CHECK: usize = 5;
/// Un second clic dans cette durée relit le résultat gardé en mémoire (« Actualiser » le refait).
pub const KEEP: Duration = Duration::from_secs(3600);
/// Une réponse plus grosse est ignorée.
pub const MAX_BODY: usize = 4 * 1024 * 1024;

const API: &str = "https://api.github.com/repos";

/// Ce que la veille lit d'une release : seulement ces champs, le reste est ignoré.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub published: Option<String>,
    pub prerelease: bool,
    pub url: String,
    /// La build liée à une release stable (« Nightly build: [b12977] » dans son texte).
    pub build: Option<String>,
    /// Les fichiers publiés avec une somme SHA-256 (une installation directe les demande).
    pub assets: Vec<Asset>,
}

impl Release {
    fn to_json(&self) -> Value {
        json!({"tag": self.tag, "published": self.published, "prerelease": self.prerelease, "url": self.url, "build": self.build})
    }
}

/// Pourquoi la veille n'a rien rendu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    /// « Hors ligne strict » : aucune requête n'est partie.
    StrictOffline,
    /// GitHub a refusé (403 ou 429) : trop de requêtes sans identification.
    RateLimited,
    /// Réseau coupé, délai dépassé.
    Unreachable,
    /// Une réponse trop grosse, illisible ou d'un autre code.
    Unreadable(String),
}

impl WatchError {
    /// Le message de la page : un code que l'interface traduit.
    pub fn message(&self) -> String {
        match self {
            WatchError::StrictOffline => "Désactivé en hors ligne strict".into(),
            // Les mêmes textes que la recherche d'une nouvelle version de Scriibe (déjà traduits).
            WatchError::RateLimited => "GitHub limite les demandes pour le moment : réessaie dans une heure".into(),
            WatchError::Unreachable => "GitHub injoignable (réseau)".into(),
            WatchError::Unreadable(why) => format!("réponse de GitHub illisible ({why})"),
        }
    }
}

/// Ce qui a été vu chez un dépôt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    /// La dernière release stable (`/releases/latest`) ; rien pour Unsloth, qui n'en a pas de stable lue ici.
    pub stable: Option<Release>,
    /// La plus récente des dernières releases (`/releases?per_page=5`).
    pub latest: Option<Release>,
    /// Toutes les dernières releases lues : la plus récente n'a pas toujours de fichier.
    pub recent: Vec<Release>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub llama: Seen,
    pub whisper: Seen,
    pub unsloth: Seen,
}

impl Report {
    pub fn to_json(&self) -> Value {
        let seen = |s: &Seen| json!({"stable": s.stable.as_ref().map(Release::to_json), "latest": s.latest.as_ref().map(Release::to_json)});
        json!({"llama": seen(&self.llama), "whisper": seen(&self.whisper), "unsloth": seen(&self.unsloth)})
    }
}

/// Le numéro d'une build `bNNNN` ; `None` pour toute autre étiquette (`v1.1.1`).
pub fn build_number(tag: &str) -> Option<u64> {
    tag.strip_prefix('b').filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).and_then(|n| n.parse().ok())
}

/// « 403 builds depuis b12864 » : l'écart entre deux builds, seulement si les deux sont des `bNNNN` et la plus récente va plus loin.
pub fn builds_since(latest: &str, reference: &str) -> Option<u64> {
    build_number(latest)?.checked_sub(build_number(reference)?).filter(|n| *n > 0)
}

/// La build citée par le texte d'une release stable : le premier `bNNNN` après « Nightly build ».
pub fn linked_build(body: &str) -> Option<String> {
    let after = &body[body.find("Nightly build")? + "Nightly build".len()..];
    let bytes = after.as_bytes();
    (0..bytes.len()).find_map(|i| {
        let boundary = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if !(boundary && bytes[i] == b'b') {
            return None;
        }
        let digits: String = after[i + 1..].chars().take_while(char::is_ascii_digit).collect();
        (!digits.is_empty()).then(|| format!("b{digits}"))
    })
}

fn asset_of(value: &Value) -> Option<Asset> {
    Some(Asset {
        name: value["name"].as_str()?.to_string(),
        size: value["size"].as_u64().filter(|s| *s > 0)?,
        sha256: parse_digest(value["digest"].as_str()?)?,
        url: value["browser_download_url"].as_str()?.to_string(),
    })
}

fn release_of(value: &Value) -> Option<Release> {
    let tag = value["tag_name"].as_str().filter(|t| !t.is_empty() && t.len() < 100 && !t.contains(char::is_whitespace))?;
    let url = value["html_url"].as_str().filter(|u| u.starts_with("https://github.com/")).unwrap_or_default();
    Some(Release {
        tag: tag.to_string(),
        published: value["published_at"].as_str().map(str::to_string),
        prerelease: value["prerelease"].as_bool().unwrap_or(false),
        url: url.to_string(),
        build: value["body"].as_str().and_then(linked_build),
        assets: value["assets"].as_array().map(|list| list.iter().filter_map(asset_of).collect()).unwrap_or_default(),
    })
}

fn get(http: &dyn Http, url: &str) -> Result<Value, WatchError> {
    let request =
        HttpRequest::get(url, Duration::from_secs(20)).header("User-Agent", "scriibe").header("Accept", "application/vnd.github+json");
    let response = http.send(request).map_err(|_| WatchError::Unreachable)?;
    match response.status {
        200 => {}
        403 | 429 => return Err(WatchError::RateLimited),
        other => return Err(WatchError::Unreadable(format!("code {other}"))),
    }
    if response.body.len() > MAX_BODY {
        return Err(WatchError::Unreadable("réponse trop grosse".into()));
    }
    serde_json::from_slice(&response.body).map_err(|_| WatchError::Unreadable("JSON".into()))
}

fn look(http: &dyn Http, repo: &str, with_stable: bool) -> Result<Seen, WatchError> {
    let stable = if with_stable { release_of(&get(http, &format!("{API}/{repo}/releases/latest"))?) } else { None };
    let list = get(http, &format!("{API}/{repo}/releases?per_page=5"))?;
    let recent: Vec<Release> = list.as_array().map(|a| a.iter().filter_map(release_of).collect()).unwrap_or_default();
    Ok(Seen { stable, latest: recent.first().cloned(), recent })
}

/// La veille et sa mémoire d'une heure.
#[derive(Default)]
pub struct Watch {
    kept: Mutex<Option<(Duration, Report)>>,
}

impl Watch {
    /// Le dernier résultat gardé, sans aucune requête.
    pub fn kept(&self) -> Option<Report> {
        self.kept.lock().unwrap_or_else(|p| p.into_inner()).as_ref().map(|(_, r)| r.clone())
    }

    /// Interroge GitHub (ou rend le résultat gardé depuis moins d'une heure, sauf `refresh`). `now` : l'heure de l'horloge de Scriibe.
    /// `strict` : « hors ligne strict », refusé avant toute requête, même si un résultat est gardé.
    pub fn check(&self, http: &dyn Http, now: Duration, strict: bool, refresh: bool) -> Result<Report, WatchError> {
        if strict {
            return Err(WatchError::StrictOffline);
        }
        let mut kept = self.kept.lock().unwrap_or_else(|p| p.into_inner());
        if let (false, Some((at, report))) = (refresh, kept.as_ref()) {
            if now.saturating_sub(*at) < KEEP {
                return Ok(report.clone());
            }
        }
        let report = Report {
            llama: look(http, "ggml-org/llama.cpp", true)?,
            whisper: look(http, "ggml-org/whisper.cpp", true)?,
            unsloth: look(http, "unslothai/llama.cpp", false)?,
        };
        *kept = Some((now, report.clone()));
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_linked_to_a_stable_release_is_read_from_its_text() {
        assert_eq!(linked_build("Nightly build: [b12977](https://github.com/x/y/releases/tag/b12977)\n"), Some("b12977".into()));
        assert_eq!(linked_build("Nightly build b5454"), Some("b5454".into()));
        assert_eq!(linked_build("rien ici"), None);
        assert_eq!(linked_build("Nightly build: aucune"), None);
    }

    #[test]
    fn builds_since_counts_only_between_two_builds() {
        assert_eq!(builds_since("b13267", "b12864"), Some(403));
        assert_eq!(builds_since("b12864", "b12864"), None);
        assert_eq!(builds_since("v1.9.5", "b12864"), None);
    }
}
