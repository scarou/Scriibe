//! Accueil du premier lancement, côté serveur (premier contact, P7) : la liste de ce que « Tout installer » mettrait sur l'ordinateur
//! (nom, taille, source, total), puis l'installation de toute la liste sur **un** accord. Aucun nouveau client réseau : la résolution
//! passe par `downloads::resolve` et l'installation par `Downloads::start_sequence` (donc `engines_step::installer` pour les programmes
//! et `downloads::fetch` pour les modèles, avec la somme vérifiée à la réception, P9).
//!
//! Les identifiants viennent **de la chaîne** (table `assistant::CHAINS` et catalogue), jamais de la page : la route ne reçoit au plus que
//! l'identifiant d'une chaîne.

use super::downloads::Resolved;
use crate::assistant::{self, Chain};
use scriibe_platform::machine::MachineInfo;
use serde_json::{json, Value};
use std::path::Path;

/// Un élément de la liste.
pub struct PlanItem {
    pub id: &'static str,
    pub resolved: Resolved,
    /// Déjà sur l'ordinateur : rien à télécharger, et il ne compte pas dans le total à installer.
    pub present: bool,
}

impl PlanItem {
    /// Un programme vient du manifeste signé de la version installée (taille et SHA-256 vérifiés) ; un modèle n'est vérifié que s'il est
    /// épinglé au catalogue (révision, taille, SHA-256).
    pub fn verified(&self) -> bool {
        self.resolved.engine.is_some() || self.resolved.sha256.is_some()
    }
}

pub struct Plan {
    pub chain: &'static str,
    pub items: Vec<PlanItem>,
}

impl Plan {
    /// Ce qu'il reste à télécharger : octets des éléments absents.
    pub fn to_install_bytes(&self) -> u64 {
        self.items.iter().filter(|i| !i.present).map(|i| i.resolved.size).sum()
    }

    /// Tout ce qui sera installé est vérifié (« Tout installer » ne lance que des fichiers vérifiés).
    pub fn all_verified(&self) -> bool {
        self.items.iter().filter(|i| !i.present).all(PlanItem::verified)
    }

    pub fn to_json(&self) -> Value {
        let items: Vec<Value> = self
            .items
            .iter()
            .map(|i| {
                let label = super::catalog::item(i.id).map_or(i.id, |c| c.label);
                json!({
                    "id": i.id, "label": label, "kind": super::catalog::item(i.id).map_or("", |c| c.kind), "name": i.resolved.name,
                    "size": i.resolved.size, "source": source_of(&i.resolved.url), "present": i.present, "verified": i.verified(),
                })
            })
            .collect();
        json!({
            "ok": true, "chain": self.chain, "items": items,
            "total": self.items.iter().map(|i| i.resolved.size).sum::<u64>(), "to_install": self.to_install_bytes(),
            "all_verified": self.all_verified(),
        })
    }
}

/// D'où vient le fichier, en deux mots pour l'écran : « GitHub » (la Release de Scriibe) ou « Hugging Face ».
pub fn source_of(url: &str) -> String {
    let host = url.strip_prefix("https://").unwrap_or(url).split('/').next().unwrap_or("");
    if host == "huggingface.co" || host.ends_with(".huggingface.co") {
        "Hugging Face".into()
    } else if host == "github.com" || host.ends_with(".github.com") || host.ends_with(".githubusercontent.com") {
        "GitHub".into()
    } else {
        host.to_string()
    }
}

/// La chaîne de l'accueil : celle que la personne a choisie (`Some`), sinon la conseillée pour cette machine.
pub fn chain_for(machine: &MachineInfo, wanted: Option<&str>) -> Result<&'static Chain, String> {
    match wanted.filter(|w| !w.is_empty()) {
        Some(id) => assistant::chain(id).ok_or_else(|| "chaîne inconnue".to_string()),
        None => assistant::chain(assistant::recommended(machine)).ok_or_else(|| "chaîne inconnue".to_string()),
    }
}

