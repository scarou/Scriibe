//! Les menus de la fenêtre (groupes, pages) et leurs cartes, et le chemin qu'un message en cite (« Configurer → Moteurs et modèles →
//! Versions des moteurs »).
//!
//! Un message qui renvoie l'utilisateur à une page ou à une carte ne porte **jamais** le chemin écrit à la main : il porte un jeton,
//! `{page:engines}` ou `{carte:install-versions-des-moteurs}`, que [`resolve`] remplace par le chemin construit à partir des vrais libellés
//! du registre `data/menus.json` (le même fichier que lit l'interface, `ui/src/lib/menus.ts`). Le registre dit, pour chaque carte, son
//! identifiant (unique), son titre et sa page ; un test de l'interface vérifie qu'il suit les menus et les cartes de la fenêtre, et que
//! tout jeton des sources (Rust, interface, packs de langue) vise une page ou une carte qui existe.

use serde_json::Value;
use std::sync::OnceLock;

const REGISTRY: &str = include_str!("../data/menus.json");

/// Le séparateur d'un chemin.
pub const SEPARATOR: &str = " → ";

fn registry() -> &'static Value {
    static PARSED: OnceLock<Value> = OnceLock::new();
    PARSED.get_or_init(|| serde_json::from_str(REGISTRY).expect("data/menus.json est du JSON valide"))
}

fn list(key: &str) -> &'static [Value] {
    registry().get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn text<'a>(entry: &'a Value, key: &str) -> Option<&'a str> {
    entry.get(key).and_then(Value::as_str)
}

fn find<'a>(key: &str, id: &str) -> Option<&'a Value> {
    list(key).iter().find(|e| text(e, "id") == Some(id))
}

/// Une page du menu existe-t-elle sous cet identifiant (`engines`) ?
pub fn page_exists(id: &str) -> bool {
    find("pages", id).is_some()
}

/// Une carte existe-t-elle sous cet identifiant (`install-versions-des-moteurs`) ?
pub fn card_exists(id: &str) -> bool {
    find("cards", id).is_some()
}

/// La page n'est-elle affichée qu'en affichage « Avancé » (`"advanced": true`) ? Une page inconnue ne l'est pas.
pub fn page_is_advanced(id: &str) -> bool {
    find("pages", id).and_then(|p| p.get("advanced")).and_then(Value::as_bool).unwrap_or(false)
}

/// La carte n'est-elle affichée qu'en « Avancé » ? Une carte ouverte depuis une autre (`"parent"`) suit sa carte d'origine.
pub fn card_is_advanced(id: &str) -> bool {
    let Some(card) = find("cards", id) else { return false };
    match text(card, "parent") {
        Some(parent) => card_is_advanced(parent),
        None => card.get("advanced").and_then(Value::as_bool).unwrap_or(false),
    }
}

/// Les identifiants de toutes les cartes du registre.
pub fn card_ids() -> Vec<&'static str> {
    list("cards").iter().filter_map(|c| text(c, "id")).collect()
}

/// Le chemin d'une page : son groupe puis son libellé (« Configurer → Moteurs et modèles »), l'Aide n'ayant pas de groupe. `label` donne
/// le libellé dans la langue voulue (l'identité en français).
pub fn page_path(id: &str, label: &dyn Fn(&str) -> String) -> Option<String> {
    let page = find("pages", id)?;
    let own = label(text(page, "label")?);
    match text(page, "group").and_then(|g| find("groups", g)).and_then(|g| text(g, "label")) {
        Some(group) => Some(format!("{}{SEPARATOR}{own}", label(group))),
        None => Some(own),
    }
}

/// Le chemin d'une carte : celui de sa page puis son titre (« Configurer → Moteurs et modèles → Versions des moteurs »).
pub fn card_path(id: &str, label: &dyn Fn(&str) -> String) -> Option<String> {
    let card = find("cards", id)?;
    let page = page_path(text(card, "page")?, label)?;
    Some(format!("{page}{SEPARATOR}{}", label(text(card, "title")?)))
}

/// Les jetons d'un texte, dans l'ordre : `("page", "engines")`, `("carte", "install-versions-des-moteurs")`. Un jeton mal formé
/// (genre inconnu, identifiant vide) est rendu tel quel, pour que le test le signale.
pub fn tokens(text: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        let Some(close) = rest.find('}') else { break };
        if let Some((kind, id)) = rest[..close].split_once(':') {
            if !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_lowercase()) {
                found.push((kind, id));
            }
        }
        rest = &rest[close + 1..];
    }
    found
}

