//! Les packs de langue : livrés (dossier `langues/` du dépôt, embarqué comme `ui/dist`) et ajoutés (`<dossier de données>/langues/<code>/`, lus
//! au lancement par le cœur, `scriibe_core::packs`) : un dossier par langue, `langue.json` (identité),
//! `interface.json` (texte français → traduction) et `aide.md` (l'Aide, en Markdown). Le français est la clé de l'interface : `fr` n'a pas de
//! `interface.json`. Repli : une clé absente d'un pack retombe sur l'anglais, une Aide absente aussi (puis le français) ; un pack illisible
//! (identité absente ou fausse) est écarté entier.

use scriibe_core::settings::{is_language_code, UiLang, UiLanguage};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Un pack valide : son identité et la traduction de l'interface (vide pour le français).
#[derive(Debug)]
pub struct Pack {
    pub code: String,
    /// Le nom dans sa langue (« Español »).
    pub name: String,
    /// Le nom en français (« espagnol »).
    pub name_fr: String,
    pub interface: BTreeMap<String, String>,
    /// L'Aide en Markdown (`aide.md`), absente tant que la langue n'a pas la sienne.
    pub help: Option<String>,
}

/// Le dossier `langues/` est embarqué par le cœur (`scriibe_core::packs`), qui y lit aussi les signes dictés et valide les codes de langue.
fn text(path: &str) -> Option<String> {
    scriibe_core::packs::text(path)
}

/// Lit le pack du dossier `code` ; `Err` : pourquoi il est écarté.
fn read(code: &str) -> Result<Pack, String> {
    // Les paramètres de la dictée et `dictee.json` sont validés par le cœur : un pack qu'il écarte l'est ici aussi, entier.
    if let Some(why) = scriibe_core::packs::rejected().get(code) {
        return Err(why.clone());
    }
    let identity: Value = serde_json::from_str(&text(&format!("{code}/langue.json")).ok_or("langue.json absent")?)
        .map_err(|e| format!("langue.json illisible ({e})"))?;
    if identity["code"].as_str() != Some(code) {
        return Err("le code de langue.json n'est pas celui du dossier".into());
    }
    let name = |key: &str| {
        identity[key].as_str().filter(|n| !n.trim().is_empty()).map(str::to_string).ok_or(format!("langue.json : « {key} » manque"))
    };
    let mut interface = BTreeMap::new();
    if let Some(raw) = text(&format!("{code}/interface.json")) {
        let value: Map<String, Value> = serde_json::from_str(&raw).map_err(|e| format!("interface.json illisible ({e})"))?;
        for (french, translation) in value {
            let translation =
                translation.as_str().ok_or_else(|| format!("interface.json : la traduction de « {french} » n'est pas un texte"))?;
            interface.insert(french, translation.to_string());
        }
    } else if code != "fr" {
        return Err("interface.json absent".into());
    }
    // Un dossier ajouté qui porte le code d'un pack livré le complète : ses clés absentes du pack livré s'ajoutent, aucune ne le remplace.
    if let Some(raw) = scriibe_core::packs::interface_completion(code) {
        if let Ok(extra) = serde_json::from_str::<Map<String, Value>>(raw) {
            for (french, translation) in extra {
                if let (false, Some(translation)) = (interface.contains_key(&french), translation.as_str()) {
                    interface.insert(french, translation.to_string());
                }
            }
        }
    }
    Ok(Pack { code: code.to_string(), name: name("nom")?, name_fr: name("nomFr")?, interface, help: text(&format!("{code}/aide.md")) })
}

/// Les packs livrés et valides, par code (le français d'abord dans `list`).
fn packs() -> &'static BTreeMap<String, Pack> {
    static PACKS: OnceLock<BTreeMap<String, Pack>> = OnceLock::new();
    PACKS.get_or_init(|| {
        let mut codes: Vec<String> = scriibe_core::packs::paths()
            .iter()
            .filter_map(|path| path.split_once('/').map(|(dir, _)| dir.to_string()))
            .filter(|c| is_language_code(c))
            .collect();
        codes.sort();
        codes.dedup();
        codes.into_iter().filter_map(|code| read(&code).ok().map(|pack| (code, pack))).collect()
    })
}

/// Les codes des packs valides.
pub fn codes() -> Vec<String> {
    packs().keys().cloned().collect()
}

/// Le pack de cette langue.
pub fn pack(code: &str) -> Option<&'static Pack> {
    packs().get(code)
}

/// L'Aide de cette langue, avec le code de la langue dont elle vient : celle du pack, sinon l'anglaise, sinon la française.
pub fn help(code: &str) -> Option<(&'static str, &'static str)> {
    [code, "en", "fr"].into_iter().find_map(|c| pack(c).and_then(|p| p.help.as_deref().map(|h| (p.code.as_str(), h))))
}

/// La liste pour la page : un élément par pack valide, le français puis l'anglais puis les autres par code.
pub fn list() -> Value {
    let mut all: Vec<&Pack> = packs().values().collect();
    all.sort_by_key(|p| (p.code != "fr", p.code != "en", p.code.clone()));
    json!(all.iter().map(|p| json!({"code": p.code, "name": p.name, "nameFr": p.name_fr})).collect::<Vec<_>>())
}

