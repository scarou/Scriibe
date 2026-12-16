//! Mise à jour de Scriibe : la dernière Release publiée sur GitHub (le dépôt est public : aucune clé ni aucun jeton). La version installée
//! est celle du programme (`CARGO_PKG_VERSION`), comparée au numéro de l'étiquette de la Release (`v0.2.0`). Sous Windows, le zip
//! `scriibe-windows-x64.zip` de la Release remplace `scriibe.exe` ; sur Mac, `Scriibe-x.y.z-macos.zip` remplace `Scriibe.app` (S15) ;
//! sous Linux, `scriibe-linux-x64.zip` remplace le programme `scriibe` (S15). Comme pour les téléchargements, rien ne part sans que la personne ait vu la version, la taille et la
//! source, puis confirmé. Depuis 0.14.0, rien n'est installé sans le manifeste signé de la Release (`manifest.rs`) : signature, version,
//! taille et SHA-256 vérifiées avant toute décompression ; sur Mac, aussi le certificat qui signe `Scriibe.app` (R25).

use super::manifest::{self, AppFile, ManifestError, Purpose};
use scriibe_engines::engine_update::{self, Prepared};
use scriibe_engines::runtime::{Log, SystemClock};
use scriibe_platform::watcher;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

#[cfg(not(feature = "depot-essai"))]
pub const REPO: &str = "scarou/Scriibe";
/// Dépôt d'essai du mécanisme de mise à jour (fonctionnalité `depot-essai`, jamais dans une version publiée).
#[cfg(feature = "depot-essai")]
pub const REPO: &str = "scarou/scriibe-essai";
/// Le fichier de la Release qui contient `scriibe.exe`.
const ASSET: &str = "scriibe-windows-x64.zip";
const PROGRAM: &str = "scriibe.exe";
/// Le fichier de la Release qui contient le programme Linux `scriibe` (`release-linux.yml`).
const LINUX_ASSET: &str = "scriibe-linux-x64.zip";
const LINUX_PROGRAM: &str = "scriibe";
/// Le programme à l'intérieur de `Scriibe.app`, et l'identifiant que `tools/faire_app_macos.sh` donne à l'application.
const MAC_PROGRAM: &str = "Contents/MacOS/Scriibe";
/// Relance Mac : attend la fin du processus `$1`, puis rouvre l'application `$2` comme un double-clic. `-n` et la pause : sans eux `open`
/// réactive parfois l'instance qui vient de s'éteindre (encore connue de LaunchServices) et rien ne démarre (essai du lot 1, 29/11/2026).
pub const MAC_RELAUNCH: &str = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; sleep 0.5; exec /usr/bin/open -n "$2""#;
const MAC_BUNDLE_ID: &str = "fr.scriibe.app";

/// Le système dont on cherche le fichier dans la Release.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Platform {
    Windows,
    Mac,
    Linux,
}

impl Platform {
    fn this() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::Mac
        } else if cfg!(target_os = "linux") {
            Platform::Linux
        } else {
            Platform::Windows
        }
    }

    /// Windows : `scriibe-windows-x64.zip` ; Mac : `Scriibe-0.2.1-macos.zip` (le numéro change avec la version).
    fn owns(self, asset: &str) -> bool {
        match self {
            Platform::Windows => asset == ASSET,
            Platform::Mac => asset.starts_with("Scriibe-") && asset.ends_with("-macos.zip"),
            Platform::Linux => asset == LINUX_ASSET,
        }
    }

    /// Le nom du système dans le manifeste.
    fn key(self) -> &'static str {
        match self {
            Platform::Windows => "windows-x64",
            Platform::Mac => "macos-arm64",
            Platform::Linux => "linux-x64",
        }
    }

    /// Le programme dans le zip, et le début de fichier qui prouve que c'en est un (Windows : « MZ » ; Linux : ELF).
    fn program(self) -> (&'static str, &'static [u8]) {
        match self {
            Platform::Linux => (LINUX_PROGRAM, b"\x7fELF"),
            _ => (PROGRAM, b"MZ"),
        }
    }
}

/// Vrai là où Scriibe sait s'installer seul (Windows, Mac et Linux) ; ailleurs il prévient seulement.
/// La clé de ce système dans le manifeste (`windows-x64`, `macos-arm64`, `linux-x64`).
pub fn system_key() -> &'static str {
    Platform::this().key()
}

pub fn can_install() -> bool {
    cfg!(any(windows, target_os = "macos", target_os = "linux"))
}

/// Le programme en cours, tel qu'il faut le relancer. Linux : une fois l'ancien renommé en `scriibe.old`, le système donne ce nom-là
/// (ou « … (deleted) ») pour le programme qui tourne ; la nouvelle version est à l'emplacement d'origine.
pub fn program_path() -> std::io::Result<PathBuf> {
    std::env::current_exe().map(original_program)
}

fn original_program(exe: PathBuf) -> PathBuf {
    let name = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let original = name.strip_suffix(" (deleted)").unwrap_or(&name);
    // `.old` : la version mise de côté après une mise à jour ; `.reinstall` : l'ancienne copie mise de côté par une réinstallation (Linux suit
    // le renommage du fichier en cours : sans cela la relance repartait de `scriibe.reinstall`, supprimé au lancement suivant).
    let original = original.strip_suffix(".old").or_else(|| original.strip_suffix(".reinstall")).unwrap_or(original);
    if original == name {
        exe
    } else {
        exe.with_file_name(original)
    }
}

/// La version installée : celle du programme (`Cargo.toml`), qui est aussi le numéro de la Release dont il vient.
pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Le commit compilé (celui de la CI, ou lu dans git pour une compilation à la main ; absent hors d'un dépôt git) : pour l'affichage.
pub fn current_commit() -> Option<&'static str> {
    Some(env!("SCRIIBE_COMMIT")).filter(|s| !s.is_empty())
}

/// « v0.2.0 » ou « 0.2.0 » en trois nombres ; `None` pour tout autre format.
pub(crate) fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u64>().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// Vrai si `candidate` est un numéro de version strictement plus grand que `current` (un format inconnu n'est jamais « plus récent »).
fn is_newer(candidate: &str, current: &str) -> bool {
    matches!((parse_version(candidate), parse_version(current)), (Some(c), Some(k)) if c > k)
}

/// Une version plus récente que celle qui tourne (trouvée par la vérification).
#[derive(Debug, Clone, PartialEq)]
pub struct Available {
    pub version: String,
    pub title: String,
    pub date: String,
}

/// La version plus récente trouvée par la dernière vérification (la page et le menu de l'icône la lisent).
static AVAILABLE: Mutex<Option<Available>> = Mutex::new(None);

pub fn available() -> Option<Available> {
    lock(&AVAILABLE).clone()
}

pub fn set_available(found: Option<Available>) {
    *lock(&AVAILABLE) = found;
}

/// La dernière Release publiée.
#[derive(Debug, Clone, PartialEq)]
pub struct Latest {
    /// Sans le « v » de l'étiquette : « 0.2.0 ».
    pub version: String,
    /// Le titre de la Release.
    pub title: String,
    pub date: String,
    /// Taille du zip de ce système (0 : la Release n'en contient pas).
    pub size: u64,
    /// Adresse du zip de ce système (vide : la Release n'en contient pas).
    pub download_url: String,
    /// La page de la Release (pour une mise à jour à la main).
    pub release_url: String,
    /// Ce que dit le manifeste signé : seule une version vérifiée s'installe.
    pub verification: Verification,
    /// Ce que l'on demande à cette version : mise à jour (par défaut) ou réinstallation de la version installée.
    pub purpose: Purpose,
    /// Le schéma des réglages que cette version écrit (manifeste) ; `None` tant que le manifeste n'est pas vérifié.
    pub settings_schema: Option<u64>,
    /// « Revenir à » : le nom de l'instantané dont les réglages sont repris au retour (D4) ; `None` : les réglages actuels sont gardés.
    pub restore_snapshot: Option<String>,
    /// Les moteurs épinglés par le manifeste que cette version connaît, et ceux qu'elle a ignorés (lot 3, liste ouverte) ; vide tant que
    /// le manifeste n'est pas vérifié, ou pour un manifeste sans `engines` (lots 1 et 2).
    pub engines: scriibe_engines::managed::Engines,
    /// Fichiers de la Release (nom, adresse) : les zips des moteurs s'y prennent par le nom que donne le manifeste.
    assets: Vec<(String, String)>,
    manifest_url: String,
    signature_url: String,
}

/// Le résultat de la vérification du manifeste d'une Release.
#[derive(Debug, Clone, PartialEq)]
pub enum Verification {
    /// Manifeste valide pour ce système : le fichier à télécharger. `signer_changed` (Mac) : le certificat qui signe la nouvelle version
    /// n'est pas celui de la version installée ; macOS redemandera les autorisations, la page prévient avant d'installer.
    Verified { file: AppFile, signer_changed: bool },
    /// Signalée, jamais installée (« version publiée, pas encore vérifiable »).
    Unverifiable(String),
    /// Manifeste d'un format plus récent : cette version se met à jour à la main (page de la Release).
    Manual,
}

impl Latest {
    /// L'adresse d'un fichier de la Release, par son nom exact.
    pub fn asset_url(&self, name: &str) -> Option<&str> {
        self.assets.iter().find(|(n, _)| n == name).map(|(_, u)| u.as_str()).filter(|u| !u.is_empty())
    }

    pub fn is_newer(&self) -> bool {
        is_newer(&self.version, current_version())
    }

    pub fn available(&self) -> Available {
        Available { version: self.version.clone(), title: self.title.clone(), date: self.date.clone() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    Running {
        done: u64,
        total: u64,
    },
    /// Installée : le programme va se relancer.
    Installed,
    /// « Revenir à la version précédente » en cours (ou fait, programme sur le point de se relancer).
    Reverting,
    Failed(String),
}

/// La version que la page a montrée et que l'utilisateur a confirmée (lot 2, M2) : `found` est commun à toutes les fenêtres, une autre a
/// pu y mettre entre-temps la version qu'elle cherchait. On n'installe alors rien, plutôt que la version de l'autre fenêtre.
pub fn confirmed(found: &Mutex<Option<Latest>>, version: &str) -> Result<Latest, String> {
    let latest = lock(found).clone().ok_or("cherche d'abord la dernière version")?;
    let version = version.trim().trim_start_matches('v');
    if latest.version != version {
        return Err(format!(
            "la version {version} n'est plus celle retenue (une autre fenêtre en a cherché une autre) : rien n'est installé, cherche-la de nouveau"
        ));
    }
    Ok(latest)
}

/// Ce qui empêche d'installer ou de revenir : une autre opération qui remplace le programme.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Busy {
    Installing,
    Reverting,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Les redirections sont suivies à la main (HTTPS seulement, trois au plus).
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().redirects(0).timeout_connect(Duration::from_secs(15)).timeout_read(Duration::from_secs(60)).build()
}

/// Une erreur sans l'adresse (celle d'un téléchargement peut contenir une signature temporaire).
fn describe(error: &ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, _) => format!("réponse {code}"),
        ureq::Error::Transport(t) => format!("connexion impossible : {}", t.kind()),
    }
}

/// Lit la Release publiée (`parse_release` en tire ce qui sert). Aucune identification : la Release est publique.
fn fetch_release() -> Result<Value, String> {
    fetch_release_at("latest", "aucune version n'est publiée sur GitHub pour l'instant")
}

/// Lit la Release d'une version par son étiquette (« réinstaller cette version »), jamais `/latest`.
fn fetch_release_tag(version: &str) -> Result<Value, String> {
    fetch_release_at(
        &format!("tags/v{version}"),
        &format!("la Release de la version {version} n'est pas publiée sur GitHub : rien à réinstaller"),
    )
}

fn releases_url(path: &str) -> String {
    let separator = if path.starts_with('?') { "" } else { "/" };
    format!("https://api.github.com/repos/{REPO}/releases{separator}{path}")
}

/// Les Releases publiées (les plus récentes d'abord ; une page de 30 : au-delà, les versions sont trop anciennes pour « Revenir à »).
fn fetch_release_list() -> Result<Value, String> {
    fetch_release_at("?per_page=30", "aucune version n'est publiée sur GitHub pour l'instant")
}

fn fetch_release_at(path: &str, missing: &str) -> Result<Value, String> {
    // Second rempart du hors ligne strict (C2, R2, U4) : la route a déjà refusé.
    if let Some(message) = scriibe_core::offline::network_refusal(scriibe_core::offline::Outgoing::ScriibeUpdate) {
        return Err(message.to_string());
    }
    let result = agent()
        .get(&releases_url(path))
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .set("User-Agent", "scriibe")
        .timeout(Duration::from_secs(30))
        .call();
    match result {
        Ok(response) => serde_json::from_reader(response.into_reader()).map_err(|e| format!("réponse de GitHub illisible ({e})")),
        Err(ureq::Error::Status(404, _)) => Err(missing.into()),
        Err(ureq::Error::Status(403 | 429, _)) => Err("GitHub limite les demandes pour le moment : réessaie dans une heure".into()),
        Err(e) => Err(format!("GitHub injoignable ({})", describe(&e))),
    }
}

/// La Release : version (sans « v »), titre, date, et le zip du système qui tourne s'il existe.
fn parse_release(release: &Value) -> Result<Latest, String> {
    parse_release_for(release, Platform::this())
}

fn parse_release_for(release: &Value, platform: Platform) -> Result<Latest, String> {
    let tag = release["tag_name"].as_str().ok_or("étiquette de version absente")?;
    parse_version(tag).ok_or_else(|| format!("numéro de version illisible : « {tag} »"))?;
    let version = tag.trim().trim_start_matches('v').to_string();
    let title = release["name"].as_str().filter(|n| !n.is_empty()).map_or_else(|| format!("Scriibe {version}"), String::from);
    let date = release["published_at"].as_str().unwrap_or("").to_string();
    let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str().is_some_and(|n| platform.owns(n)));
    let size = asset.and_then(|a| a["size"].as_u64()).unwrap_or(0);
    let download_url = asset.and_then(|a| a["browser_download_url"].as_str()).unwrap_or("").to_string();
    let url_of = |name: &str| {
        let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str() == Some(name));
        asset.and_then(|a| a["browser_download_url"].as_str()).unwrap_or("").to_string()
    };
    Ok(Latest {
        version,
        title,
        date,
        size,
        download_url,
        // Venu du JSON de GitHub, non signé : seul un lien github.com est repris (la page en fait un lien, relecture du lot 1, M7).
        release_url: release["html_url"].as_str().filter(|u| u.starts_with("https://github.com/")).unwrap_or("").to_string(),
        verification: Verification::Unverifiable(ManifestError::Missing.to_string()),
        purpose: Purpose::Update,
        settings_schema: None,
        restore_snapshot: None,
        engines: Default::default(),
        assets: release["assets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| Some((a["name"].as_str()?.to_string(), a["browser_download_url"].as_str()?.to_string())))
            .collect(),
        manifest_url: url_of(manifest::MANIFEST_ASSET),
        signature_url: url_of(manifest::SIGNATURE_ASSET),
    })
}

/// Vérifie le manifeste de la Release (`None` : absent) et, s'il est valide, prend dans la Release le fichier qu'il annonce pour ce
/// système. `installed_signer` : l'empreinte du certificat de la version installée (Mac). Ne touche pas au réseau.
fn verify_release(
    latest: &mut Latest,
    signed: Option<(&[u8], &[u8])>,
    release: &Value,
    platform: Platform,
    keys: &[&str],
    installed_signer: Option<&str>,
) {
    latest.verification = match check_release(latest, signed, release, platform, keys, installed_signer) {
        Ok((file, signer_changed, url, found)) => {
            latest.size = file.size;
            latest.download_url = url;
            latest.settings_schema = Some(found.settings_schema);
            latest.engines = found.engines;
            Verification::Verified { file, signer_changed }
        }
        Err(ManifestError::NewerFormat(_)) => Verification::Manual,
        Err(e) => Verification::Unverifiable(e.to_string()),
    };
}

/// Une ligne au journal pour chaque moteur du manifeste que cette version ignore (identifiant ou cycle de vie inconnu, entrée illisible) :
/// liste ouverte, jamais une erreur (lot 3, § 4.3).
fn log_engines(latest: &Latest, log: &dyn Log) {
    for reason in &latest.engines.ignored {
        log.write(&format!("mise à jour: manifeste de la version {} : {reason}", latest.version));
    }
}