/// Le fichier de cet élément est-il déjà là ? Un modèle : son fichier dans le dossier des modèles ; un programme : son exécutable dans
/// le dossier versionné du manifeste **et** la marque `.scriibe-verifie.json` que seule l'installation par Scriibe écrit. Sans marque
/// (moteur compilé à la main), le moteur n'est pas repris à l'installation (`engine_update::is_verified`) et la première dictée échoue
/// (« a été modifié depuis son installation », essai PC, constat C1) : l'Accueil le compte donc « à installer ».
pub fn is_present(resolved: &Resolved) -> bool {
    match &resolved.engine {
        Some(install) => program_ready(&resolved.dest, super::engines_step::program_name(&install.id)),
        None => resolved.dest.join(&resolved.name).exists(),
    }
}

/// Un dossier de moteur est prêt quand son programme y est et qu'une marque de vérification l'accompagne.
fn program_ready(folder: &Path, program: &str) -> bool {
    folder.join(program).exists() && folder.join(scriibe_engines::engine_update::VERIFIED_FILE).is_file()
}

/// La liste, avec la résolution et la présence données (essais : aucune requête).
pub fn build(
    chain: &'static Chain,
    ids: &[&'static str],
    resolve: &dyn Fn(&str) -> Result<Resolved, String>,
    present: &dyn Fn(&Resolved) -> bool,
) -> Result<Plan, String> {
    let mut items = Vec::new();
    for id in ids {
        let resolved = resolve(id).map_err(|e| format!("{id} : {e}"))?;
        let present = present(&resolved);
        items.push(PlanItem { id, resolved, present });
    }
    Ok(Plan { chain: chain.id, items })
}

/// La liste de cette machine, résolue (API de GitHub et de Hugging Face, ou la table épinglée), pour la chaîne demandée.
pub fn plan(machine: &MachineInfo, wanted: Option<&str>, data: &Path) -> Result<Plan, String> {
    let chain = chain_for(machine, wanted)?;
    build(chain, &assistant::catalog_needs(machine, chain), &|id| super::downloads::resolve(id, data), &is_present_or_other_model)
}

/// `is_present`, et en plus : le modèle **conseillé** (« small q8_0 », C15) est tenu pour présent quand un autre modèle Whisper est déjà
/// dans le dossier. Un modèle déjà installé reste celui qu'on utilise : rien n'est téléchargé ni remplacé d'office.
fn is_present_or_other_model(resolved: &Resolved) -> bool {
    if is_present(resolved) {
        return true;
    }
    resolved.engine.is_none()
        && resolved.name == "ggml-small-q8_0.bin"
        && std::fs::read_dir(&resolved.dest)
            .is_ok_and(|entries| entries.flatten().any(|e| scriibe_engines::whisper::is_whisper_model(&e.file_name().to_string_lossy())))
}

/// Pourquoi une demande d'installation est refusée : le code de réponse et la phrase.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal {
    pub status: u16,
    pub message: String,
}

fn refuse(status: u16, message: &str) -> Refusal {
    Refusal { status, message: message.to_string() }
}