/// Ce que la carte « Langues » des Réglages montre : les packs livrés avec leur couverture, ceux que la personne a ajoutés (acceptés ou
/// écartés, avec les raisons) et le dossier où les poser.
pub fn status() -> Value {
    use scriibe_core::packs;
    let coverage = |c: packs::Coverage| json!({"translated": c.translated, "total": c.total, "percent": c.percent()});
    let mut shipped: Vec<&Pack> = packs().values().filter(|p| packs::is_shipped(&p.code)).collect();
    shipped.sort_by_key(|p| (p.code != "fr", p.code != "en", p.code.clone()));
    let shipped: Vec<Value> = shipped
        .iter()
        .map(|p| {
            // Le français est la source (pas de traduction à couvrir).
            let cover = (p.code != "fr").then(|| coverage(packs::coverage(&p.interface)));
            json!({"code": p.code, "name": p.name, "nameFr": p.name_fr, "coverage": cover})
        })
        .collect();
    let added: Vec<Value> = packs::added()
        .iter()
        .map(|a| {
            let name = pack(&a.code).filter(|_| a.report.accepted()).map(|p| p.name.clone());
            json!({
                "code": a.code,
                "kind": a.kind,
                "name": name,
                "accepted": a.report.accepted(),
                "coverage": a.report.coverage.map(coverage),
                "ok": a.report.ok,
                "missing": a.report.missing,
                "blocking": a.report.blocking,
            })
        })
        .collect();
    json!({"folder": packs::added_folder().map(|f| f.display().to_string()), "shipped": shipped, "added": added})
}

/// Les lignes du journal sur les packs ajoutés : une par pack accepté, une par raison d'écart (au lancement).
pub fn journal_lines() -> Vec<String> {
    use scriibe_core::packs::{self, AddedKind};
    let mut lines = Vec::new();
    for a in packs::added() {
        let code = &a.code;
        if !a.report.accepted() {
            let what = if a.kind == AddedKind::Completes { "dossier ignoré" } else { "pack écarté" };
            lines.push(format!("langues: {what} « {code} »"));
            lines.extend(a.report.blocking.iter().map(|why| format!("langues: « {code} » : {why}")));
        } else if a.kind == AddedKind::Completes {
            lines.push(format!(
                "langues: « {code} » est un pack livré : ses clés d'interface absentes sont complétées, rien n'est remplacé"
            ));
        } else {
            let cover = a.report.coverage.map_or(String::new(), |c| format!(", interface traduite à {} %", c.percent()));
            lines.push(format!("langues: pack ajouté « {code} » accepté{cover}, {} remarque(s)", a.report.missing.len()));
        }
    }
    lines
}

/// La langue réellement affichée pour ce choix et la langue du système.
pub fn resolve(choice: &UiLanguage, system: &str) -> UiLang {
    choice.resolve(system, &codes())
}

/// `french` dans cette langue : le texte français lui-même en français ; sinon la traduction du pack, sinon `fallback` (l'anglais écrit en dur).
pub fn translate(lang: &UiLang, french: &str, fallback: &str) -> String {
    if *lang == UiLang::FR {
        return french.to_string();
    }
    pack(lang.code()).and_then(|p| p.interface.get(french)).cloned().unwrap_or_else(|| fallback.to_string())
}

/// Le rapport de `scriibe langue verifier` : ce qui va, ce qui manque (sans bloquer), ce qui bloque, puis le verdict.
pub fn render_report(report: &scriibe_core::packs::Report) -> String {
    let mut out = format!("Pack « {} »\n", report.code);
    let mut section = |title: &str, mark: &str, lines: &[String]| {
        if !lines.is_empty() {
            out.push_str(&format!("\n{title}\n"));
            for line in lines {
                out.push_str(&format!("  {mark} {line}\n"));
            }
        }
    };
    section("Ce qui va :", "✓", &report.ok);
    section("Ce qui manque (sans bloquer) :", "–", &report.missing);
    section("Ce qui bloque (le pack serait écarté) :", "✗", &report.blocking);
    let cover =
        report.coverage.map_or(String::new(), |c| format!(", interface traduite à {} % ({}/{})", c.percent(), c.translated, c.total));
    out.push_str(&if report.accepted() {
        format!(
            "\nVerdict : accepté{cover}, {} remarque(s). Pose le dossier dans le dossier des langues et relance Scriibe.\n",
            report.missing.len()
        )
    } else {
        format!("\nVerdict : écarté, {} point(s) bloquant(s).\n", report.blocking.len())
    });
    out
}