/// Le texte dont chaque jeton est remplacé par son chemin ; un jeton qui ne vise rien reste tel quel (le test des sources l'interdit).
pub fn resolve(text: &str, label: &dyn Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let replaced = after.find('}').and_then(|close| {
            let (kind, id) = after[..close].split_once(':')?;
            let path = match kind {
                "page" => page_path(id, label),
                "carte" => card_path(id, label),
                _ => None,
            }?;
            Some((path, close))
        });
        match replaced {
            Some((path, close)) => {
                out.push_str(&path);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// [`resolve`] en français (journal, diagnostic en ligne de commande).
pub fn resolve_fr(text: &str) -> String {
    resolve(text, &|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_path_from_the_menu_labels() {
        assert_eq!(page_path("engines", &|s| s.to_string()).unwrap(), "Configurer → Moteurs et modèles");
        assert_eq!(page_path("help", &|s| s.to_string()).unwrap(), "Aide");
        assert_eq!(
            card_path("install-versions-des-moteurs", &|s| s.to_string()).unwrap(),
            "Configurer → Moteurs et modèles → Versions des moteurs"
        );
        assert_eq!(card_path("nope", &|s| s.to_string()), None);
    }

    #[test]
    fn labels_come_from_the_translation_closure() {
        let en = |s: &str| if s == "Configurer" { "Configure".to_string() } else { s.to_string() };
        assert_eq!(page_path("data", &en).unwrap(), "Configure → Données et système");
    }

    #[test]
    fn resolves_every_token_and_leaves_the_rest() {
        let out = resolve_fr("Installe-le dans {page:engines} (carte {carte:install-dossier-des-modeles}) ; {inconnu} reste.");
        assert_eq!(out, "Installe-le dans Configurer → Moteurs et modèles (carte Configurer → Moteurs et modèles → Dossier des modèles) ; {inconnu} reste.");
        assert_eq!(resolve_fr("{page:nulle part} {carte:nope}"), "{page:nulle part} {carte:nope}");
    }

    #[test]
    fn finds_the_tokens() {
        assert_eq!(tokens("a {page:engines} b {n} c {carte:sauvegarde}"), vec![("page", "engines"), ("carte", "sauvegarde")]);
    }

    /// P1 : chaque page et chaque carte est classée « essentielle » ou « avancée » (jamais oubliée), et une carte ouverte depuis une autre
    /// désigne une carte d'origine qui existe et qui n'a pas elle-même de parent.
    #[test]
    fn every_page_and_card_is_classified_for_the_essential_view() {
        for page in list("pages") {
            assert!(page.get("advanced").and_then(Value::as_bool).is_some(), "la page {page} n'est pas classée (advanced: true ou false)");
        }
        for card in list("cards") {
            match text(card, "parent") {
                Some(parent) => {
                    let origin = find("cards", parent).unwrap_or_else(|| panic!("la carte d'origine de {card} n'existe pas"));
                    assert!(text(origin, "parent").is_none(), "{card} : un seul niveau de parent");
                    assert!(card.get("advanced").is_none(), "{card} suit sa carte d'origine : pas de classement propre");
                }
                None => assert!(
                    card.get("advanced").and_then(Value::as_bool).is_some(),
                    "la carte {card} n'est pas classée (advanced: true ou false)"
                ),
            }
        }
        assert!(page_is_advanced("measures") && !page_is_advanced("engines") && !page_is_advanced("nulle-part"));
        assert!(card_is_advanced("install-versions-des-moteurs") && !card_is_advanced("moteurs"));
        assert!(card_is_advanced("dictionary-import"), "une carte d'import suit sa carte d'origine");
        assert!(!card_is_advanced("nulle-part"));
    }

    #[test]
    fn the_registry_is_consistent() {
        let ids = card_ids();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(ids.len(), sorted.len(), "un identifiant de carte est unique");
        for card in list("cards") {
            assert!(page_exists(text(card, "page").unwrap()), "la page de la carte {card} existe");
            assert!(!text(card, "title").unwrap().is_empty());
        }
        for page in list("pages") {
            if let Some(group) = text(page, "group") {
                assert!(find("groups", group).is_some(), "le groupe de la page {page} existe");
            }
        }
    }
}