/// « Tout installer » : **l'accord d'abord** (`confirmed: true`, sinon 400 et aucune requête : `make_plan` n'est même pas appelé), puis la
/// liste, refusée (409) si un élément à télécharger n'est pas vérifié. Rend ce qu'il faut lancer, dans l'ordre : programmes, puis
/// modèles, sans ce qui est déjà là.
pub fn installable(
    input: &Value,
    make_plan: &dyn Fn(Option<&str>) -> Result<Plan, String>,
) -> Result<(String, Vec<(String, Resolved)>), Refusal> {
    if input["confirmed"].as_bool() != Some(true) {
        return Err(refuse(400, "confirmation manquante"));
    }
    let plan = make_plan(input["chain"].as_str()).map_err(|e| Refusal { status: 502, message: e })?;
    if !plan.all_verified() {
        let unverified: Vec<&str> = plan.items.iter().filter(|i| !i.present && !i.verified()).map(|i| i.id).collect();
        return Err(Refusal {
            status: 409,
            message: format!("{} : somme de contrôle pas encore connue de Scriibe, installation refusée (Moteurs et modèles permet de les télécharger un à un)", unverified.join(", ")),
        });
    }
    let todo = plan.items.into_iter().filter(|i| !i.present).map(|i| (i.id.to_string(), i.resolved)).collect();
    Ok((plan.chain.to_string(), todo))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::path::PathBuf;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn mac(ram_gb: u64) -> MachineInfo {
        MachineInfo { physical_cores: 8, logical_cores: 8, ram_bytes: ram_gb * GIB, gpus: vec![], gpus_known: false }
    }

    fn fake(id: &str) -> Result<Resolved, String> {
        let engine = super::super::catalog::item(id).is_some_and(|i| i.kind == "program");
        let install = engine.then(|| super::super::downloads::EngineInstall {
            id: "whisper".into(),
            folder: "b1-metal".into(),
            variant: "metal".into(),
            engine: scriibe_engines::managed::ManagedEngine::new("whisper", scriibe_engines::managed::Lifecycle::Server, "b1", Vec::new()),
            url: "https://github.com/x/releases/download/v1/z.zip".into(),
            switch: true,
            upstream: false,
            default: true,
        });
        let (url, sha256) = if engine {
            ("https://github.com/x/releases/download/v1/z.zip", None)
        } else {
            ("https://huggingface.co/a/b/resolve/rev/f.bin", Some([7; 32]))
        };
        Ok(Resolved { name: format!("{id}.bin"), size: 100, url: url.into(), dest: PathBuf::from("d"), engine: install, sha256 })
    }

    fn plan_of(machine: &MachineInfo, present: &[&str]) -> Plan {
        let chain = chain_for(machine, Some("mac-apple")).unwrap();
        let ids = assistant::catalog_needs_on(machine, chain, super::super::catalog::System::Mac);
        build(chain, &ids, &fake, &|r: &Resolved| present.iter().any(|p| r.name == format!("{p}.bin"))).unwrap()
    }

    #[test]
    fn the_plan_lists_programs_then_models_with_size_source_and_total() {
        let plan = plan_of(&mac(16), &[]);
        let ids: Vec<&str> = plan.items.iter().map(|i| i.id).collect();
        assert_eq!(ids, ["whisper-server-mac", "llama-server-mac", "whisper-turbo", "gemma-4-e4b"]);
        let json = plan.to_json();
        assert_eq!((json["total"].as_u64(), json["to_install"].as_u64()), (Some(400), Some(400)));
        assert_eq!(json["items"][0]["source"], "GitHub");
        assert_eq!(json["items"][2]["source"], "Hugging Face");
        assert_eq!((json["items"][2]["name"].as_str(), json["items"][2]["size"].as_u64()), (Some("whisper-turbo.bin"), Some(100)));
        assert_eq!(json["all_verified"], true);
        assert_eq!(chain_for(&mac(16), None).map(|c| c.id), Ok(assistant::recommended(&mac(16))));
        assert_eq!(chain_for(&mac(16), Some("inconnue")).unwrap_err(), "chaîne inconnue");
    }

    #[test]
    fn what_is_already_there_is_not_installed_nor_counted() {
        let plan = plan_of(&mac(16), &["whisper-turbo"]);
        assert_eq!(plan.to_install_bytes(), 300);
        let (_, todo) = installable(&json!({"confirmed": true}), &|_| Ok(plan_of(&mac(16), &["whisper-turbo"]))).unwrap();
        assert_eq!(todo.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["whisper-server-mac", "llama-server-mac", "gemma-4-e4b"]);
    }

    /// Sans accord : 400, et la liste n'est même pas demandée (aucune requête ne part).
    #[test]
    fn without_the_accord_nothing_is_asked_and_the_answer_is_400() {
        let calls = Cell::new(0);
        let make = |_: Option<&str>| {
            calls.set(calls.get() + 1);
            Ok(plan_of(&mac(16), &[]))
        };
        for input in [json!({}), json!({"confirmed": false}), json!({"confirmed": "true"}), json!({"confirmed": 1}), Value::Null] {
            let refused = installable(&input, &make).unwrap_err();
            assert_eq!(refused, Refusal { status: 400, message: "confirmation manquante".into() }, "{input}");
        }
        assert_eq!(calls.get(), 0, "aucune résolution, donc aucune requête");
        assert!(installable(&json!({"confirmed": true}), &make).is_ok());
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn a_model_that_is_not_pinned_is_refused_and_a_failed_resolution_is_a_502() {
        let unpinned = |_: Option<&str>| {
            let chain = chain_for(&mac(16), Some("mac-apple")).unwrap();
            build(chain, &["whisper-turbo"], &|id| fake(id).map(|r| Resolved { sha256: None, ..r }), &|_| false)
        };
        let refused = installable(&json!({"confirmed": true}), &unpinned).unwrap_err();
        assert_eq!(refused.status, 409);
        assert!(refused.message.contains("whisper-turbo"), "{}", refused.message);
        let broken = installable(&json!({"confirmed": true}), &|_| Err("réseau".into())).unwrap_err();
        assert_eq!((broken.status, broken.message.as_str()), (502, "réseau"));
        // Déjà présent : un modèle non épinglé n'empêche pas l'installation du reste.
        let present = |_: Option<&str>| {
            let chain = chain_for(&mac(16), Some("mac-apple")).unwrap();
            build(chain, &["whisper-turbo"], &|id| fake(id).map(|r| Resolved { sha256: None, ..r }), &|_| true)
        };
        assert!(installable(&json!({"confirmed": true}), &present).is_ok());
    }

    /// Essai PC, constat C1 : un `whisper-server` compilé à la main, sans marque, est « à installer » ; avec la marque de Scriibe, il est là.
    #[test]
    fn an_engine_without_the_verified_mark_is_to_install_and_with_it_is_present() {
        let dir = std::env::temp_dir().join(format!("scriibe-first-launch-mark-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!program_ready(&dir, "whisper-server"), "dossier vide");
        std::fs::write(dir.join("whisper-server"), b"binaire").unwrap();
        assert!(!program_ready(&dir, "whisper-server"), "programme sans marque : compilé à la main");
        std::fs::write(dir.join(scriibe_engines::engine_update::VERIFIED_FILE), b"{}").unwrap();
        assert!(program_ready(&dir, "whisper-server"), "programme et marque : installé par Scriibe");
        std::fs::remove_file(dir.join("whisper-server")).unwrap();
        assert!(!program_ready(&dir, "whisper-server"), "marque seule : le programme manque");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// C15 : le modèle conseillé sans carte graphique n'est ni téléchargé ni substitué quand un autre modèle Whisper est déjà là ; sans
    /// aucun modèle, il est à installer ; les autres modèles gardent la règle du fichier exact.
    #[test]
    fn an_installed_whisper_model_stands_in_for_the_recommended_small_q8() {
        let dir = std::env::temp_dir().join(format!("scriibe-first-launch-q8-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let resolved =
            |name: &str| Resolved { name: name.into(), size: 1, url: String::new(), dest: dir.clone(), engine: None, sha256: None };
        let q8 = resolved("ggml-small-q8_0.bin");
        assert!(!is_present_or_other_model(&q8), "dossier vide : à installer");
        std::fs::write(dir.join("ggml-base.bin"), b"base").unwrap();
        assert!(is_present_or_other_model(&q8), "base déjà là : rien n'est téléchargé d'office");
        assert!(!is_present_or_other_model(&resolved("ggml-small.bin")), "un autre modèle garde la règle du fichier exact");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ggml-silero-v5.bin"), b"vad").unwrap();
        assert!(!is_present_or_other_model(&q8), "un modèle de détection de voix ne transcrit pas");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_source_is_named_in_two_words() {
        assert_eq!(source_of("https://huggingface.co/a/b/resolve/c/f.bin"), "Hugging Face");
        assert_eq!(source_of("https://github.com/x/y/releases/download/v1/z.zip"), "GitHub");
        assert_eq!(source_of("https://objects.githubusercontent.com/z"), "GitHub");
        assert_eq!(source_of("https://exemple.org/z"), "exemple.org");
    }
}