/// `scriibe langue liste` : ce que le lancement verrait (packs livrés, packs ajoutés acceptés ou écartés), dans le dossier de données.
pub fn render_list() -> String {
    use scriibe_core::packs;
    let mut out = String::new();
    let folder = packs::added_folder().map_or("(aucun)".to_string(), |f| f.display().to_string());
    out.push_str(&format!("Dossier des langues ajoutées : {folder}\n\nLivrées :\n"));
    let mut shipped: Vec<&Pack> = packs().values().filter(|p| packs::is_shipped(&p.code)).collect();
    shipped.sort_by_key(|p| (p.code != "fr", p.code != "en", p.code.clone()));
    for p in shipped {
        out.push_str(&format!("  {} : {} ({})\n", p.code, p.name, p.name_fr));
    }
    out.push_str("\nAjoutées :\n");
    if packs::added().is_empty() {
        out.push_str("  (aucune)\n");
    }
    for a in packs::added() {
        let verdict = if !a.report.accepted() {
            "écarté".to_string()
        } else if a.kind == packs::AddedKind::Completes {
            "complète un pack livré".to_string()
        } else {
            "accepté".to_string()
        };
        let cover = a.report.coverage.map_or(String::new(), |c| format!(", interface à {} %", c.percent()));
        out.push_str(&format!("  {} : {verdict}{cover}\n", a.code));
        for why in &a.report.blocking {
            out.push_str(&format!("      ✗ {why}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_packs_are_french_english_and_spanish() {
        assert_eq!(codes(), ["en", "es", "fr"]);
        assert_eq!(pack("fr").unwrap().name, "Français");
        assert_eq!(pack("en").unwrap().name_fr, "anglais");
        assert!(pack("fr").unwrap().interface.is_empty());
        assert_eq!(pack("en").unwrap().interface["Historique"], "History");
        assert_eq!(pack("es").unwrap().name, "Español");
        assert_eq!(pack("es").unwrap().interface["Historique"], "Historial");
    }

    #[test]
    fn the_help_falls_back_to_english_then_french() {
        let (code, text) = help("fr").unwrap();
        assert_eq!(code, "fr");
        assert!(text.starts_with("# Aide"));
        assert_eq!(help("en").unwrap().0, "en");
        // Tant qu'une langue n'a pas son Aide, elle montre l'anglaise ; un code inconnu aussi.
        assert_eq!(help("zz").unwrap().0, "en");
        assert!(text.contains("{#start}") && help("en").unwrap().1.contains("{#start}"));
    }

    #[test]
    fn the_list_puts_french_first() {
        let list = list();
        assert_eq!(list[0]["code"], "fr");
        assert_eq!(list[1]["code"], "en");
    }

    #[test]
    fn a_missing_key_falls_back_to_the_given_text() {
        assert_eq!(translate(&UiLang::FR, "Historique", "x"), "Historique");
        assert_eq!(translate(&UiLang::EN, "Historique", "x"), "History");
        assert_eq!(translate(&UiLang::EN, "texte sans traduction", "fallback"), "fallback");
    }

    #[test]
    fn auto_picks_the_system_language_when_a_pack_exists_else_english() {
        let auto = UiLanguage::AUTO;
        assert_eq!(resolve(&auto, "fr-FR"), UiLang::FR);
        assert_eq!(resolve(&auto, "fr_FR.UTF-8"), UiLang::FR);
        assert_eq!(resolve(&auto, "en-US"), UiLang::EN);
        assert_eq!(resolve(&auto, "es-MX"), UiLang::ES);
        assert_eq!(resolve(&auto, "es_ES.UTF-8"), UiLang::ES);
        assert_eq!(resolve(&UiLanguage::from_code("es").unwrap(), "fr-FR"), UiLang::ES);
        assert_eq!(translate(&UiLang::ES, "Ouvrir Scriibe", "Open Scriibe"), "Abrir Scriibe");
        assert_eq!(resolve(&auto, "de-DE"), UiLang::EN);
        assert_eq!(resolve(&auto, ""), UiLang::EN);
        assert_eq!(resolve(&UiLanguage::FR, "en-US"), UiLang::FR);
        assert_eq!(resolve(&UiLanguage::EN, "fr-FR"), UiLang::EN);
        // Un code sans pack retombe sur l'anglais.
        assert_eq!(resolve(&UiLanguage::from_code("de").unwrap(), "fr-FR"), UiLang::EN);
    }

    #[test]
    fn a_pack_with_a_wrong_identity_is_refused() {
        assert!(read("fr").is_ok());
        assert!(read("zz").is_err());
    }

    #[test]
    fn the_status_card_lists_the_shipped_packs_with_their_coverage() {
        let status = status();
        let shipped = status["shipped"].as_array().unwrap();
        assert_eq!(shipped.iter().map(|p| p["code"].as_str().unwrap()).collect::<Vec<_>>(), ["fr", "en", "es"]);
        // Le français est la source : rien à couvrir ; l'anglais et l'espagnol traduisent tout.
        assert!(shipped[0]["coverage"].is_null());
        assert_eq!(shipped[1]["coverage"]["percent"], 100);
        assert_eq!(shipped[2]["coverage"]["percent"], 100);
        // Aucun dossier posé dans les essais : rien d'ajouté, rien au journal.
        assert!(status["added"].as_array().unwrap().is_empty());
        assert!(journal_lines().is_empty());
    }
}