fn check_release(
    latest: &Latest,
    signed: Option<(&[u8], &[u8])>,
    release: &Value,
    platform: Platform,
    keys: &[&str],
    installed_signer: Option<&str>,
) -> Result<(AppFile, bool, String, manifest::Manifest), ManifestError> {
    let (bytes, signature) = signed.ok_or(ManifestError::Missing)?;
    let found = manifest::verify(bytes, signature, keys)?;
    // Règle 2 : la version vient du manifeste ; l'étiquette de GitHub n'est qu'un contrôle en plus.
    if found.version != latest.version {
        return Err(ManifestError::Tag { manifest: found.version, tag: latest.version.clone() });
    }
    let file = found.file_for(platform.key()).ok_or_else(|| ManifestError::NoFileForSystem(platform.key().into()))?.clone();
    let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str() == Some(file.name.as_str()));
    let url = asset.and_then(|a| a["browser_download_url"].as_str()).filter(|u| !u.is_empty());
    let url = url.ok_or_else(|| ManifestError::Unreadable(format!("le fichier {} annoncé n'est pas dans la Release", file.name)))?;
    let signer_changed = if platform == Platform::Mac {
        let expected = file.signer.as_deref().ok_or_else(|| ManifestError::Unreadable("empreinte du certificat Mac absente".into()))?;
        installed_signer != Some(expected)
    } else {
        false
    };
    Ok((file, signer_changed, url.to_string(), found))
}

/// Cherche la dernière version publiée et vérifie son manifeste (seuls le manifeste et sa signature sont téléchargés, 64 Ko au plus).
pub fn latest() -> Result<Latest, String> {
    load(&fetch_release()?, Purpose::Update)
}

/// La Release de la version installée, lue par son étiquette et vérifiée par son manifeste (« Réinstaller cette version »).
pub fn installed() -> Result<Latest, String> {
    load(&fetch_release_tag(current_version())?, Purpose::Reinstall)
}

/// `installed()` lu chez GitHub **une seule fois** par lancement : les boutons de la page Installation le demandent à chaque clic (la
/// résolution, puis le téléchargement), et la Release de la version installée ne change pas pendant que Scriibe tourne. Un échec n'est
/// pas gardé : le clic suivant réessaie.
pub fn installed_once() -> Result<Latest, String> {
    static CACHE: Mutex<Option<Latest>> = Mutex::new(None);
    cached_with(&CACHE, installed)
}

/// Le contenu de `cache` s'il y en a un ; sinon `load()`, gardé s'il a réussi.
fn cached_with(cache: &Mutex<Option<Latest>>, load: impl FnOnce() -> Result<Latest, String>) -> Result<Latest, String> {
    let mut slot = cache.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(found) = slot.as_ref() {
        return Ok(found.clone());
    }
    let found = load()?;
    *slot = Some(found.clone());
    Ok(found)
}

/// Ce qu'on demande à une version d'après la version installée : plus récente = mise à jour, la même = réinstallation, plus ancienne =
/// « revenir à » (seule action qui descend). `None` : numéro illisible.
fn purpose_for(candidate: &str, installed: &str) -> Option<Purpose> {
    Some(match parse_version(candidate)?.cmp(&parse_version(installed)?) {
        std::cmp::Ordering::Greater => Purpose::Update,
        std::cmp::Ordering::Equal => Purpose::Reinstall,
        std::cmp::Ordering::Less => Purpose::GoBack,
    })
}

/// La liste des versions qu'on peut choisir : les Releases publiées **au manifeste valide pour ce système**, de la plus récente à la plus
/// ancienne. Une Release sans manifeste valide, d'un format plus récent, sans fichier pour ce système, ou d'avant 0.14.0 (D3) n'y figure
/// pas : sa vérification n'est même pas tentée pour celles d'avant 0.14.0. `verify` lit et vérifie le manifeste d'une Release ; une
/// Release qu'il n'a pas pu lire (réseau) n'est pas tue (lot 2, M6) : son numéro va dans `unreadable`, que la page signale.
fn choosable(releases: &Value, installed: &str, verify: &dyn Fn(&Value, Purpose) -> Result<Latest, String>) -> Choosable {
    let mut unreadable = Vec::new();
    let mut found: Vec<Latest> = releases
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["draft"].as_bool() != Some(true) && r["prerelease"].as_bool() != Some(true))
        .filter_map(|release| {
            let version = release["tag_name"].as_str()?.trim().trim_start_matches('v');
            manifest::check_go_back_floor(version).ok()?;
            let latest = verify(release, purpose_for(version, installed)?).map_err(|_| unreadable.push(version.to_string())).ok()?;
            matches!(latest.verification, Verification::Verified { .. }).then_some(latest)
        })
        .collect();
    found.sort_by_key(|l| std::cmp::Reverse(parse_version(&l.version)));
    found.dedup_by(|a, b| a.version == b.version);
    Choosable { versions: found, unreadable }
}

/// Les versions qu'on peut choisir, et celles qu'on n'a pas pu lire (réseau, GitHub) : la page ne dit pas « aucune version vérifiable »
/// quand c'est la lecture qui a échoué.
pub struct Choosable {
    pub versions: Vec<Latest>,
    pub unreadable: Vec<String>,
}

/// Les versions qu'on peut choisir (voir `choosable`), lues sur GitHub : un manifeste et sa signature (64 Ko au plus) par Release. La
/// signature de l'application installée (Mac, `codesign`) n'est lue qu'une fois pour toute la liste.
pub fn versions() -> Result<Choosable, String> {
    let installed = installed_signer();
    Ok(choosable(&fetch_release_list()?, current_version(), &|release, purpose| load_signed(release, purpose, installed.as_deref())))
}

/// Une version choisie dans la liste, relue par son étiquette et revérifiée (jamais crue sur la liste affichée plus tôt) ; la mise à jour,
/// la réinstallation ou le retour se décide d'après la version installée. Une version d'avant 0.14.0 est refusée avant tout accès réseau.
pub fn chosen(version: &str) -> Result<Latest, String> {
    let version = version.trim().trim_start_matches('v');
    manifest::check_go_back_floor(version).map_err(|e| e.to_string())?;
    let purpose = purpose_for(version, current_version()).ok_or_else(|| format!("numéro de version illisible : « {version} »"))?;
    let release = fetch_release_tag(version)?;
    refuse_prerelease(&release, version)?;
    load(&release, purpose)
}

/// Lot 2, M9 : la liste écarte les préversions et les brouillons ; une version demandée par son numéro (`chosen`) aussi, sinon une
/// préversion s'installerait en la demandant directement à `api/update/version-check`.
fn refuse_prerelease(release: &Value, version: &str) -> Result<(), String> {
    if release["prerelease"].as_bool() == Some(true) || release["draft"].as_bool() == Some(true) {
        return Err(format!("la version {version} est une préversion : Scriibe n'installe que les versions publiées"));
    }
    Ok(())
}

fn load(release: &Value, purpose: Purpose) -> Result<Latest, String> {
    load_signed(release, purpose, installed_signer().as_deref())
}

/// `installed` : la signature de l'application installée (Mac), lue par l'appelant. Un manifeste (ou sa signature) que la Release annonce
/// mais qui ne se télécharge pas est une erreur (lot 2, M6), plus une version « sans manifeste » : la cause est le réseau, pas la version.
fn load_signed(release: &Value, purpose: Purpose, installed: Option<&str>) -> Result<Latest, String> {
    let mut latest = parse_release(release)?;
    latest.purpose = purpose;
    let fetch = |url: &str, max: usize| -> Result<Option<Vec<u8>>, String> {
        if url.is_empty() {
            return Ok(None);
        }
        download(url, 0, max as u64, &|_, _| {})
            .map(Some)
            .map_err(|e| format!("la version {} n'a pas pu être lue sur GitHub ({e})", latest.version))
    };
    let manifest_bytes = fetch(&latest.manifest_url, manifest::MAX_MANIFEST)?;
    let signature = fetch(&latest.signature_url, manifest::MAX_SIGNATURE)?;
    let signed = manifest_bytes.as_deref().zip(signature.as_deref());
    verify_release(&mut latest, signed, release, Platform::this(), &manifest::trusted_keys(), installed);
    Ok(latest)
}

/// `scriibe verifier-mise-a-jour` : la dernière Release du dépôt et ce que dit son manifeste, sans rien télécharger d'autre ni installer
/// (essais du mécanisme, tâches 3 et 9 du chantier).
pub fn report() -> Result<String, String> {
    let latest = latest()?;
    let verdict = match &latest.verification {
        Verification::Verified { file, signer_changed } => format!(
            "vérifiée : {} ({} octets){}",
            file.name,
            file.size,
            if *signer_changed { ", certificat Mac différent de la version installée" } else { "" }
        ),
        Verification::Unverifiable(why) => format!("pas vérifiable : {why}"),
        Verification::Manual => "format plus récent : mise à jour à la main".into(),
    };
    let newer = if latest.is_newer() { "plus récente" } else { "pas plus récente" };
    Ok(format!(
        "Dépôt : {REPO}\nVersion installée : {}\nDernière Release : {} ({newer})\nManifeste : {verdict}\n{}",
        current_version(),
        latest.version,
        engines_report(&latest)
    ))
}

/// Les moteurs que le manifeste vérifié épingle pour ce système (lot 3) : version, variantes, zip présent ou non dans la Release, et ce que
/// cette version a ignoré.
fn engines_report(latest: &Latest) -> String {
    if latest.engines.list.is_empty() && latest.engines.ignored.is_empty() {
        return "Moteurs : aucun (manifeste sans engines)".into();
    }
    let system = system_key();
    let mut lines: Vec<String> = latest
        .engines
        .list
        .iter()
        .map(|engine| {
            let variants: Vec<String> = engine
                .variants(system)
                .into_iter()
                .filter_map(|variant| engine.file(system, variant).map(|f| (variant, f)))
                .map(|(variant, f)| {
                    let present = if latest.asset_url(&f.name).is_some() { "dans la Release" } else { "ABSENT de la Release" };
                    format!("{variant} : {} ({} octets, {present})", f.name, f.size)
                })
                .collect();
            format!("Moteur {} {} ({}) pour {system} : {}", engine.id, engine.version, engine.lifecycle.name(), variants.join(" ; "))
        })
        .collect();
    lines.extend(latest.engines.ignored.iter().map(|why| format!("Ignoré : {why}")));
    lines.join("\n")
}

/// L'empreinte du certificat de l'exigence de signature (`certificate leaf = H"…"`), dans la sortie de `codesign -d -r-`.
fn leaf_of(requirement: &str) -> Option<String> {
    let start = requirement.find("certificate leaf = H\"")? + "certificate leaf = H\"".len();
    let hash = &requirement[start..];
    let hash = &hash[..hash.find('"')?];
    (hash.len() >= 40 && hash.chars().all(|c| c.is_ascii_hexdigit())).then(|| hash.to_ascii_lowercase())
}

/// L'exigence de signature d'une application (`designated => …`), lue par `codesign -d -r-`.
fn designated_requirement(app: &Path) -> Option<String> {
    let output = std::process::Command::new("/usr/bin/codesign").args(["-d", "-r-"]).arg(app).output().ok()?;
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    text.lines().find_map(|l| l.trim().strip_prefix("designated => ").map(String::from))
}

/// Mac : l'empreinte du certificat qui signe la `Scriibe.app` en cours (`None` ailleurs, hors d'une application ou signée ad hoc).
fn installed_signer() -> Option<String> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    designated_requirement(&app_bundle()?).as_deref().and_then(leaf_of)
}

/// R25 : la nouvelle `Scriibe.app` doit être signée par le certificat annoncé dans le manifeste ; si la page n'a pas prévenu d'un
/// changement de certificat, elle doit aussi satisfaire l'exigence de signature de la version installée (`codesign -R`), sans quoi
/// macOS lui retirerait les autorisations.
fn check_mac_signer(fresh: &Path, installed: &Path, expected: &str, signer_changed: bool) -> Result<(), String> {
    let fresh_leaf = designated_requirement(fresh).as_deref().and_then(leaf_of);
    if fresh_leaf.as_deref() != Some(expected) {
        return Err("la nouvelle version n'est pas signée par le certificat annoncé dans son manifeste".into());
    }
    if signer_changed {
        return Ok(());
    }
    let requirement = designated_requirement(installed).ok_or("exigence de signature de la version installée illisible")?;
    run_tool_args("/usr/bin/codesign", &["--verify".as_ref(), format!("-R={requirement}").as_ref(), fresh.as_os_str()])
        .map_err(|_| "la nouvelle version n'est pas signée comme la version installée : macOS lui retirerait ses autorisations".to_string())
}

/// Pourquoi `open_https` n'a rien rendu : un code de réponse (avec la réponse, pour lire ses en-têtes) ou un refus déjà dit en français.
pub(crate) enum OpenFailure {
    Status(u16, Box<ureq::Response>),
    Refused(String),
}

/// L'adresse d'une redirection : absolue, ou relative à l'adresse qui la renvoie (`/chemin`, comme le fait Hugging Face). Une adresse
/// relative ne change jamais de schéma ni de serveur ; le contrôle https se fait ensuite sur le résultat.
pub(crate) fn resolve_location(base: &str, location: &str) -> String {
    if location.contains("://") {
        return location.to_string();
    }
    let Some(rest) = base.strip_prefix("https://") else { return location.to_string() };
    let host_end = rest.find('/').unwrap_or(rest.len());
    let origin = &base[..8 + host_end];
    if location.starts_with("//") {
        return format!("https:{location}");
    }
    if location.starts_with('/') {
        return format!("{origin}{location}");
    }
    // Relative au dossier de l'adresse d'origine (sans requête ni fragment).
    let path = rest[host_end..].split(['?', '#']).next().unwrap_or("");
    let dir = path.rfind('/').map_or("/", |i| &path[..=i]);
    format!("{origin}{dir}{location}")
}

/// Ouvre une adresse **https seulement** ; GitHub renvoie vers un stockage signé : les redirections sont suivies à la main (3 au plus), et
/// une adresse qui n'est pas en https, au départ ou au détour, est refusée. `from > 0` : reprise à cet octet (en-tête `Range`).
pub(crate) fn open_https(url: &str, from: u64) -> Result<ureq::Response, OpenFailure> {
    let mut address = url.to_string();
    let mut hops = 0;
    loop {
        if !address.starts_with("https://") {
            return Err(OpenFailure::Refused("adresse non sécurisée : téléchargement refusé".into()));
        }
        let mut request = agent().get(&address).set("User-Agent", "scriibe");
        if from > 0 {
            request = request.set("Range", &format!("bytes={from}-"));
        }
        let response = match request.call() {
            Ok(r) => r,
            Err(ureq::Error::Status(code, response)) => return Err(OpenFailure::Status(code, Box::new(response))),
            Err(e) => return Err(OpenFailure::Refused(format!("téléchargement refusé ({})", describe(&e)))),
        };
        if (300..400).contains(&response.status()) {
            hops += 1;
            if hops > 3 {
                return Err(OpenFailure::Refused("trop de redirections".into()));
            }
            let location = response.header("Location").ok_or_else(|| OpenFailure::Refused("redirection sans adresse".into()))?;
            address = resolve_location(&address, location);
        } else {
            return Ok(response);
        }
    }
}

/// Télécharge le zip : GitHub renvoie vers un stockage signé (https seulement).
/// `max` (0 : sans limite) : au-delà, le téléchargement s'arrête et échoue (le manifeste, ou un fichier plus gros que le manifeste annonce).
pub(crate) fn download(url: &str, expected: u64, max: u64, progress: &dyn Fn(u64, u64)) -> Result<Vec<u8>, String> {
    use scriibe_core::offline::{network_refusal, Outgoing};
    if let Some(message) = network_refusal(Outgoing::ScriibeUpdate) {
        return Err(message.to_string());
    }
    let response = match open_https(url, 0) {
        Ok(response) => response,
        Err(OpenFailure::Refused(message)) => return Err(message),
        Err(OpenFailure::Status(code, _)) => return Err(format!("téléchargement refusé (réponse {code})")),
    };
    let total = response.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(expected);
    // Cocher « Hors ligne strict » en cours de route coupe la réception au prochain morceau.
    let mut reader = super::downloads::StrictReader { inner: response.into_reader(), what: Outgoing::ScriibeUpdate };
    // Le plafond avant tout : un `Content-Length` énorme ne doit pas faire avorter le processus (relecture du lot 1, M2).
    let mut data = Vec::with_capacity(if max > 0 { total.min(max) } else { total.min(1 << 30) } as usize);
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| format!("connexion interrompue après {} Mo ({e})", data.len() / 1_048_576))?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..n]);
        if max > 0 && data.len() as u64 > max {
            return Err("fichier plus gros qu'annoncé : téléchargement arrêté".into());
        }
        progress(data.len() as u64, total);
    }
    if total > 0 && (data.len() as u64) < total {
        return Err(format!("fichier incomplet ({} sur {} Mo)", data.len() / 1_048_576, total / 1_048_576));
    }
    Ok(data)
}

/// Le programme contenu dans le zip de la Release.
fn extract_program_for(zip_bytes: &[u8], platform: Platform) -> Result<Vec<u8>, String> {
    let (program_name, magic) = platform.program();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|e| format!("zip illisible ({e})"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let is_program = entry.enclosed_name().and_then(|p| p.file_name().map(|n| n.to_owned())).is_some_and(|n| n == program_name);
        if entry.is_file() && is_program {
            let mut program = Vec::new();
            entry.read_to_end(&mut program).map_err(|e| e.to_string())?;
            // Un exécutable Windows commence par « MZ », un exécutable Linux par « \x7fELF » ; un fichier minuscule n'est pas un programme.
            if program.len() < 100_000 || !program.starts_with(magic) {
                return Err(format!(
                    "le fichier du zip ne ressemble pas à un programme {}",
                    if magic == b"MZ" { "Windows" } else { "Linux" }
                ));
            }
            return Ok(program);
        }
    }
    Err(format!("{program_name} n'est pas dans le zip"))
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| PROGRAM.into());
    path.with_file_name(format!("{name}{suffix}"))
}

/// Où va l'ancienne version : `.old` (gardée : c'est la version précédente, pour y revenir) ; pour une réinstallation, `.reinstall`
/// (la même version : supprimée au lancement suivant, sans toucher à la vraie version précédente).
fn aside_suffix(keep_previous: bool) -> &'static str {
    if keep_previous {
        ".old"
    } else {
        ".reinstall"
    }
}

/// Supprime d'abord, explicitement, l'ancienne copie laissée par la mise à jour d'avant (R13) : verrouillée (veilleur pas fini, analyse
/// de l'antivirus), la mise à jour s'arrête avec un message clair et rien n'est remplacé.
fn clear_aside(old: &Path) -> Result<(), String> {
    let Ok(meta) = std::fs::symlink_metadata(old) else { return Ok(()) };
    let removed = if meta.is_dir() { std::fs::remove_dir_all(old) } else { std::fs::remove_file(old) };
    removed.map_err(|e| {
        format!(
            "l'ancienne version laissée par la mise à jour précédente ({}) ne peut pas être supprimée ({e}) : elle est peut-être encore utilisée ou analysée ; réessaie dans une minute",
            old.display()
        )
    })
}

/// Un renommage de l'échange, réessayé sous Windows (R13) : un antivirus peut tenir ouvert le fichier qu'on vient d'écrire. Délai croissant,
/// quelques secondes en tout ; ailleurs, un seul essai.
fn rename_retried(from: &Path, to: &Path) -> std::io::Result<()> {
    let attempts = if cfg!(windows) { 8 } else { 1 };
    watcher::rename_retry(&SystemClock::default(), attempts, Duration::from_millis(250), || std::fs::rename(from, to), |_, _| {})
}

/// Remplace le programme : Windows interdit d'écraser un exécutable en cours, mais permet de le renommer. L'ancien devient
/// `scriibe.exe.old` (gardé : la version précédente) ; si quelque chose échoue, l'ancien est remis en place.
fn replace_program(current: &Path, program: &[u8], keep_previous: bool) -> Result<(), String> {
    let (fresh, old) = (sibling(current, ".new"), sibling(current, aside_suffix(keep_previous)));
    let folder = current.parent().map(|p| p.display().to_string()).unwrap_or_default();
    std::fs::File::create(&fresh)
        .and_then(|mut f| f.write_all(program).and_then(|()| f.flush()).and_then(|()| f.sync_all()))
        .map_err(|e| format!("écriture impossible dans {folder} ({e}) : place Scriibe dans un dossier où tu peux écrire"))?;
    // Linux : le programme écrit doit pouvoir s'exécuter.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o755));
    }
    if let Err(e) = clear_aside(&old) {
        let _ = std::fs::remove_file(&fresh);
        return Err(e);
    }
    if let Err(e) = rename_retried(current, &old) {
        let _ = std::fs::remove_file(&fresh);
        return Err(format!("l'ancienne version ne peut pas être renommée ({e})"));
    }
    if let Err(e) = rename_retried(&fresh, current) {
        let _ = rename_retried(&old, current);
        let _ = std::fs::remove_file(&fresh);
        return Err(format!("la nouvelle version ne peut pas être mise en place ({e}) ; l'ancienne est remise"));
    }
    // Sans `fsync` du dossier, une coupure de courant peut perdre les renommages (R11).
    watcher::fsync_parent(current);
    Ok(())
}

/// `Scriibe.app` d'après l'emplacement du programme (`…/Scriibe.app/Contents/MacOS/Scriibe`) ; `None` hors d'une application (`cargo run`).
pub fn app_bundle() -> Option<PathBuf> {
    let current = std::env::current_exe().ok()?;
    bundle_of(&current)
}

fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let bundle = exe.parent()?.parent()?.parent()?;
    let is_app = bundle.extension().is_some_and(|e| e == "app") && exe.ends_with(MAC_PROGRAM);
    is_app.then(|| bundle.to_path_buf())
}

/// Lance un outil du système et renvoie sa sortie d'erreur s'il échoue.
pub(crate) fn run_tool(program: &str, args: &[&Path]) -> Result<(), String> {
    run_tool_args(program, &args.iter().map(|a| a.as_os_str()).collect::<Vec<_>>())
}

fn run_tool_args(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let output = std::process::Command::new(program).args(args).output().map_err(|e| format!("{program} introuvable ({e})"))?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Err(format!("{program} a échoué : {}", said.trim().chars().take(200).collect::<String>()))
}

/// Décompresse le zip de la Release (par `ditto`, l'outil de macOS qui l'a fabriqué : liens, droits et signature intacts) dans `stage`
/// et vérifie que `Scriibe.app` y est, complète et correctement signée. Renvoie son emplacement.
fn unpack_app(zip_bytes: &[u8], stage: &Path) -> Result<PathBuf, String> {
    let zip = stage.join("release.zip");
    std::fs::write(&zip, zip_bytes).map_err(|e| format!("écriture impossible dans {} ({e})", stage.display()))?;
    run_tool("/usr/bin/ditto", &[Path::new("-x"), Path::new("-k"), &zip, stage])?;
    let app = stage.join("Scriibe.app");
    if !app.join(MAC_PROGRAM).is_file() {
        return Err("Scriibe.app n'est pas dans le zip".into());
    }
    let plist = std::fs::read_to_string(app.join("Contents/Info.plist")).unwrap_or_default();
    if !plist.contains(MAC_BUNDLE_ID) {
        return Err("le zip ne contient pas Scriibe".into());
    }
    run_tool("/usr/bin/codesign", &[Path::new("--verify"), Path::new("--deep"), Path::new("--strict"), &app])
        .map_err(|e| format!("la signature de la nouvelle version n'est pas valide ({e})"))?;
    Ok(app)
}

/// Met `fresh` à la place de `bundle` : l'ancienne application devient `Scriibe.app.old` (gardée : la version précédente ; ne pas la
/// supprimer) et, si quelque chose échoue, elle est remise en place. macOS laisse renommer une application qui tourne.
fn swap_bundle(bundle: &Path, fresh: &Path, keep_previous: bool) -> Result<(), String> {
    let old = sibling(bundle, aside_suffix(keep_previous));
    clear_aside(&old)?;
    if let Err(e) = rename_retried(bundle, &old) {
        return Err(format!("l'ancienne version ne peut pas être renommée ({e})"));
    }
    if let Err(e) = rename_retried(fresh, bundle) {
        let _ = rename_retried(&old, bundle);
        return Err(format!("la nouvelle version ne peut pas être mise en place ({e}) ; l'ancienne est remise"));
    }
    watcher::fsync_parent(bundle);
    Ok(())
}

/// Installe la Release sur Mac : décompressée à côté de `Scriibe.app` (même disque, donc un simple renommage), vérifiée (dont
/// `check_signer(nouvelle, installée)`, R25), puis échangée.
fn install_app(
    exe: &Path,
    zip_bytes: &[u8],
    keep_previous: bool,
    check_signer: &dyn Fn(&Path, &Path) -> Result<(), String>,
) -> Result<(), String> {
    let bundle = bundle_of(exe).ok_or("Scriibe ne tourne pas depuis Scriibe.app : rien à remplacer")?;
    let folder = bundle.parent().ok_or("emplacement de Scriibe.app inconnu")?;
    let stage = folder.join(".Scriibe-mise-a-jour");
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir(&stage)
        .map_err(|e| format!("écriture impossible dans {} ({e}) : place Scriibe.app dans le dossier Applications", folder.display()))?;
    let outcome = unpack_app(zip_bytes, &stage).and_then(|fresh| {
        check_signer(&fresh, &bundle)?;
        swap_bundle(&bundle, &fresh, keep_previous)
    });
    let _ = std::fs::remove_dir_all(&stage);
    outcome
}

/// Au lancement : supprime ce qu'une mise à jour a laissé de provisoire (copie d'une réinstallation, fichier à moitié écrit). L'ancienne
/// version (`.old`) **reste** : c'est la version précédente, où l'on peut revenir (`version-precedente.json`). Les anciens programmes
/// tournent encore quelques secondes (le temps qu'ils s'arrêtent), donc on réessaie un peu, sans rien bloquer.
pub fn remove_leftovers() {
    let Ok(current) = std::env::current_exe() else { return };
    let program = bundle_of(&current).unwrap_or(current);
    let leftovers: Vec<PathBuf> =
        [".reinstall", ".new", watcher::RETURN_SUFFIX].iter().map(|s| sibling(&program, s)).filter(|p| p.exists()).collect();
    if leftovers.is_empty() {
        return;
    }
    let _ = std::thread::Builder::new().name("scriibe-nettoyage".into()).spawn(move || {
        for path in leftovers {
            for _ in 0..15 {
                if std::fs::remove_file(&path).is_ok() || std::fs::remove_dir_all(&path).is_ok() || !path.exists() {
                    break;
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    });
}

/// Ce qu'une installation a besoin de savoir de la mise à jour : où sont les données, quelle version arrive, et pour quoi faire.
struct Swap<'a> {
    data: &'a Path,
    to: &'a str,
    purpose: Purpose,
    /// Le schéma des réglages de la nouvelle version n'est pas celui de l'ancienne : le veilleur restaure l'instantané s'il doit revenir.
    schema_change: bool,
    /// « Revenir à » avec les réglages de l'instantané de ce nom : programmé après l'échange, appliqué par la version visée à son lancement.
    restore: Option<&'a str>,
}

/// Comment le programme se relance après l'échange.
#[derive(Debug, Clone, PartialEq)]
pub enum Relaunch {
    /// Réinstallation (même version, même schéma) : la nouvelle est lancée directement.
    Plain,
    /// Mise à jour : l'ancienne version, lancée depuis son fichier mis de côté, surveille la nouvelle (`scriibe veiller-mise-a-jour`).
    Watched { watcher: PathBuf },
    /// Retour à la version précédente (« Revenir ») : l'ancienne version est remise en place ; c'est elle qu'il faut lancer. Le programme
    /// qui tourne a été renommé (`.retour`) : on ne le relance pas.
    Revert { launch: PathBuf },
}

/// Le nom de l'instantané et la marque de version : pris par l'ancienne version, juste avant l'échange (R9). Un échec arrête la mise à jour :
/// sans instantané, un retour en arrière pourrait laisser des réglages que la version d'avant ne lit pas.
fn take_snapshot(swap: &Swap) -> Result<Option<String>, String> {
    use scriibe_platform::snapshots::{self, Mark};
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let taken = snapshots::take(swap.data, current_version(), swap.to, &stamp)?;
    let name = taken.map(|s| s.name);
    let mark = Mark { version: current_version().into(), to: Some(swap.to.into()), snapshot: name.clone() };
    // Sans la marque, la nouvelle version contrôlera elle-même l'instantané au lancement.
    let _ = snapshots::write_mark(swap.data, &mark);
    Ok(name)
}

/// `mise-a-jour.json` (phase « attente ») : où sont les deux programmes, pour que le veilleur puisse constater, arrêter et remettre en place.
fn begin_watch(swap: &Swap, programme: &Path, previous: &Path, snapshot: Option<String>) -> std::io::Result<()> {
    use scriibe_platform::pending_update::{self, Places};
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let places = Places { program: programme.display().to_string(), previous: previous.display().to_string() };
    pending_update::begin(swap.data, current_version(), swap.to, places, swap.schema_change, snapshot, now).map(|_| ())
}

/// Écrit l'état de la surveillance. Sans lui le veilleur n'aurait rien à surveiller (il se lancerait, ne trouverait pas de mise à jour en
/// attente et s'arrêterait) : on retombe alors sur une relance simple de la nouvelle version, dite au journal.
fn watched_or_plain(
    swap: &Swap,
    programme: &Path,
    previous: &Path,
    snapshot: Option<String>,
    log: &Arc<dyn Log>,
    watcher: PathBuf,
) -> Relaunch {
    match begin_watch(swap, programme, previous, snapshot) {
        Ok(()) => Relaunch::Watched { watcher },
        Err(e) => {
            log.write(&format!(
                "mise à jour: {} non écrit ({e}) : la nouvelle version ne sera pas surveillée, relance simple",
                scriibe_platform::pending_update::FILE
            ));
            Relaunch::Plain
        }
    }
}

/// Le veilleur (et « Revenir ») remet l'état d'avant l'échange quand ce drapeau est vrai. Le schéma est comparé à celui que cette version
/// écrit ; un manifeste sans numéro de schéma est traité comme « a changé ». Une restauration d'instantané choisie le rend vrai aussi, même
/// à schéma égal : la 0.14.0 (plancher des retours) efface `restaurationProgrammee` à son premier démarrage, mais garde `schemaChange`
/// (relecture du lot 2, I2 et M1).
fn settings_change(manifest_schema: Option<u64>, restoring: bool) -> bool {
    restoring || manifest_schema.is_none_or(|schema| schema != scriibe_core::settings::SETTINGS_SCHEMA)
}

/// Un retour à une version plus ancienne (choisie dans la liste) quitte la version qui tournait, comme « Revenir » : elle est notée quittée
/// (et non refusée : elle n'a pas échoué), sinon la vérification automatique la reproposerait au lancement suivant.
fn refuse_version_left(swap: &Swap, log: &Arc<dyn Log>) {
    if swap.purpose != Purpose::GoBack {
        return;
    }
    if let Err(e) = scriibe_platform::pending_update::leave(swap.data, current_version()) {
        log.write(&format!("retour: version {} non notée comme quittée ({e})", current_version()));
    }
}

/// « Revenir à » avec les réglages de l'instantané (D4) : la restauration est programmée (`.restauration/`, même mécanisme que la sauvegarde
/// manuelle). La version visée l'applique à son premier lancement, avant toute lecture : elle copie d'abord l'état courant dans
/// `avant-import-<date>/`. L'état d'avant le retour est de toute façon dans l'instantané pris juste avant l'échange (`take_snapshot`), que
/// le veilleur remet si la version visée ne démarre pas.
///
/// Lot 2, M8 : préparée **avant** l'échange. Un échec arrête l'installation et s'affiche dans la page (« Échec : … »), au lieu d'une
/// version installée sans les réglages demandés et d'un mot au seul journal. Rend vrai si une restauration est préparée : à annuler
/// (`cancel_chosen_restore`) si l'échange échoue, à noter pour le veilleur (`note_chosen_restore`) s'il réussit.
fn stage_chosen_restore(swap: &Swap, log: &Arc<dyn Log>) -> Result<bool, String> {
    let Some(name) = swap.restore.filter(|_| swap.purpose == Purpose::GoBack) else { return Ok(false) };
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    scriibe_platform::snapshots::stage_restore(swap.data, name, &stamp).map_err(|e| {
        format!("les réglages de l'instantané {name} ne peuvent pas être préparés ({e}) : rien n'est installé ; réessaie, ou garde tes réglages actuels")
    })?;
    log.write(&format!("retour: restauration des réglages de l'instantané {name} programmée (état actuel copié avant)"));
    Ok(true)
}

/// L'échange a échoué : la restauration préparée ne doit pas s'appliquer au prochain lancement de la version qui reste.
fn cancel_chosen_restore(swap: &Swap, staged: bool, log: &Arc<dyn Log>) {
    if !staged {
        return;
    }
    match scriibe_platform::snapshots::unstage_restore(swap.data) {
        Ok(()) => log.write("retour: échange raté, restauration des réglages annulée"),
        Err(e) => log.write(&format!("retour: échange raté, restauration des réglages non annulée ({e})")),
    }
}

fn note_chosen_restore(swap: &Swap, staged: bool, log: &Arc<dyn Log>) {
    if staged {
        if let Err(e) = scriibe_platform::pending_update::mark_restore_staged(swap.data) {
            log.write(&format!("retour: restauration non notée pour le veilleur ({e})"));
        }
    }
}

/// Les choix de réglages d'un retour vers `latest` (D4) : `None` hors d'un « revenir à » vérifié.
pub fn return_settings(data: &Path, latest: &Latest) -> Option<scriibe_platform::snapshots::ReturnOptions> {
    if latest.purpose != Purpose::GoBack {
        return None;
    }
    let schema = latest.settings_schema?;
    Some(scriibe_platform::snapshots::return_options(data, &latest.version, schema, scriibe_core::settings::SETTINGS_SCHEMA))
}

/// Le nom de l'instantané à reprendre d'après ce que la page demande : « keep » (réglages actuels), « snapshot » (ceux de l'instantané), ou
/// rien (le choix proposé par défaut). « snapshot » sans instantané est refusé.
pub fn choose_restore(options: &scriibe_platform::snapshots::ReturnOptions, requested: Option<&str>) -> Result<Option<String>, String> {
    use scriibe_platform::snapshots::SettingsChoice::{FromSnapshot, Keep};
    let choice = match requested {
        None => options.default,
        Some("keep") => Keep,
        Some("snapshot") => FromSnapshot,
        Some(other) => return Err(format!("choix de réglages inconnu : « {other} »")),
    };
    match (choice, &options.snapshot) {
        (Keep, _) => Ok(None),
        (FromSnapshot, Some(snapshot)) => Ok(Some(snapshot.name.clone())),
        (FromSnapshot, None) => {
            Err("aucun instantané de réglages n'existe pour cette version : seuls les réglages actuels peuvent être gardés".into())
        }
    }
}

/// Ce que la page montre pour choisir les réglages au retour : le choix proposé, si la version visée sait lire les réglages actuels (sinon
/// elle les montrerait en lecture seule : la page le dit, avec la date de l'instantané) et l'instantané que l'on peut reprendre.
pub fn settings_json(options: &scriibe_platform::snapshots::ReturnOptions) -> Value {
    use scriibe_platform::snapshots::SettingsChoice;
    json!({
        "default": if options.default == SettingsChoice::FromSnapshot { "snapshot" } else { "keep" },
        "targetReadsCurrent": options.target_reads_current,
        "snapshot": options.snapshot.as_ref().map(|s| json!({"name": s.name, "date": s.date, "from": s.from, "to": s.to})),
    })
}

/// `version-precedente.json` (R21) : la version qui vient d'être mise de côté, sa somme SHA-256 et la date, pour proposer « Revenir à … »
/// sans exécuter le programme de côté. Écrit dans le dossier de données (le dossier des applications reste propre).
fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn record_previous(data: &Path, previous: &Path) {
    let Ok(bytes) = std::fs::read(previous) else { return };
    let sum = sha256_hex(&bytes);
    let text = serde_json::to_string_pretty(&serde_json::json!({
        "version": current_version(),
        "sha256": sum,
        "date": chrono::Utc::now().format("%Y-%m-%d").to_string(),
        "path": previous.display().to_string(),
    }));
    if let Ok(text) = text {
        let _ = std::fs::create_dir_all(data);
        let _ = std::fs::write(data.join(PREVIOUS_VERSION_FILE), text);
    }
}

pub const PREVIOUS_VERSION_FILE: &str = "version-precedente.json";

/// La version gardée de côté, telle que `version-precedente.json` la décrit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Previous {
    pub version: String,
    sha256: String,
    path: PathBuf,
}

fn read_previous(data: &Path) -> Option<Previous> {
    let value: Value = serde_json::from_str(&std::fs::read_to_string(data.join(PREVIOUS_VERSION_FILE)).ok()?).ok()?;
    Some(Previous {
        version: value["version"].as_str()?.to_string(),
        sha256: value["sha256"].as_str()?.to_string(),
        path: PathBuf::from(value["path"].as_str()?),
    })
}

/// Où est le programme (Windows, Linux) ou `Scriibe.app` (Mac) qui tourne, et à quoi reviendrait « Revenir ». `None` : lancée depuis la version
/// mise de côté (veilleur), hors de `Scriibe.app` (`cargo run`) ou programme inconnu.
fn revert_target() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(target_os = "macos") {
        return bundle_of(&exe);
    }
    (original_program(exe.clone()) == exe).then_some(exe)
}

/// La version précédente qu'on peut remettre : `version-precedente.json` la décrit et son fichier est là, à la place voulue.
pub fn previous_version(data: &Path) -> Option<Previous> {
    previous_at(data, &revert_target()?)
}

fn previous_at(data: &Path, target: &Path) -> Option<Previous> {
    let info = read_previous(data)?;
    let aside = sibling(target, ".old");
    let program = if is_bundle(target) { aside.join(MAC_PROGRAM) } else { aside };
    (info.path == program && program.is_file()).then_some(info)
}

fn is_bundle(target: &Path) -> bool {
    target.extension().is_some_and(|e| e == "app")
}

/// « Revenir à la version précédente » : remet la version gardée (`.old`) à la place de celle qui tourne, qui est mise de côté (`.retour`,
/// supprimée au lancement suivant). Contrôle d'abord la somme du fichier gardé. Restaure l'instantané des réglages **seulement si** le schéma
/// avait changé à cette mise à jour (même règle que le veilleur), note la version quittée comme refusée (elle ne sera plus proposée toute
/// seule) et oublie `version-precedente.json`. Rend ce qu'il faut lancer ; l'appelant arrête alors ce programme.
pub fn revert(data: &Path, log: &dyn Log) -> Result<Relaunch, String> {
    let target = revert_target()
        .ok_or("Scriibe ne tourne pas depuis son emplacement d'installation (ou depuis la version mise de côté) : rien à remettre")?;
    let version = previous_at(data, &target).map(|p| p.version);
    let relaunch = revert_with(data, &target, current_version(), log, &verify_kept_app)?;
    // Ses moteurs aussi (lot 3) : la version remise ne tourne pas avec ceux de la version quittée.
    if let (Some(engines), Some(version)) = (scriibe_engines::engines_folder(), version) {
        engine_update::restore_for(&engines, &version, log);
    }
    Ok(relaunch)
}

/// Mac : la somme SHA-256 ne porte que sur l'exécutable ; l'application mise de côté est aussi contrôlée en entier (signature, ressources)
/// avant d'être remise en place. Ailleurs, rien de plus que la somme.
fn verify_kept_app(app: &Path) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Ok(());
    }
    run_tool("/usr/bin/codesign", &[Path::new("--verify"), Path::new("--deep"), Path::new("--strict"), app]).map_err(|e| {
        format!(
            "la version précédente ({}) n'a plus une signature valide ({e}) : elle n'est pas remise. Réinstalle-la à la main",
            app.display()
        )
    })
}

#[cfg(test)]
fn revert_at(data: &Path, target: &Path, running: &str, log: &dyn Log) -> Result<Relaunch, String> {
    revert_with(data, target, running, log, &|_| Ok(()))
}

fn revert_with(
    data: &Path,
    target: &Path,
    running: &str,
    log: &dyn Log,
    verify_app: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<Relaunch, String> {
    let info = previous_at(data, target)
        .ok_or("aucune version précédente n'est gardée : réinstalle-la à la main (guide d'installation, « réparer à la main »)")?;
    let previous = sibling(target, ".old");
    let program = if is_bundle(target) { previous.join(MAC_PROGRAM) } else { previous.clone() };
    let bytes = std::fs::read(&program).map_err(|e| format!("la version précédente ({}) ne se lit pas ({e})", program.display()))?;
    if sha256_hex(&bytes) != info.sha256 {
        return Err(format!(
            "la version précédente ({}) n'est plus celle qui a été mise de côté (somme différente) : elle n'est pas remise. Réinstalle-la à la main",
            program.display()
        ));
    }
    drop(bytes);
    if is_bundle(target) {
        verify_app(&previous)?;
    }
    log.write(&format!("retour: de la version {running} à la version {} demandé et confirmé", info.version));
    let aside = sibling(target, watcher::RETURN_SUFFIX);
    clear_aside(&aside)?;
    if let Err(e) = rename_retried(target, &aside) {
        return Err(format!("la version {running} ne peut pas être mise de côté ({e}) : rien n'a changé"));
    }
    if let Err(e) = rename_retried(&previous, target) {
        let _ = rename_retried(&aside, target);
        return Err(format!("la version {} ne peut pas être remise en place ({e}) : la version {running} reste installée", info.version));
    }
    watcher::fsync_parent(target);
    // Les réglages : si le schéma a changé à cette mise à jour, l'ancienne version ne lirait pas ce que la nouvelle a écrit.
    if let Some(waiting) = scriibe_platform::pending_update::read(data).filter(|p| p.to == running && p.schema_change) {
        if let Some(snapshot) = waiting.snapshot {
            let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
            match scriibe_platform::snapshots::stage_restore(data, &snapshot, &stamp) {
                Ok(()) => log.write(&format!("retour: restauration des réglages programmée ({snapshot})")),
                Err(e) => {
                    log.write(&format!("retour: restauration des réglages impossible ({e}) ; l'ancienne version les lira en lecture seule"))
                }
            }
        }
    }
    if let Err(e) = scriibe_platform::pending_update::leave(data, running) {
        log.write(&format!("retour: version {running} non notée comme quittée ({e})"));
    }
    let _ = std::fs::remove_file(data.join(PREVIOUS_VERSION_FILE));
    log.write(&format!("retour: la version {} est remise en place, la version {running} est mise de côté", info.version));
    Ok(Relaunch::Revert { launch: target.to_path_buf() })
}

/// Lance la version remise en place. Mac : par `open`, comme un double-clic (macOS lui rattache ses autorisations), une fois `wait_pid` fini
/// (`open` réactiverait sinon l'instance qui s'en va) ; ailleurs, le programme lui-même.
pub fn launch_reverted(launch: &Path, wait_pid: u32) -> std::io::Result<()> {
    if is_bundle(launch) {
        let script = MAC_RELAUNCH;
        return std::process::Command::new("/bin/sh").args(["-c", script, "sh", &wait_pid.to_string()]).arg(launch).spawn().map(|_| ());
    }
    std::process::Command::new(launch).arg(crate::commands::RESTARTED).spawn().map(|_| ())
}

/// Contrôle le fichier téléchargé contre le manifeste (taille, SHA-256), **puis seulement** le décompresse et l'installe.
fn install_checked(
    current: &Path,
    zip: &[u8],
    file: &AppFile,
    platform: Platform,
    signer_changed: bool,
    log: &Arc<dyn Log>,
    swap: &Swap,
) -> Result<Relaunch, String> {
    manifest::check_file(zip, file).map_err(|e| e.to_string())?;
    // Une réinstallation (même version) ne change rien aux données et ne touche pas à la version précédente.
    let keep_previous = swap.purpose != Purpose::Reinstall;
    let snapshot = if keep_previous { take_snapshot(swap)? } else { None };
    let staged = stage_chosen_restore(swap, log)?;
    if platform != Platform::Mac {
        extract_program_for(zip, platform)
            .and_then(|program| replace_program(current, &program, keep_previous))
            .inspect_err(|_| cancel_chosen_restore(swap, staged, log))?;
        if !keep_previous {
            return Ok(Relaunch::Plain);
        }
        let previous = sibling(current, ".old");
        record_previous(swap.data, &previous);
        let relaunch = watched_or_plain(swap, current, &previous, snapshot, log, previous.clone());
        refuse_version_left(swap, log);
        note_chosen_restore(swap, staged, log);
        return Ok(relaunch);
    }
    let expected = file.signer.clone().unwrap_or_default();
    if signer_changed {
        log.write("mise à jour: certificat de signature différent de la version installée (annoncé et confirmé)");
    }
    install_app(current, zip, keep_previous, &|fresh, installed| check_mac_signer(fresh, installed, &expected, signer_changed))
        .inspect_err(|_| cancel_chosen_restore(swap, staged, log))?;
    let Some(bundle) = bundle_of(current).filter(|_| keep_previous) else { return Ok(Relaunch::Plain) };
    let previous = sibling(&bundle, ".old");
    record_previous(swap.data, &previous.join(MAC_PROGRAM));
    let relaunch = watched_or_plain(swap, &bundle, &previous, snapshot, log, previous.join(MAC_PROGRAM));
    refuse_version_left(swap, log);
    note_chosen_restore(swap, staged, log);
    Ok(relaunch)
}

/// L'étape des moteurs (lot 3) : télécharge, vérifie et essaie les moteurs en service de la version visée ; rend le dossier des moteurs
/// et ceux qui sont prêts à basculer. Branchée par le serveur de la page (`set_engine_step`), qui sait arrêter les moteurs en service.
pub type EngineStep = Arc<dyn Fn(&Latest) -> Result<(PathBuf, Vec<Prepared>), String> + Send + Sync>;

#[derive(Default)]
pub struct Updater {
    state: Mutex<Option<State>>,
    engine_step: Mutex<Option<EngineStep>>,
}

/// L'ordre d'une mise à jour avec moteurs (§ 4.3, R15) : (1) moteurs en service téléchargés, vérifiés, essayés ; un échec, ou le réseau
/// absent, arrête tout avant le téléchargement de l'application ; (2) application téléchargée ; (3) bascule des moteurs juste avant
/// l'échange ; (4) échange, et si l'échange échoue, la bascule est annulée.
fn run_update(
    step: Option<&EngineStep>,
    latest: &Latest,
    log: &dyn Log,
    download_app: impl FnOnce() -> Result<Vec<u8>, String>,
    install: impl FnOnce(&[u8]) -> Result<Relaunch, String>,
) -> Result<Relaunch, String> {
    let ready = match step {
        Some(step) => Some(step(latest).map_err(|e| format!("moteurs de la version {} : {e} ; rien n'est échangé", latest.version))?),
        None => None,
    };
    let zip = download_app()?;
    // Les moteurs d'avant la bascule (ou tels quels sans bascule) : ceux de la version qui s'en va.
    let before = match &ready {
        Some((engines, prepared)) if !prepared.is_empty() => {
            let undo = engine_update::switch(engines, prepared)?;
            let names: Vec<String> = prepared.iter().map(|p| format!("{} {}", p.id, p.folder)).collect();
            log.write(&format!("mise à jour: moteurs basculés ({})", names.join(", ")));
            Some((engines.clone(), undo, true))
        }
        Some((engines, _)) => Some((engines.clone(), engine_update::Undo::capture(engines), false)),
        None => None,
    };
    let relaunch = install(&zip).inspect_err(|_| {
        if let Some((engines, undo, true)) = &before {
            engine_update::undo(engines, undo.clone());
            log.write("mise à jour: échange raté, moteurs remis comme avant");
        }
    })?;
    // « Revenir » et le veilleur remettront ces moteurs avec la version mise de côté. Une réinstallation ne met rien de côté.
    if let Some((engines, undo, _)) = before.filter(|_| latest.purpose != Purpose::Reinstall) {
        if let Err(e) = engine_update::remember(&engines, current_version(), &undo) {
            log.write(&format!("mise à jour: moteurs de la version {} non notés ({e})", current_version()));
        }
    }
    Ok(relaunch)
}

impl Updater {
    /// L'étape des moteurs, faite avant l'échange de chaque installation.
    pub fn set_engine_step(&self, step: EngineStep) {
        *lock(&self.engine_step) = Some(step);
    }

    pub fn state(&self) -> State {
        lock(&self.state).clone().unwrap_or(State::Idle)
    }

    fn set(&self, state: State) {
        *lock(&self.state) = Some(state);
    }

    /// Prend la place d'une installation ou d'un retour **sous le même verrou que l'état** (lot 2, M7) : l'état est lu et remplacé d'un
    /// seul coup, deux opérations qui remplacent le programme et la version gardée ne peuvent donc jamais se chevaucher. Rend l'état
    /// d'avant, à remettre si l'opération échoue.
    fn claim(&self, next: State) -> Result<State, Busy> {
        let mut state = lock(&self.state);
        match &*state {
            Some(State::Running { .. } | State::Installed) => Err(Busy::Installing),
            Some(State::Reverting) => Err(Busy::Reverting),
            _ => Ok(state.replace(next).unwrap_or(State::Idle)),
        }
    }

    /// « Revenir à la version précédente » : `revert` ne tourne qu'avec la place prise (aucune installation ni autre retour en cours, et
    /// aucun ne peut partir tant qu'il tourne). Réussi, la place reste prise jusqu'à la relance ; raté, l'état d'avant est remis.
    pub fn revert_exclusive(&self, revert: impl FnOnce() -> Result<Relaunch, String>) -> Result<Relaunch, String> {
        let before = self.claim(State::Reverting).map_err(|busy| match busy {
            Busy::Installing => "une installation est en cours : attends qu'elle soit finie avant de revenir à la version précédente",
            Busy::Reverting => "un retour à la version précédente est déjà en cours",
        })?;
        let outcome = revert();
        if outcome.is_err() {
            self.set(before);
        }
        outcome
    }

    /// Télécharge, vérifie (taille et SHA-256 du manifeste avant toute décompression), installe, puis appelle `restart` (qui relance le
    /// programme). Le journal reçoit la version, la taille et la source.
    pub fn start(
        self: &Arc<Self>,
        latest: Latest,
        log: Arc<dyn Log>,
        restart: impl FnOnce(Relaunch) + Send + 'static,
    ) -> Result<(), String> {
        if !can_install() {
            return Err("la mise à jour intégrée ne marche que sous Windows, sur Mac et sous Linux".into());
        }
        let purpose = latest.purpose;
        let (file, signer_changed) = match &latest.verification {
            Verification::Verified { file, signer_changed } => (file.clone(), *signer_changed),
            Verification::Unverifiable(why) => return Err(format!("version publiée, pas encore vérifiable ({why}) : rien n'est installé")),
            Verification::Manual => return Err("cette version se met à jour à la main".into()),
        };
        manifest::check_version(purpose, &latest.version, current_version()).map_err(|e| e.to_string())?;
        if purpose == Purpose::GoBack {
            manifest::check_go_back_floor(&latest.version).map_err(|e| e.to_string())?;
        }
        if latest.download_url.is_empty() {
            return Err(if cfg!(windows) {
                format!("cette version ne contient pas de fichier pour Windows ({ASSET})")
            } else if cfg!(target_os = "linux") {
                format!("cette version ne contient pas de fichier pour Linux ({LINUX_ASSET})")
            } else {
                "cette version ne contient pas de fichier pour Mac (Scriibe-…-macos.zip)".into()
            });
        }
        let current = program_path().map_err(|e| format!("emplacement du programme inconnu ({e})"))?;
        self.claim(State::Running { done: 0, total: latest.size }).map_err(|busy| match busy {
            Busy::Installing => "déjà en cours",
            Busy::Reverting => "un retour à la version précédente est en cours : rien n'est installé",
        })?;
        log.write(&format!(
            "{}: version {} ({}, {} Mo) depuis GitHub {REPO} vers {} — demandée et confirmée dans l'interface",
            match purpose {
                Purpose::Reinstall => "réinstallation",
                Purpose::GoBack => "retour à une version précédente",
                Purpose::Update => "mise à jour",
            },
            latest.version,
            latest.title,
            latest.size / 1_048_576,
            current.display()
        ));
        log_engines(&latest, log.as_ref());
        let me = Arc::clone(self);
        let step = lock(&self.engine_step).clone();
        std::thread::spawn(move || {
            let data = scriibe_platform::storage::data_folder();
            // Le schéma est comparé à celui que cette version écrit ; un manifeste sans numéro de schéma est traité comme « a changé ».
            let schema_change = settings_change(latest.settings_schema, latest.restore_snapshot.is_some());
            let swap = Swap { data: &data, to: &latest.version, purpose, schema_change, restore: latest.restore_snapshot.as_deref() };
            let outcome = run_update(
                step.as_ref(),
                &latest,
                log.as_ref(),
                || download(&latest.download_url, file.size, file.size, &|done, total| me.set(State::Running { done, total })),
                |zip| install_checked(&current, zip, &file, Platform::this(), signer_changed, &log, &swap),
            );
            match outcome {
                Ok(relaunch) => {
                    log.write("mise à jour: installée, redémarrage");
                    me.set(State::Installed);
                    // De quoi laisser la page lire « installée » avant que le programme s'arrête.
                    std::thread::sleep(Duration::from_millis(1500));
                    restart(relaunch);
                }
                Err(e) => {
                    log.write(&format!("mise à jour: échec ({e})"));
                    me.set(State::Failed(e));
                }
            }
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_relative_redirect_is_resolved_against_its_origin_and_never_leaves_https() {
        use super::resolve_location as r;
        assert_eq!(
            r("https://huggingface.co/a/b/resolve/main/m.gguf", "/api/resolve-cache/x?y=1"),
            "https://huggingface.co/api/resolve-cache/x?y=1"
        );
        assert_eq!(r("https://h.example/a/b.zip?q=1", "c.zip"), "https://h.example/a/c.zip");
        assert_eq!(r("https://h.example/a/b.zip", "//cdn.example/z"), "https://cdn.example/z");
        assert_eq!(r("https://h.example/a", "https://cdn.example/z"), "https://cdn.example/z");
        assert!(!r("https://h.example/a", "http://cdn.example/z").starts_with("https://"));
    }

    use super::*;
    use serde_json::json;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("scriibe-maj-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fake_program(tag: u8) -> Vec<u8> {
        let mut bytes = b"MZ".to_vec();
        bytes.resize(200_000, tag);
        bytes
    }

    fn zip_with(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            writer.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn the_release_gives_version_title_date_and_the_windows_zip() {
        let release = json!({"tag_name": "v0.2.0", "name": "Scriibe 0.2.0", "published_at": "2026-11-02T10:00:00Z", "assets": [
            {"name": "Scriibe-0.2.0-macos.zip", "size": 21359614, "browser_download_url": "https://github.com/x/mac.zip"},
            {"name": ASSET, "size": 18343080, "browser_download_url": "https://github.com/x/win.zip"}]});
        let latest = parse_release_for(&release, Platform::Windows).unwrap();
        assert_eq!(
            (latest.version.as_str(), latest.title.as_str(), latest.date.as_str(), latest.size, latest.download_url.as_str()),
            ("0.2.0", "Scriibe 0.2.0", "2026-11-02T10:00:00Z", 18343080, "https://github.com/x/win.zip")
        );
        let mac = parse_release_for(&release, Platform::Mac).unwrap();
        assert_eq!(
            (mac.size, mac.download_url.as_str()),
            (21359614, "https://github.com/x/mac.zip"),
            "le zip Mac, quel que soit son numéro"
        );
        assert_eq!(
            latest.available(),
            Available { version: "0.2.0".into(), title: "Scriibe 0.2.0".into(), date: "2026-11-02T10:00:00Z".into() }
        );
    }

    #[test]
    fn a_release_without_windows_zip_is_still_a_version_but_not_installable() {
        let release = json!({"tag_name": "v0.1.0", "assets": [{"name": "Scriibe-0.1.0-macos.zip", "size": 1, "browser_download_url": "https://x/m.zip"}]});
        let latest = parse_release_for(&release, Platform::Windows).unwrap();
        assert_eq!(
            (latest.version.as_str(), latest.title.as_str(), latest.size, latest.download_url.as_str()),
            ("0.1.0", "Scriibe 0.1.0", 0, "")
        );
        let windows_only = json!({"tag_name": "v0.1.0", "assets": [{"name": ASSET, "size": 1, "browser_download_url": "https://x/w.zip"}]});
        assert_eq!(
            parse_release_for(&windows_only, Platform::Mac).unwrap().download_url,
            "",
            "une Release sans zip Mac n'est pas installable sur Mac"
        );
        assert!(parse_release(&json!({})).is_err(), "pas d'étiquette");
        assert!(parse_release(&json!({"tag_name": "nightly"})).unwrap_err().contains("illisible"));
    }

    #[test]
    fn only_a_bigger_version_number_is_an_update() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("v0.10.0", "0.9.9"), "les nombres se comparent, pas les textes");
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(!is_newer("nightly", "0.1.0"));
        assert!(!is_newer("0.2", "0.1.0"));
        assert!(!is_newer("0.2.0.1", "0.1.0"));
        assert!(parse_version(current_version()).is_some(), "le numéro du programme est de la forme x.y.z");
    }

    #[test]
    fn the_program_is_taken_from_the_zip_and_checked() {
        let good = zip_with(&[("LISEZMOI.txt", b"x".to_vec()), ("scriibe.exe", fake_program(1))]);
        assert_eq!(extract_program_for(&good, Platform::Windows).unwrap(), fake_program(1));
        assert!(extract_program_for(&zip_with(&[("autre.exe", fake_program(1))]), Platform::Windows).is_err(), "pas de scriibe.exe");
        assert!(
            extract_program_for(&zip_with(&[("scriibe.exe", b"MZ".to_vec())]), Platform::Windows).unwrap_err().contains("programme"),
            "trop petit"
        );
        assert!(extract_program_for(&zip_with(&[("scriibe.exe", vec![b'x'; 200_000])]), Platform::Windows).is_err(), "pas un exécutable");
        assert!(extract_program_for(b"pas un zip", Platform::Windows).is_err());
    }

    #[test]
    fn after_the_swap_the_new_program_is_relaunched_not_the_old_one() {
        let at = |p: &str| original_program(PathBuf::from(p));
        assert_eq!(at("/home/moi/scriibe/scriibe.old"), PathBuf::from("/home/moi/scriibe/scriibe"));
        assert_eq!(at("/home/moi/scriibe/scriibe.old (deleted)"), PathBuf::from("/home/moi/scriibe/scriibe"));
        assert_eq!(at("/home/moi/scriibe/scriibe.reinstall"), PathBuf::from("/home/moi/scriibe/scriibe"));
        assert_eq!(at("/home/moi/scriibe/scriibe.reinstall (deleted)"), PathBuf::from("/home/moi/scriibe/scriibe"));
        assert_eq!(at("/home/moi/scriibe/scriibe"), PathBuf::from("/home/moi/scriibe/scriibe"));
        assert_eq!(at("C:\\scriibe\\scriibe.exe"), PathBuf::from("C:\\scriibe\\scriibe.exe"));
    }

    #[test]
    fn only_a_github_link_is_kept_as_the_release_page() {
        // Relecture du lot 1, M7 : le JSON de GitHub n'est pas signé, la page en fait un lien.
        let of = |url: &str| {
            parse_release_for(&json!({"tag_name": "v9.0.0", "html_url": url, "assets": []}), Platform::Linux).unwrap().release_url
        };
        assert_eq!(of("https://github.com/scarou/Scriibe/releases/tag/v9.0.0"), "https://github.com/scarou/Scriibe/releases/tag/v9.0.0");
        assert_eq!(of("javascript:alert(1)"), "");
        assert_eq!(of("https://autre.example/releases"), "");
    }

    #[test]
    fn the_linux_program_is_taken_from_its_zip() {
        let elf = |tag: u8| {
            let mut p = b"\x7fELF".to_vec();
            p.extend(vec![tag; 200_000]);
            p
        };
        let release = json!({"tag_name": "v0.3.0", "assets": [
            {"name": ASSET, "size": 1, "browser_download_url": "https://x/w.zip"},
            {"name": LINUX_ASSET, "size": 19, "browser_download_url": "https://x/l.zip"}]});
        assert_eq!(parse_release_for(&release, Platform::Linux).unwrap().download_url, "https://x/l.zip");
        let good = zip_with(&[("scriibe", elf(1))]);
        assert_eq!(extract_program_for(&good, Platform::Linux).unwrap(), elf(1));
        assert!(
            extract_program_for(&zip_with(&[("scriibe", fake_program(1))]), Platform::Linux).is_err(),
            "un .exe n'est pas un programme Linux"
        );
        assert!(extract_program_for(&zip_with(&[("scriibe.exe", elf(1))]), Platform::Linux).is_err(), "pas de scriibe");
    }

    #[test]
    fn the_program_is_replaced_and_the_old_one_kept_aside() {
        let dir = temp("remplace");
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(1)).unwrap();
        replace_program(&current, &fake_program(2), true).unwrap();
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2));
        assert_eq!(std::fs::read(dir.join("scriibe.exe.old")).unwrap(), fake_program(1));
        assert!(!dir.join("scriibe.exe.new").exists());
        // Une deuxième mise à jour remplace l'ancienne copie sans erreur.
        replace_program(&current, &fake_program(3), true).unwrap();
        assert_eq!(std::fs::read(dir.join("scriibe.exe.old")).unwrap(), fake_program(2));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_failed_replacement_leaves_the_current_program_untouched() {
        let dir = temp("echec");
        let current = dir.join("introuvable").join("scriibe.exe");
        assert!(replace_program(&current, &fake_program(2), true).unwrap_err().contains("écriture impossible"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_app_is_found_from_the_program_inside_it() {
        let exe = Path::new("/Users/moi/Applications/Scriibe.app/Contents/MacOS/Scriibe");
        assert_eq!(bundle_of(exe), Some(PathBuf::from("/Users/moi/Applications/Scriibe.app")));
        assert_eq!(bundle_of(Path::new("/code/Scriibe/target/release/scriibe")), None, "cargo run : pas d'application à remplacer");
        assert_eq!(bundle_of(Path::new("/Applications/Autre.app/Contents/MacOS/Scriibe")).unwrap().file_name().unwrap(), "Autre.app");
        assert_eq!(bundle_of(Path::new("/x/Dossier/Contents/MacOS/Scriibe")), None, "pas un .app");
        assert_eq!(sibling(Path::new("/a/Scriibe.app"), ".old"), Path::new("/a/Scriibe.app.old"));
    }

    fn fake_app(folder: &Path, tag: &str) -> PathBuf {
        let app = folder.join("Scriibe.app");
        std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        std::fs::write(app.join(MAC_PROGRAM), tag).unwrap();
        std::fs::write(app.join("Contents/Info.plist"), format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>Scriibe</string><key>CFBundleIdentifier</key><string>{MAC_BUNDLE_ID}</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>"#
            )).unwrap();
        app
    }

    #[test]
    fn the_app_is_replaced_and_the_old_one_kept_aside() {
        let dir = temp("app-remplace");
        let (current, fresh_dir) = (fake_app(&dir, "ancienne"), dir.join("pret"));
        let fresh = fake_app(&fresh_dir, "nouvelle");
        swap_bundle(&current, &fresh, true).unwrap();
        assert_eq!(std::fs::read_to_string(current.join(MAC_PROGRAM)).unwrap(), "nouvelle");
        assert_eq!(std::fs::read_to_string(dir.join("Scriibe.app.old").join(MAC_PROGRAM)).unwrap(), "ancienne");
        assert!(!fresh.exists());
        // Une deuxième mise à jour remplace l'ancienne copie sans erreur.
        let again = fake_app(&dir.join("encore"), "troisieme");
        swap_bundle(&current, &again, true).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("Scriibe.app.old").join(MAC_PROGRAM)).unwrap(), "nouvelle");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_failed_swap_puts_the_old_app_back() {
        let dir = temp("app-echec");
        let current = fake_app(&dir, "ancienne");
        let error = swap_bundle(&current, &dir.join("absente"), true).unwrap_err();
        assert!(error.contains("l'ancienne est remise"), "{error}");
        assert_eq!(std::fs::read_to_string(current.join(MAC_PROGRAM)).unwrap(), "ancienne");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une vraie `Scriibe.app` (signée ad hoc, comme le fait `faire_app_macos.sh` sans certificat) zippée par `ditto`, comme la Release.
    #[cfg(target_os = "macos")]
    fn signed_zip(dir: &Path, tag: &str, sign: bool) -> Vec<u8> {
        let app = fake_app(dir, tag);
        // `codesign` ne signe qu'un vrai exécutable : une copie d'un programme du système, et la marque dans les ressources.
        std::fs::copy("/usr/bin/true", app.join(MAC_PROGRAM)).unwrap();
        std::fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        std::fs::write(app.join("Contents/Resources/marque"), tag).unwrap();
        if sign {
            run_tool(
                "/usr/bin/codesign",
                &[Path::new("--force"), Path::new("--sign"), Path::new("-"), Path::new("--identifier"), Path::new(MAC_BUNDLE_ID), &app],
            )
            .unwrap();
        }
        let zip = dir.join("Scriibe.zip");
        run_tool("/usr/bin/ditto", &[Path::new("-c"), Path::new("-k"), Path::new("--keepParent"), &app, &zip]).unwrap();
        std::fs::read(zip).unwrap()
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_signed_release_replaces_the_installed_app_and_leaves_no_trace() {
        let dir = temp("app-installe");
        let installed = dir.join("Applications");
        let current = fake_app(&installed, "ancienne");
        let zip = signed_zip(&dir.join("release"), "nouvelle", true);
        install_app(&current.join(MAC_PROGRAM), &zip, true, &|_, _| Ok(())).unwrap();
        assert_eq!(std::fs::read_to_string(current.join("Contents/Resources/marque")).unwrap(), "nouvelle");
        assert_eq!(std::fs::read_to_string(installed.join("Scriibe.app.old").join(MAC_PROGRAM)).unwrap(), "ancienne");
        assert!(!installed.join(".Scriibe-mise-a-jour").exists(), "le dossier de travail est supprimé");
        run_tool("/usr/bin/codesign", &[Path::new("--verify"), Path::new("--deep"), Path::new("--strict"), &current]).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_unsigned_or_foreign_release_is_refused_and_the_app_stays() {
        let dir = temp("app-refuse");
        let installed = dir.join("Applications");
        let current = fake_app(&installed, "ancienne");
        let unsigned = signed_zip(&dir.join("sans-signature"), "nouvelle", false);
        let error = install_app(&current.join(MAC_PROGRAM), &unsigned, true, &|_, _| Ok(())).unwrap_err();
        assert!(error.contains("signature"), "{error}");
        assert!(install_app(&current.join(MAC_PROGRAM), b"pas un zip", true, &|_, _| Ok(())).is_err());
        assert_eq!(std::fs::read_to_string(current.join(MAC_PROGRAM)).unwrap(), "ancienne");
        assert!(!installed.join("Scriibe.app.old").exists() && !installed.join(".Scriibe-mise-a-jour").exists());
        assert!(install_app(&dir.join("target/release/scriibe"), &unsigned, true, &|_, _| Ok(())).unwrap_err().contains("Scriibe.app"));
        let _ = std::fs::remove_dir_all(dir);
    }

    // --- Manifeste signé : clé d'essai A des tests de `manifest.rs`.
    const KEY_A: &str = "RWQZZdFBgJCZtXeJ7zCC3EMuBAmiQyDMaMxvNH7aWpGa6eknwaOzwgqQ";
    const SIGNER: &str = "6b1bdc4fd16781f1a157c9283da99b954851b087";

    fn data(name: &str) -> Vec<u8> {
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/web/testdata").join(name)).unwrap()
    }

    fn release_9(tag: &str) -> Value {
        json!({"tag_name": tag, "html_url": "https://github.com/x/releases/tag/v9.0.0", "assets": [
            {"name": ASSET, "size": 17, "browser_download_url": "https://x/w.zip"},
            {"name": "Scriibe-9.0.0-macos.zip", "size": 17, "browser_download_url": "https://x/m.zip"},
            {"name": manifest::MANIFEST_ASSET, "size": 1, "browser_download_url": "https://x/m.json"},
            {"name": manifest::SIGNATURE_ASSET, "size": 1, "browser_download_url": "https://x/m.sig"}]})
    }

    fn checked(json_file: &str, tag: &str, platform: Platform, installed: Option<&str>) -> Latest {
        let release = release_9(tag);
        let mut latest = parse_release_for(&release, platform).unwrap();
        assert_eq!((latest.manifest_url.as_str(), latest.signature_url.as_str()), ("https://x/m.json", "https://x/m.sig"));
        let (bytes, sig) = (data(json_file), data(&format!("{json_file}.a.sig")));
        verify_release(&mut latest, Some((&bytes, &sig)), &release, platform, &[KEY_A], installed);
        latest
    }

    /// Comme `checked`, pour le système qui fait tourner le test, avec le zip de ce système dans la Release (`release_9` n'a que ceux de
    /// Windows et du Mac : le test du futur compte sur l'absence du zip Linux).
    fn checked_here(json_file: &str, tag: &str, installed: Option<&str>) -> Latest {
        let platform = Platform::this();
        let mut release = release_9(tag);
        if platform == Platform::Linux {
            release["assets"]
                .as_array_mut()
                .unwrap()
                .push(json!({"name": LINUX_ASSET, "size": 17, "browser_download_url": "https://x/l.zip"}));
        }
        let mut latest = parse_release_for(&release, platform).unwrap();
        let (bytes, sig) = (data(json_file), data(&format!("{json_file}.a.sig")));
        verify_release(&mut latest, Some((&bytes, &sig)), &release, platform, &[KEY_A], installed);
        latest
    }

    #[test]
    fn a_failed_engine_step_stops_everything_before_the_app_is_downloaded() {
        let latest = checked("good.json", "v9.0.0", Platform::Windows, None);
        let log = scriibe_engines::runtime::MemoryLog::default();
        let step: EngineStep = Arc::new(|_: &Latest| Err("llama b2 : essai raté à l'étape « démarrage » : n'a pas démarré".to_string()));
        let downloaded = std::cell::Cell::new(false);
        let installed = std::cell::Cell::new(false);
        let err = run_update(
            Some(&step),
            &latest,
            &log,
            || {
                downloaded.set(true);
                Ok(Vec::new())
            },
            |_| {
                installed.set(true);
                Ok(Relaunch::Plain)
            },
        )
        .unwrap_err();
        assert!(err.contains("rien n'est échangé") && err.contains("démarrage"), "{err}");
        assert!(!downloaded.get() && !installed.get(), "ni téléchargement ni échange de l'application");
        // Hors ligne : le téléchargement des moteurs échoue de même, avant tout.
        let offline: EngineStep = Arc::new(|_: &Latest| Err("réseau injoignable".to_string()));
        assert!(run_update(Some(&offline), &latest, &log, || panic!("pas de téléchargement"), |_| panic!("pas d'échange")).is_err());
    }

    #[test]
    fn engines_are_switched_just_before_the_swap_and_switched_back_if_it_fails() {
        let engines = temp("moteurs-bascule");
        scriibe_engines::managed::write_current(&engines, "llama", "b1-cpu").unwrap();
        let before = std::fs::read_to_string(engines.join("actuels.json")).unwrap();
        let latest = checked("good.json", "v9.0.0", Platform::Windows, None);
        let log = scriibe_engines::runtime::MemoryLog::default();
        let ready = Prepared { id: "llama".into(), folder: "b2-cpu".into(), previous: Some("b1-cpu".into()) };
        let (root, list) = (engines.clone(), vec![ready]);
        let step: EngineStep = Arc::new(move |_: &Latest| Ok((root.clone(), list.clone())));
        let seen = engines.clone();
        let failed = run_update(
            Some(&step),
            &latest,
            &log,
            || Ok(b"zip".to_vec()),
            |_| {
                let during = std::fs::read_to_string(seen.join("actuels.json")).unwrap();
                assert!(during.contains("b2-cpu"), "bascule faite avant l'échange");
                Err("échange raté".into())
            },
        );
        assert_eq!(failed, Err("échange raté".into()));
        assert_eq!(std::fs::read_to_string(engines.join("actuels.json")).unwrap(), before, "bascule annulée");
        assert_eq!(run_update(Some(&step), &latest, &log, || Ok(b"zip".to_vec()), |_| Ok(Relaunch::Plain)), Ok(Relaunch::Plain));
        assert!(std::fs::read_to_string(engines.join("actuels.json")).unwrap().contains("b2-cpu"));
        // Retour de Scriibe (« Revenir » ou veilleur) à la version qui s'en va : ses moteurs reviennent avec elle ; pas pour une autre.
        assert!(!engine_update::restore_for(&engines, "0.0.1-autre", &log));
        assert!(engine_update::restore_for(&engines, current_version(), &log));
        assert_eq!(std::fs::read_to_string(engines.join("actuels.json")).unwrap(), before, "moteurs de la version d'avant remis");
        assert!(!engines.join(engine_update::BEFORE_FILE).exists(), "remis une seule fois");
        // Une réinstallation ne met rien de côté : rien n'est noté.
        let mut again = latest.clone();
        again.purpose = Purpose::Reinstall;
        let empty: EngineStep = {
            let root = engines.clone();
            Arc::new(move |_: &Latest| Ok((root.clone(), Vec::new())))
        };
        run_update(Some(&empty), &again, &log, || Ok(b"zip".to_vec()), |_| Ok(Relaunch::Plain)).unwrap();
        assert!(!engines.join(engine_update::BEFORE_FILE).exists());
        // Mise à jour sans bascule : les moteurs actuels sont notés tels quels pour la version qui s'en va.
        run_update(Some(&empty), &latest, &log, || Ok(b"zip".to_vec()), |_| Ok(Relaunch::Plain)).unwrap();
        assert!(engine_update::restore_for(&engines, current_version(), &log));
        assert_eq!(std::fs::read_to_string(engines.join("actuels.json")).unwrap(), before);
        let _ = std::fs::remove_dir_all(engines);
    }

    #[test]
    fn unknown_engines_of_a_manifest_are_ignored_with_a_line_in_the_log() {
        let latest = checked("future.json", "v9.0.0", Platform::Windows, None);
        assert!(matches!(latest.verification, Verification::Verified { .. }), "l'application reste installable");
        assert!(latest.engines.list.is_empty());
        let log = scriibe_engines::runtime::MemoryLog::default();
        log_engines(&latest, &log);
        let lines = log.lines();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("« moteur-inconnu » ignoré")));
        // Sans `engines` (lots 1 et 2) : rien au journal.
        let plain = checked("good.json", "v9.0.0", Platform::Windows, None);
        let quiet = scriibe_engines::runtime::MemoryLog::default();
        log_engines(&plain, &quiet);
        assert!(quiet.lines().is_empty());
    }

    #[test]
    fn a_release_with_a_valid_manifest_is_installable_with_the_file_it_announces() {
        let latest = checked("good.json", "v9.0.0", Platform::Windows, None);
        let Verification::Verified { file, signer_changed } = &latest.verification else { panic!("{:?}", latest.verification) };
        assert_eq!((file.name.as_str(), file.size, *signer_changed), (ASSET, 17, false));
        assert_eq!((latest.size, latest.download_url.as_str()), (17, "https://x/w.zip"));
        // Mac : même certificat que la version installée, ou un autre (la page prévient), ou une installation sans certificat.
        let same = checked("good.json", "v9.0.0", Platform::Mac, Some(SIGNER));
        assert!(matches!(same.verification, Verification::Verified { signer_changed: false, .. }));
        let other = checked("good.json", "v9.0.0", Platform::Mac, Some("0000000000000000000000000000000000000000"));
        assert!(matches!(other.verification, Verification::Verified { signer_changed: true, .. }));
        assert!(matches!(
            checked("good.json", "v9.0.0", Platform::Mac, None).verification,
            Verification::Verified { signer_changed: true, .. }
        ));
    }

    #[test]
    fn a_release_from_the_future_stays_installable() {
        assert!(
            matches!(checked("future.json", "v9.0.0", Platform::Linux, None).verification, Verification::Unverifiable(_)),
            "pas de zip Linux dans cette Release"
        );
        assert!(matches!(checked("future.json", "v9.0.0", Platform::Windows, None).verification, Verification::Verified { .. }));
        assert_eq!(checked("format2.json", "v9.0.0", Platform::Windows, None).verification, Verification::Manual);
    }

    #[test]
    fn a_release_without_a_valid_manifest_is_reported_but_never_installable() {
        let release = release_9("v9.0.0");
        let mut missing = parse_release_for(&release, Platform::Windows).unwrap();
        verify_release(&mut missing, None, &release, Platform::Windows, &[KEY_A], None);
        assert_eq!(missing.verification, Verification::Unverifiable(ManifestError::Missing.to_string()));
        let unverifiable = |l: &Latest| matches!(l.verification, Verification::Unverifiable(_));
        assert!(unverifiable(&checked("good.json", "v9.0.1", Platform::Windows, None)), "étiquette différente du manifeste");
        assert!(unverifiable(&checked("linux-only.json", "v9.0.0", Platform::Windows, None)), "mauvais système");
        assert!(unverifiable(&checked("product.json", "v9.0.0", Platform::Windows, None)));
        let mut foreign = parse_release_for(&release, Platform::Windows).unwrap();
        verify_release(&mut foreign, Some((&data("good.json"), &data("good.json.c.sig"))), &release, Platform::Windows, &[KEY_A], None);
        assert!(unverifiable(&foreign), "clé inconnue");
        // Le fichier annoncé doit être dans la Release.
        let without_zip =
            json!({"tag_name": "v9.0.0", "assets": [{"name": "autre.zip", "size": 17, "browser_download_url": "https://x/a.zip"}]});
        let mut absent = parse_release_for(&without_zip, Platform::Windows).unwrap();
        verify_release(&mut absent, Some((&data("good.json"), &data("good.json.a.sig"))), &without_zip, Platform::Windows, &[KEY_A], None);
        assert!(unverifiable(&absent));
    }

    #[test]
    fn a_reinstall_is_refused_without_a_valid_manifest_or_for_another_version_before_any_download() {
        let updater = Arc::new(Updater::default());
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        // Release de la version installée sans manifeste : refusée, rien n'est téléchargé.
        let release = release_9("v9.0.0");
        let mut missing = parse_release_for(&release, Platform::this()).unwrap();
        missing.purpose = Purpose::Reinstall;
        verify_release(&mut missing, None, &release, Platform::this(), &[KEY_A], Some(SIGNER));
        assert!(updater.start(missing, log.clone(), |_| {}).unwrap_err().contains("pas encore vérifiable"));
        // Manifeste valide, mais d'une autre version que celle qui tourne : refusé (seule la version installée se réinstalle).
        let mut other = checked_here("good.json", "v9.0.0", Some(SIGNER));
        other.purpose = Purpose::Reinstall;
        assert!(updater.start(other, log, |_| {}).unwrap_err().contains("n'est pas la version installée"));
        assert_eq!(updater.state(), State::Idle);
        // La même version passe la règle 2 ; une version plus récente ne passe pas.
        assert_eq!(manifest::check_version(Purpose::Reinstall, current_version(), current_version()), Ok(()));
        assert!(manifest::check_version(Purpose::Reinstall, "9.0.0", current_version()).is_err());
    }

    #[test]
    fn an_unverified_or_older_release_is_refused_before_any_download() {
        let updater = Arc::new(Updater::default());
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let mut latest = checked_here("good.json", "v9.0.0", Some(SIGNER));
        latest.verification = Verification::Unverifiable("absent".into());
        assert!(updater.start(latest.clone(), log.clone(), |_| {}).unwrap_err().contains("pas encore vérifiable"));
        latest.verification = Verification::Manual;
        assert!(updater.start(latest, log.clone(), |_| {}).unwrap_err().contains("à la main"));
        let mut old = checked("old.json", "v0.0.1", Platform::Windows, None);
        old.version = "0.0.1".into();
        let error = updater.start(old, log, |_| {}).unwrap_err();
        assert!(error.contains("pas plus récente"), "{error}");
        assert_eq!(updater.state(), State::Idle);
    }

    fn app_file_for(bytes: &[u8]) -> AppFile {
        use sha2::Digest;
        AppFile { name: ASSET.into(), size: bytes.len() as u64, sha256: sha2::Sha256::digest(bytes).into(), signer: None }
    }

    #[test]
    fn the_size_and_sum_are_checked_before_the_zip_is_opened() {
        let dir = temp("manifeste-somme");
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(1)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let swap = Swap { data: &dir.join("donnees"), to: "9.0.0", purpose: Purpose::Update, schema_change: false, restore: None };
        let zip = zip_with(&[("scriibe.exe", fake_program(2))]);
        let file = app_file_for(&zip);
        let mut altered = zip.clone();
        let last = altered.len() - 1;
        altered[last] ^= 1;
        let error = install_checked(&current, &altered, &file, Platform::Windows, false, &log, &swap).unwrap_err();
        assert!(error.contains("SHA-256"), "{error}");
        let error = install_checked(&current, &zip[..zip.len() - 1], &file, Platform::Windows, false, &log, &swap).unwrap_err();
        assert!(error.contains("taille"), "{error}");
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(1), "rien n'est remplacé");
        assert!(!dir.join("scriibe.exe.new").exists() && !dir.join("scriibe.exe.old").exists(), "rien n'est décompressé ni écrit");
        install_checked(&current, &zip, &file, Platform::Windows, false, &log, &swap).unwrap();
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_update_takes_the_snapshot_first_keeps_the_old_version_and_a_reinstall_does_neither() {
        let dir = temp("instantane-echange");
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2}"#).unwrap();
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(1)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let zip = zip_with(&[("scriibe.exe", fake_program(2))]);
        let file = app_file_for(&zip);
        let swap = Swap { data: &data, to: "9.0.0", purpose: Purpose::Update, schema_change: true, restore: None };
        let relaunch = install_checked(&current, &zip, &file, Platform::Windows, false, &log, &swap).unwrap();
        // Le veilleur : l'ancienne version, depuis son fichier mis de côté ; `mise-a-jour.json` dit où sont les deux programmes.
        assert_eq!(relaunch, Relaunch::Watched { watcher: dir.join("scriibe.exe.old") });
        let waiting = scriibe_platform::pending_update::read(&data).unwrap();
        assert_eq!(waiting.phase, scriibe_platform::pending_update::Phase::Attente);
        assert_eq!((waiting.from.as_str(), waiting.to.as_str(), waiting.pid), (current_version(), "9.0.0", None));
        assert_eq!(
            (waiting.program.as_str(), waiting.previous.as_str()),
            (current.to_str().unwrap(), dir.join("scriibe.exe.old").to_str().unwrap())
        );
        assert!(waiting.schema_change && waiting.snapshot.is_some(), "le veilleur peut restaurer l'instantané");
        // Instantané pris, marque notée, ancienne version gardée et décrite.
        let snapshots = scriibe_platform::snapshots::list(&data);
        assert_eq!(snapshots.len(), 1);
        assert_eq!((snapshots[0].from.as_str(), snapshots[0].to.as_str()), (current_version(), "9.0.0"));
        let mark = scriibe_platform::snapshots::read_mark(&data).unwrap();
        assert_eq!(
            (mark.version.as_str(), mark.to.as_deref(), mark.snapshot.as_deref()),
            (current_version(), Some("9.0.0"), Some(snapshots[0].name.as_str()))
        );
        assert_eq!(std::fs::read(dir.join("scriibe.exe.old")).unwrap(), fake_program(1));
        let previous: Value = serde_json::from_str(&std::fs::read_to_string(data.join(PREVIOUS_VERSION_FILE)).unwrap()).unwrap();
        assert_eq!(previous["version"], current_version());
        assert_eq!(previous["sha256"].as_str().unwrap().len(), 64);
        // Réinstallation : pas d'instantané, `.old` et `version-precedente.json` inchangés, la copie provisoire part au lancement suivant.
        let again = zip_with(&[("scriibe.exe", fake_program(3))]);
        let reinstall = Swap { data: &data, to: "9.0.0", purpose: Purpose::Reinstall, schema_change: false, restore: None };
        let relaunch = install_checked(&current, &again, &app_file_for(&again), Platform::Windows, false, &log, &reinstall).unwrap();
        assert_eq!(relaunch, Relaunch::Plain, "une réinstallation n'a pas de veilleur");
        assert_eq!(scriibe_platform::snapshots::list(&data).len(), 1);
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(3));
        assert_eq!(std::fs::read(dir.join("scriibe.exe.old")).unwrap(), fake_program(1), "la version précédente n'est pas écrasée");
        assert_eq!(std::fs::read(dir.join("scriibe.exe.reinstall")).unwrap(), fake_program(2));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une mise à jour 1 → 9.0.0 faite pour de vrai (fichiers), de quoi essayer le retour.
    fn updated(name: &str, schema_change: bool) -> (PathBuf, PathBuf, Vec<u8>) {
        let dir = temp(name);
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2}"#).unwrap();
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(1)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let zip = zip_with(&[("scriibe.exe", fake_program(2))]);
        let swap = Swap { data: &data, to: "9.0.0", purpose: Purpose::Update, schema_change, restore: None };
        install_checked(&current, &zip, &app_file_for(&zip), Platform::Windows, false, &log, &swap).unwrap();
        (dir, current, fake_program(1))
    }

    #[test]
    fn reverting_puts_the_kept_version_back_sets_the_running_one_aside_and_refuses_it() {
        let (dir, current, old) = updated("retour-manuel", false);
        let data = dir.join("donnees");
        assert_eq!(previous_at(&data, &current).map(|p| p.version), Some(current_version().to_string()));
        let relaunch = revert_at(&data, &current, "9.0.0", &scriibe_engines::runtime::NoLog).unwrap();
        assert_eq!(relaunch, Relaunch::Revert { launch: current.clone() });
        assert_eq!(std::fs::read(&current).unwrap(), old, "l'ancienne version est à la place du programme");
        assert_eq!(std::fs::read(dir.join("scriibe.exe.retour")).unwrap(), fake_program(2), "celle qui tournait est mise de côté");
        assert!(!dir.join("scriibe.exe.old").exists() && !data.join(PREVIOUS_VERSION_FILE).exists());
        assert!(scriibe_platform::pending_update::auto_check_skips(&data, "9.0.0"), "la version quittée n'est plus proposée toute seule");
        assert!(!data.join(".restauration").exists(), "schéma inchangé : les réglages ne sont pas restaurés");
        assert!(previous_at(&data, &current).is_none(), "plus rien à remettre");
        assert!(revert_at(&data, &current, "9.0.0", &scriibe_engines::runtime::NoLog).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_update_whose_state_file_cannot_be_written_falls_back_to_a_plain_relaunch() {
        // M4 : sans `mise-a-jour.json` le veilleur n'aurait rien à surveiller ; la version est quand même installée et relancée simplement.
        let dir = temp("maj-sans-etat");
        let data = dir.join("donnees");
        // Un dossier à la place du fichier : l'écriture (renommage) échoue.
        std::fs::create_dir_all(data.join(scriibe_platform::pending_update::FILE)).unwrap();
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(1)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let zip = zip_with(&[("scriibe.exe", fake_program(2))]);
        let swap = Swap { data: &data, to: "9.0.0", purpose: Purpose::Update, schema_change: false, restore: None };
        let relaunch = install_checked(&current, &zip, &app_file_for(&zip), Platform::Windows, false, &log, &swap).unwrap();
        assert_eq!(relaunch, Relaunch::Plain);
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2), "la nouvelle version est bien en place");
        assert_eq!(std::fs::read(dir.join("scriibe.exe.old")).unwrap(), fake_program(1), "et l'ancienne gardée pour « Revenir »");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_revert_is_refused_while_an_installation_runs_or_has_just_finished() {
        // M5 (relecture du lot 1), M7 (lot 2) : le retour ne tourne même pas.
        let updater = Updater::default();
        let ran = std::cell::Cell::new(0);
        let revert = || {
            ran.set(ran.get() + 1);
            Ok(Relaunch::Plain)
        };
        updater.set(State::Running { done: 1, total: 10 });
        assert!(updater.revert_exclusive(revert).unwrap_err().contains("installation"));
        updater.set(State::Installed);
        assert!(updater.revert_exclusive(revert).is_err());
        assert_eq!(ran.get(), 0, "aucun retour n'a touché aux fichiers");
        assert_eq!(updater.state(), State::Installed, "l'installation garde sa place");
        updater.set(State::Failed("échec".into()));
        assert_eq!(updater.revert_exclusive(revert), Ok(Relaunch::Plain), "une installation échouée ne bloque plus rien");
        assert_eq!(updater.state(), State::Reverting, "réussi, le retour garde la place jusqu'à la relance");
    }

    #[test]
    fn nothing_can_install_or_revert_while_a_revert_runs() {
        // M7 (lot 2) : une vraie exclusion. Pendant que le retour tourne (dans la fermeture), une installation ou un second retour, d'une
        // autre fenêtre, est refusé ; l'ancien contrôle (lire l'état, puis agir) laissait une installation partir à ce moment-là.
        let updater = Updater::default();
        let outcome = updater.revert_exclusive(|| {
            assert_eq!(updater.claim(State::Running { done: 0, total: 10 }), Err(Busy::Reverting), "installation refusée");
            assert!(updater.revert_exclusive(|| Ok(Relaunch::Plain)).unwrap_err().contains("déjà en cours"), "second retour refusé");
            Err("version gardée introuvable".into())
        });
        assert_eq!(outcome.unwrap_err(), "version gardée introuvable");
        assert_eq!(updater.state(), State::Idle, "raté, l'état d'avant est remis");
        assert!(updater.claim(State::Running { done: 0, total: 10 }).is_ok(), "et une installation peut de nouveau partir");
        assert_eq!(updater.claim(State::Reverting), Err(Busy::Installing), "un retour ne part pas pendant l'installation");
    }

    #[test]
    fn a_chosen_prerelease_or_draft_is_refused() {
        // M9 (lot 2) : même règle que la liste (`choosable`).
        assert!(refuse_prerelease(&json!({"tag_name": "v0.24.0", "prerelease": true}), "0.24.0").unwrap_err().contains("préversion"));
        assert!(refuse_prerelease(&json!({"tag_name": "v0.24.0", "draft": true}), "0.24.0").is_err());
        assert!(refuse_prerelease(&json!({"tag_name": "v0.24.0", "prerelease": false}), "0.24.0").is_ok());
        assert!(refuse_prerelease(&json!({"tag_name": "v0.24.0"}), "0.24.0").is_ok());
    }

    #[test]
    fn a_settings_restore_that_cannot_be_prepared_stops_the_go_back_before_the_swap() {
        // M8 (lot 2) : l'instantané demandé n'existe plus ; avant, la version visée était installée sans ses réglages, dit au seul journal.
        let dir = temp("retour-reprise-ratee");
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2}"#).unwrap();
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(2)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let zip = zip_with(&[("scriibe.exe", fake_program(1))]);
        let swap =
            Swap { data: &data, to: "0.14.0", purpose: Purpose::GoBack, schema_change: true, restore: Some("0.14.0-vers-9.0.0-absent") };
        let error = install_checked(&current, &zip, &app_file_for(&zip), Platform::Windows, false, &log, &swap).unwrap_err();
        assert!(error.contains("rien n'est installé"), "{error}");
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2), "la version qui tourne reste en place");
        assert!(!dir.join("scriibe.exe.old").exists(), "rien n'a été mis de côté");
        assert!(!data.join(".restauration").exists(), "aucune restauration programmée");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_prepared_settings_restore_is_cancelled_when_the_swap_fails() {
        // M8 (lot 2) : préparée avant l'échange, elle ne doit pas s'appliquer au prochain lancement de la version qui reste.
        // Relecture du lot 2, R2 : par `install_checked`, avec un vrai instantané (la préparation réussit) et un zip sans programme
        // (l'échange échoue).
        let dir = temp("retour-reprise-annulee");
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2}"#).unwrap();
        let kept = scriibe_platform::snapshots::take(&data, "0.14.0", "9.0.0", "20261201-100000").unwrap().expect("instantané pris");
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(2)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let zip = zip_with(&[("autre.txt", b"rien".to_vec())]);
        let swap = Swap { data: &data, to: "0.14.0", purpose: Purpose::GoBack, schema_change: true, restore: Some(&kept.name) };
        assert!(stage_chosen_restore(&swap, &log).unwrap(), "la préparation réussit bien avec cet instantané");
        scriibe_platform::snapshots::unstage_restore(&data).unwrap();
        let error = install_checked(&current, &zip, &app_file_for(&zip), Platform::Windows, false, &log, &swap).unwrap_err();
        assert!(!error.contains("préparés"), "c'est l'échange qui échoue, pas la préparation : {error}");
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2), "la version qui tourne reste en place");
        assert!(!data.join(".restauration").exists(), "la restauration préparée est annulée");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn update_refusals_shown_by_the_page_are_in_the_english_and_spanish_packs() {
        // M5 (lot 2) : la page traduit les messages du programme par le pack de la langue ; un refus sans valeur s'y trouve mot pour mot.
        let updater = Updater::default();
        let mut refusals = vec![confirmed(&Mutex::new(None), "1.0.0").unwrap_err()];
        updater.set(State::Running { done: 0, total: 1 });
        refusals.push(updater.revert_exclusive(|| Ok(Relaunch::Plain)).unwrap_err());
        updater.set(State::Reverting);
        refusals.push(updater.revert_exclusive(|| Ok(Relaunch::Plain)).unwrap_err());
        let none = scriibe_platform::snapshots::ReturnOptions {
            default: scriibe_platform::snapshots::SettingsChoice::Keep,
            snapshot: None,
            target_reads_current: true,
        };
        refusals.push(choose_restore(&none, Some("snapshot")).unwrap_err());
        refusals.extend(["déjà en cours", "cette version se met à jour à la main"].map(String::from));
        refusals.push("la mise à jour intégrée ne marche que sous Windows, sur Mac et sous Linux".into());
        for code in ["en", "es"] {
            let pack: Value = serde_json::from_str(&scriibe_core::packs::text(&format!("{code}/interface.json")).unwrap()).unwrap();
            for refusal in &refusals {
                assert!(pack.get(refusal.as_str()).is_some(), "{code} : « {refusal} » sans traduction");
            }
        }
    }

    #[test]
    fn a_second_window_cannot_install_another_version_than_the_one_confirmed() {
        // M2 (lot 2) : `found` est commun aux fenêtres. La fenêtre A cherche 0.24.0, la fenêtre B choisit ensuite 0.22.0 dans la liste ;
        // A confirme 0.24.0 : refusé (avant, A installait 0.22.0 sans le savoir). B, qui a confirmé ce qu'elle voit, installe 0.22.0.
        let found = Mutex::new(None);
        assert!(confirmed(&found, "0.24.0").unwrap_err().contains("cherche d'abord"));
        *found.lock().unwrap() = Some(parse_release(&json!({"tag_name": "v0.24.0"})).unwrap());
        *found.lock().unwrap() = Some(parse_release(&json!({"tag_name": "v0.22.0"})).unwrap());
        assert!(confirmed(&found, "0.24.0").unwrap_err().contains("une autre fenêtre"));
        assert_eq!(confirmed(&found, "0.22.0").unwrap().version, "0.22.0");
        assert_eq!(confirmed(&found, "v0.22.0").unwrap().version, "0.22.0", "le « v » de l'étiquette est toléré");
    }

    #[test]
    fn a_kept_app_that_fails_the_signature_check_is_not_put_back() {
        // M3 : le contrôle vient après la somme et avant tout renommage.
        let dir = temp("retour-mac-signature");
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        let (bundle, old) = (dir.join("Scriibe.app"), dir.join("Scriibe.app.old"));
        for (app, v) in [(&bundle, 2u8), (&old, 1)] {
            std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
            std::fs::write(app.join(MAC_PROGRAM), fake_program(v)).unwrap();
        }
        record_previous(&data, &old.join(MAC_PROGRAM));
        let refuse = |_: &Path| Err::<(), String>("signature invalide".into());
        let error = revert_with(&data, &bundle, "9.0.0", &scriibe_engines::runtime::NoLog, &refuse).unwrap_err();
        assert!(error.contains("signature"), "{error}");
        assert_eq!(std::fs::read(bundle.join(MAC_PROGRAM)).unwrap(), fake_program(2), "rien n'a bougé");
        assert!(old.exists() && !dir.join("Scriibe.app.retour").exists());
        assert!(!scriibe_platform::pending_update::auto_check_skips(&data, "9.0.0"), "la version n'est pas refusée pour autant");
        assert!(data.join(PREVIOUS_VERSION_FILE).exists(), "la version gardée reste décrite");
        // Le vrai contrôle (Mac) refuse une application sans signature, et ne s'applique pas à un programme seul.
        if cfg!(target_os = "macos") {
            assert!(verify_kept_app(&old).unwrap_err().contains("signature"));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    // --- Liste des versions et « revenir à » (tâche 10).

    /// Une Release publiée dont le manifeste est vérifié d'avance (le contrôle de la signature est celui de `verify_release`, testé plus haut).
    fn verified_latest(version: &str, purpose: Purpose) -> Latest {
        let release = release_9(&format!("v{version}"));
        let mut latest = parse_release_for(&release, Platform::Windows).unwrap();
        latest.purpose = purpose;
        latest.verification =
            Verification::Verified { file: AppFile { name: ASSET.into(), size: 17, sha256: [0; 32], signer: None }, signer_changed: false };
        latest
    }

    #[test]
    fn the_list_has_only_releases_with_a_valid_manifest_from_0_14_0_newest_first() {
        let releases = json!([
            {"tag_name": "v0.15.1"}, {"tag_name": "v0.15.0"}, {"tag_name": "v0.14.2"}, {"tag_name": "v0.14.1"},
            {"tag_name": "v0.14.0"}, {"tag_name": "v0.13.9"}, {"tag_name": "v0.2.0"}, {"tag_name": "v0.15.2", "draft": true},
            {"tag_name": "v0.16.0-beta", "prerelease": true}, {"tag_name": "pas-une-version"}
        ]);
        let asked = Mutex::new(Vec::new());
        let list = choosable(&releases, "0.15.0", &|release, purpose| {
            let version = release["tag_name"].as_str().unwrap().trim_start_matches('v').to_string();
            asked.lock().unwrap().push(version.clone());
            match version.as_str() {
                // Sans manifeste valide (absent, signature fausse, autre système, format plus récent…) : absente de la liste.
                "0.14.1" => {
                    let mut latest = verified_latest(&version, purpose);
                    latest.verification = Verification::Unverifiable(ManifestError::Missing.to_string());
                    Ok(latest)
                }
                "0.14.2" => Err("GitHub injoignable".into()),
                "0.15.1" => {
                    let mut latest = verified_latest(&version, purpose);
                    latest.verification = Verification::Manual;
                    Ok(latest)
                }
                _ => Ok(verified_latest(&version, purpose)),
            }
        });
        let shown: Vec<(&str, Purpose)> = list.versions.iter().map(|l| (l.version.as_str(), l.purpose)).collect();
        assert_eq!(shown, vec![("0.15.0", Purpose::Reinstall), ("0.14.0", Purpose::GoBack)]);
        // M6 (lot 2) : la Release que le réseau n'a pas laissé lire est signalée, pas tue ; celle sans manifeste valide reste tue.
        assert_eq!(list.unreadable, vec!["0.14.2".to_string()]);
        let asked = asked.lock().unwrap();
        for never in ["0.13.9", "0.2.0", "0.15.2", "0.16.0-beta", "pas-une-version"] {
            assert!(!asked.iter().any(|v| v == never), "{never} : sa vérification n'est même pas tentée");
        }
    }

    #[test]
    fn each_release_is_asked_for_the_action_that_fits_its_place_against_the_installed_version() {
        assert_eq!(purpose_for("0.16.0", "0.15.0"), Some(Purpose::Update));
        assert_eq!(purpose_for("0.15.0", "0.15.0"), Some(Purpose::Reinstall));
        assert_eq!(purpose_for("0.14.3", "0.15.0"), Some(Purpose::GoBack));
        assert_eq!(purpose_for("0.9.0", "0.10.0"), Some(Purpose::GoBack), "les numéros se comparent en nombres, pas en texte");
        assert_eq!(purpose_for("n'importe quoi", "0.15.0"), None);
    }

    #[test]
    fn nothing_before_the_first_signed_version_can_be_chosen_or_installed() {
        assert!(manifest::check_go_back_floor("0.14.0").is_ok() && manifest::check_go_back_floor("0.14.7").is_ok());
        assert!(manifest::check_go_back_floor("0.13.99").is_err() && manifest::check_go_back_floor("0.2.0").is_err());
        // Le choix d'une telle version est refusé avant tout accès réseau.
        let error = chosen("0.13.5").unwrap_err();
        assert!(error.contains("0.14.0") && error.contains("à la main"), "{error}");
        assert!(chosen("n'importe quoi").is_err());
        // L'installation aussi : même un manifeste valide d'une version d'avant 0.14.0 ne s'installe pas.
        let updater = Arc::new(Updater::default());
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let old = verified_latest("0.13.5", Purpose::GoBack);
        let error = updater.start(old, log, |_| {}).unwrap_err();
        assert!(error.contains("0.14.0"), "{error}");
        assert_eq!(updater.state(), State::Idle);
    }

    #[test]
    fn an_older_version_is_installed_only_when_the_action_is_go_back() {
        let updater = Arc::new(Updater::default());
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        // Une version plus ancienne que celle qui tourne, présentée comme mise à jour ou comme réinstallation : refusée.
        for purpose in [Purpose::Update, Purpose::Reinstall] {
            let error = updater.start(verified_latest("0.13.0", purpose), log.clone(), |_| {}).unwrap_err();
            assert!(error.contains("version"), "{error}");
        }
        // Et « revenir à » ne monte pas : une version plus récente est refusée.
        assert!(updater.start(verified_latest("99.0.0", Purpose::GoBack), log, |_| {}).is_err());
        assert_eq!(updater.state(), State::Idle);
    }

    #[test]
    fn going_back_keeps_the_previous_version_takes_a_snapshot_and_refuses_the_version_left() {
        let dir = temp("retour-choisi");
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2}"#).unwrap();
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(2)).unwrap();
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let zip = zip_with(&[("scriibe.exe", fake_program(1))]);
        // `to` ≠ la version qui tourne (0.14.x) : sinon aucun instantané (même version).
        let swap = Swap { data: &data, to: "0.13.9", purpose: Purpose::GoBack, schema_change: true, restore: None };
        let relaunch = install_checked(&current, &zip, &app_file_for(&zip), Platform::Windows, false, &log, &swap).unwrap();
        assert_eq!(relaunch, Relaunch::Watched { watcher: dir.join("scriibe.exe.old") }, "le veilleur surveille aussi un retour");
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(1));
        assert_eq!(std::fs::read(dir.join("scriibe.exe.old")).unwrap(), fake_program(2), "la version quittée reste gardée");
        assert!(
            scriibe_platform::pending_update::auto_check_skips(&data, current_version()),
            "la version quittée n'est plus proposée toute seule"
        );
        let waiting = scriibe_platform::pending_update::read(&data).unwrap();
        assert_eq!(waiting.phase, scriibe_platform::pending_update::Phase::Attente, "la surveillance est bien en place");
        assert_eq!(
            waiting.quittees,
            vec![current_version().to_string()],
            "quittée, pas refusée : le veilleur garde son retour automatique si on la réessaie"
        );
        assert!(waiting.refusees.is_empty());
        assert!(waiting.schema_change && waiting.snapshot.is_some(), "l'état courant est sauvegardé avant l'échange (instantané)");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_chosen_restoration_counts_as_a_settings_change_even_when_the_schema_is_equal() {
        // Relecture du lot 2, I2 et M1.
        let current = scriibe_core::settings::SETTINGS_SCHEMA;
        assert!(!settings_change(Some(current), false), "même schéma, rien à reprendre : pas de changement");
        assert!(settings_change(Some(current), true), "même schéma mais « reprendre » choisi : le retour doit tout remettre");
        assert!(settings_change(Some(current + 1), false));
        assert!(settings_change(None, false), "manifeste sans schéma : traité comme changé");
    }

    // --- Réglages au retour (tâche 11, D4).

    /// Un retour vers « 0.13.9 » : l'instantané pris en la quittant (réglages d'alors), puis des réglages changés depuis, un historique et un
    /// dictionnaire que le retour ne doit pas toucher. Rend le dossier, le programme actuel et le nom de l'instantané.
    fn going_back_setup(name: &str) -> (PathBuf, PathBuf, String) {
        use scriibe_platform::snapshots;
        let dir = temp(name);
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 1, "soundVolume": 0.1}"#).unwrap();
        let taken = snapshots::take(&data, "0.13.9", "0.14.0", "20261101-100000").unwrap().unwrap();
        std::fs::write(data.join("settings.json"), r#"{"schemaVersion": 2, "soundVolume": 0.9}"#).unwrap();
        std::fs::write(data.join("history.json"), "[1,2,3]").unwrap();
        std::fs::write(data.join("dictionary.json"), r#"{"words":["nouveau"]}"#).unwrap();
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(2)).unwrap();
        (dir, current, taken.name)
    }

    fn go_back(dir: &Path, current: &Path, restore: Option<&str>, zip: &[u8], file: &AppFile) -> Result<Relaunch, String> {
        let log: Arc<dyn Log> = Arc::new(scriibe_engines::runtime::NoLog);
        let swap = Swap { data: &dir.join("donnees"), to: "0.13.9", purpose: Purpose::GoBack, schema_change: true, restore };
        install_checked(current, zip, file, Platform::Windows, false, &log, &swap)
    }

    #[test]
    fn going_back_with_the_snapshot_settings_saves_the_current_state_first_and_touches_nothing_else() {
        let (dir, current, snapshot) = going_back_setup("retour-reprendre");
        let data = dir.join("donnees");
        let zip = zip_with(&[("scriibe.exe", fake_program(1))]);
        let relaunch = go_back(&dir, &current, Some(&snapshot), &zip, &app_file_for(&zip)).unwrap();
        assert!(matches!(relaunch, Relaunch::Watched { .. }));
        // Avant l'échange : l'état courant est dans un instantané (celui que le veilleur remettrait).
        let waiting = scriibe_platform::pending_update::read(&data).unwrap();
        assert!(waiting.restore_staged, "le veilleur sait que la restauration est programmée");
        let before = waiting.snapshot.unwrap();
        assert!(std::fs::read_to_string(data.join("sauvegardes-versions").join(&before).join("settings.json")).unwrap().contains("0.9"));
        // La version visée, à son premier lancement : les réglages de l'instantané reviennent, l'état courant est copié, le reste ne bouge pas.
        let message = scriibe_platform::restore::apply_pending(&data).unwrap();
        assert!(message.contains("settings.json"), "{message}");
        assert!(std::fs::read_to_string(data.join("settings.json")).unwrap().contains("0.1"));
        let copies: Vec<_> =
            std::fs::read_dir(&data).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("avant-import-")).collect();
        assert_eq!(copies.len(), 1, "l'état courant est copié avant d'être remplacé");
        assert!(std::fs::read_to_string(copies[0].path().join("settings.json")).unwrap().contains("0.9"));
        assert_eq!(std::fs::read_to_string(data.join("history.json")).unwrap(), "[1,2,3]", "l'historique n'est jamais touché");
        assert_eq!(std::fs::read_to_string(data.join("dictionary.json")).unwrap(), r#"{"words":["nouveau"]}"#);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn going_back_keeping_the_current_settings_programs_no_restoration() {
        let (dir, current, _) = going_back_setup("retour-garder");
        let data = dir.join("donnees");
        let zip = zip_with(&[("scriibe.exe", fake_program(1))]);
        go_back(&dir, &current, None, &zip, &app_file_for(&zip)).unwrap();
        assert!(!data.join(".restauration").exists());
        assert!(!scriibe_platform::pending_update::read(&data).unwrap().restore_staged);
        assert!(scriibe_platform::restore::apply_pending(&data).is_none());
        assert!(std::fs::read_to_string(data.join("settings.json")).unwrap().contains("0.9"), "réglages actuels gardés");
        assert!(data.join("sauvegardes-versions").read_dir().unwrap().count() >= 2, "l'état courant est quand même sauvegardé");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_return_that_fails_programs_no_restoration() {
        let (dir, current, snapshot) = going_back_setup("retour-echec");
        let data = dir.join("donnees");
        let zip = zip_with(&[("scriibe.exe", fake_program(1))]);
        let other = zip_with(&[("scriibe.exe", fake_program(7))]);
        // Le fichier ne correspond pas au manifeste : refusé avant tout, rien n'est programmé pour la version qui tourne.
        assert!(go_back(&dir, &current, Some(&snapshot), &zip, &app_file_for(&other)).is_err());
        assert!(!data.join(".restauration").exists());
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_settings_choice_defaults_to_what_the_target_version_can_read_and_the_other_stays_possible() {
        use scriibe_platform::snapshots::{ReturnOptions, SettingsChoice};
        let snapshot = scriibe_platform::snapshots::Snapshot {
            name: "0.13.9-vers-0.14.0-20261101-100000".into(),
            from: "0.13.9".into(),
            to: "0.14.0".into(),
            date: "20261101-100000".into(),
            files: vec![],
        };
        let reads = ReturnOptions { default: SettingsChoice::Keep, snapshot: Some(snapshot.clone()), target_reads_current: true };
        assert_eq!(choose_restore(&reads, None), Ok(None));
        assert_eq!(choose_restore(&reads, Some("keep")), Ok(None));
        assert_eq!(choose_restore(&reads, Some("snapshot")), Ok(Some(snapshot.name.clone())), "l'autre choix reste possible");
        let cannot = ReturnOptions { default: SettingsChoice::FromSnapshot, snapshot: Some(snapshot.clone()), target_reads_current: false };
        assert_eq!(choose_restore(&cannot, None), Ok(Some(snapshot.name.clone())), "schéma plus récent : l'instantané par défaut");
        assert_eq!(choose_restore(&cannot, Some("keep")), Ok(None), "garder reste possible (lecture seule)");
        let json = settings_json(&cannot);
        assert_eq!((json["default"].as_str(), json["targetReadsCurrent"].as_bool()), (Some("snapshot"), Some(false)));
        assert_eq!(json["snapshot"]["date"], "20261101-100000", "la page dit de quand sont les réglages repris");
        // Sans instantané : garder seulement.
        let none = ReturnOptions { default: SettingsChoice::Keep, snapshot: None, target_reads_current: false };
        assert_eq!(choose_restore(&none, None), Ok(None));
        assert!(choose_restore(&none, Some("snapshot")).unwrap_err().contains("aucun instantané"));
        assert!(choose_restore(&none, Some("n'importe quoi")).is_err());
        assert!(settings_json(&none)["snapshot"].is_null());
    }

    #[test]
    fn the_settings_choice_is_only_offered_for_a_verified_return() {
        let mut older = verified_latest("0.13.9", Purpose::GoBack);
        let data = temp("choix-seulement-retour");
        assert!(return_settings(&data, &older).is_none(), "pas de schéma : manifeste pas vérifié");
        older.settings_schema = Some(1);
        let options = return_settings(&data, &older).unwrap();
        assert!(!options.target_reads_current, "schéma 1 < celui de cette version : lecture seule");
        let mut newer = verified_latest("99.0.0", Purpose::Update);
        newer.settings_schema = Some(3);
        assert!(return_settings(&data, &newer).is_none());
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn reverting_restores_the_snapshot_only_when_the_schema_changed() {
        let (dir, current, _) = updated("retour-schema", true);
        let data = dir.join("donnees");
        revert_at(&data, &current, "9.0.0", &scriibe_engines::runtime::NoLog).unwrap();
        assert!(data.join(".restauration").join("ok").exists(), "l'instantané est programmé pour le prochain lancement");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_altered_kept_version_is_not_put_back() {
        let (dir, current, _) = updated("retour-somme", false);
        let data = dir.join("donnees");
        std::fs::write(dir.join("scriibe.exe.old"), b"autre chose").unwrap();
        let error = revert_at(&data, &current, "9.0.0", &scriibe_engines::runtime::NoLog).unwrap_err();
        assert!(error.contains("somme"), "{error}");
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(2), "rien n'a bougé");
        assert!(!dir.join("scriibe.exe.retour").exists());
        // Sans version gardée : refusé aussi.
        std::fs::remove_file(dir.join("scriibe.exe.old")).unwrap();
        assert!(revert_at(&data, &current, "9.0.0", &scriibe_engines::runtime::NoLog).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_mac_layout_swaps_whole_applications() {
        let dir = temp("retour-mac");
        let data = dir.join("donnees");
        std::fs::create_dir_all(&data).unwrap();
        let (bundle, old) = (dir.join("Scriibe.app"), dir.join("Scriibe.app.old"));
        for (app, v) in [(&bundle, 2u8), (&old, 1)] {
            std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
            std::fs::write(app.join(MAC_PROGRAM), fake_program(v)).unwrap();
        }
        record_previous(&data, &old.join(MAC_PROGRAM));
        revert_at(&data, &bundle, "9.0.0", &scriibe_engines::runtime::NoLog).unwrap();
        assert_eq!(std::fs::read(bundle.join(MAC_PROGRAM)).unwrap(), fake_program(1));
        assert_eq!(std::fs::read(dir.join("Scriibe.app.retour").join(MAC_PROGRAM)).unwrap(), fake_program(2));
        assert!(!old.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    #[cfg(unix)]
    fn an_old_copy_that_cannot_be_removed_stops_the_update_with_a_clear_message() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp("old-verrouille");
        let current = dir.join("scriibe.exe");
        std::fs::write(&current, fake_program(1)).unwrap();
        let locked = dir.join("scriibe.exe.old");
        std::fs::create_dir_all(&locked).unwrap();
        std::fs::write(locked.join("dedans"), "x").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o500)).unwrap();
        let error = replace_program(&current, &fake_program(2), true).unwrap_err();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(error.contains("ne peut pas être supprimée") && error.contains("réessaie"), "{error}");
        assert_eq!(std::fs::read(&current).unwrap(), fake_program(1), "rien n'est remplacé");
        assert!(!dir.join("scriibe.exe.new").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_certificate_is_read_from_the_signing_requirement() {
        let req = r#"identifier "fr.scriibe.app" and certificate leaf = H"6B1BDC4FD16781F1A157C9283DA99B954851B087""#;
        assert_eq!(leaf_of(req).as_deref(), Some(SIGNER));
        assert_eq!(leaf_of(r#"cdhash H"0123""#), None, "signature ad hoc : pas de certificat");
        assert_eq!(leaf_of(r#"certificate leaf = H"pas-une-empreinte""#), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_not_signed_by_the_announced_certificate_is_refused_and_the_app_stays() {
        let dir = temp("app-certificat");
        let installed = dir.join("Applications");
        let current = fake_app(&installed, "ancienne");
        // Signée ad hoc : pas le certificat annoncé par le manifeste.
        let zip = signed_zip(&dir.join("release"), "nouvelle", true);
        let check = |fresh: &Path, old: &Path| check_mac_signer(fresh, old, SIGNER, false);
        let error = install_app(&current.join(MAC_PROGRAM), &zip, true, &check).unwrap_err();
        assert!(error.contains("certificat"), "{error}");
        assert_eq!(std::fs::read_to_string(current.join(MAC_PROGRAM)).unwrap(), "ancienne");
        assert!(!installed.join("Scriibe.app.old").exists() && !installed.join(".Scriibe-mise-a-jour").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// M8 : la Release de la version installée n'est lue chez GitHub qu'une fois ; un échec n'est pas gardé (le clic suivant réessaie).
    #[test]
    fn the_installed_release_is_read_once_and_a_failure_is_not_kept() {
        let cache = Mutex::new(None);
        let reads = std::cell::Cell::new(0);
        let latest = checked("good.json", "v9.0.0", Platform::Windows, None);
        let failing = cached_with(&cache, || {
            reads.set(reads.get() + 1);
            Err("réseau injoignable".to_string())
        });
        assert_eq!(failing, Err("réseau injoignable".to_string()));
        for _ in 0..3 {
            let found = cached_with(&cache, || {
                reads.set(reads.get() + 1);
                Ok(latest.clone())
            });
            assert_eq!(found.unwrap().version, latest.version);
        }
        assert_eq!(reads.get(), 2, "un échec, puis une seule lecture réussie pour les trois clics");
    }

    #[test]
    fn a_download_refuses_an_address_that_is_not_https() {
        assert!(download("http://exemple.org/scriibe.zip", 0, 0, &|_, _| {}).unwrap_err().contains("non sécurisée"));
    }
}
