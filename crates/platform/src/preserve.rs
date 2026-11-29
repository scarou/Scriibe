//! Garder ce qu'on ne comprend pas (docs/CADRAGE_MISES_A_JOUR.md § 2.2 (b), R8, R22).
//!
//! Une version plus ancienne de Scriibe relit des fichiers écrits par une plus récente : clés qu'elle ne connaît pas, valeurs d'un
//! type ou d'une énumération qu'elle ne sait pas lire, éléments de liste illisibles. Écrire le fichier à partir de ses seules valeurs
//! typées les effacerait. On repart donc du JSON lu sur le disque (`raw`) et on n'y remplace que ce que la personne a changé.
//!
//! Comment on sait ce qu'elle a changé : `read` est ce que la lecture tolérante a tiré de `raw` (la valeur typée, resérialisée : ce
//! que la page a reçu) ; `new` est ce qu'on veut écrire. Une clé dont `new` égale `read` n'a pas changé : on garde la valeur du
//! disque, même illisible. Cas limite, assumé : choisir à la main la valeur par défaut affichée à la place d'une valeur illisible ne se
//! voit pas, la valeur du disque reste.

use serde_json::{Map, Value};
use std::collections::HashMap;

/// Lit un élément de liste comme la version qui tourne le lit : `None` s'il est illisible, sinon sa forme resérialisée.
pub type Reader = fn(&Value) -> Option<Value>;

/// Comment une liste d'objets se relit : `read` pour reconnaître un élément illisible, `ident` le champ texte qui identifie un
/// élément (pour y garder ses champs inconnus).
#[derive(Clone, Copy)]
pub struct ListSpec {
    pub read: Reader,
    pub ident: Option<&'static str>,
}

/// Ce qu'il faut écrire dans un objet : `raw` (disque), où les clés non changées restent telles quelles et les clés inconnues sont
/// gardées. Une clé connue (présente dans `read`) que `new` n'a plus est retirée ; une clé absente de `read` et de `new` est gardée
/// (inconnue, ou connue mais illisible).
pub fn overlay_object(
    raw: &Map<String, Value>,
    read: &Map<String, Value>,
    new: &Map<String, Value>,
    list_of: &dyn Fn(&str) -> Option<ListSpec>,
) -> Map<String, Value> {
    let mut out = raw.clone();
    for (key, value) in new {
        if raw.contains_key(key) && read.get(key) == Some(value) {
            continue;
        }
        match (raw.get(key), value, list_of(key)) {
            (Some(Value::Array(items)), Value::Array(wanted), Some(spec)) => {
                out.insert(key.clone(), Value::Array(overlay_list(items, spec, wanted)));
            }
            _ => {
                out.insert(key.clone(), value.clone());
            }
        }
    }
    for key in raw.keys() {
        if !new.contains_key(key) && read.contains_key(key) {
            out.remove(key);
        }
    }
    out
}

/// Ce qu'il faut écrire dans une liste : les éléments voulus (`new`), chacun avec les champs inconnus de son élément du disque (même
/// identifiant), puis les éléments du disque que la lecture n'a pas pu lire, tels quels. Liste inchangée : le disque, tel quel.
pub fn overlay_list(raw: &[Value], spec: ListSpec, new: &[Value]) -> Vec<Value> {
    let pairs: Vec<(&Value, Option<Value>)> = raw.iter().map(|item| (item, (spec.read)(item))).collect();
    let readable: Vec<&Value> = pairs.iter().filter_map(|(_, read)| read.as_ref()).collect();
    if readable.len() == new.len() && readable.iter().zip(new).all(|(a, b)| *a == b) {
        return raw.to_vec();
    }
    let mut by_id: HashMap<&str, usize> = HashMap::new();
    if let Some(field) = spec.ident {
        for (i, (_, read)) in pairs.iter().enumerate() {
            if let Some(id) = read.as_ref().and_then(|v| v.get(field)).and_then(Value::as_str) {
                by_id.entry(id).or_insert(i);
            }
        }
    }
    let mut out: Vec<Value> = new
        .iter()
        .map(|item| {
            let found = spec.ident.and_then(|f| item.get(f)).and_then(Value::as_str).and_then(|id| by_id.get(id)).copied();
            match found.map(|i| &pairs[i]) {
                Some((raw_item, Some(read))) => match (raw_item.as_object(), read.as_object(), item.as_object()) {
                    (Some(r), Some(rd), Some(n)) => Value::Object(overlay_object(r, rd, n, &|_| None)),
                    _ => item.clone(),
                },
                _ => item.clone(),
            }
        })
        .collect();
    out.extend(pairs.iter().filter(|(_, read)| read.is_none()).map(|(item, _)| (*item).clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn numbers(v: &Value) -> Option<Value> {
        v.get("n").and_then(Value::as_i64).map(|n| json!({"id": v["id"], "n": n}))
    }

    const NUMBERS: ListSpec = ListSpec { read: numbers, ident: Some("id") };

    #[test]
    fn unknown_keys_and_unreadable_values_stay_unless_changed() {
        let raw = obj(json!({"a": 1, "mode": "futur", "inconnue": {"x": 1}}));
        let read = obj(json!({"a": 1, "mode": "simple"}));
        let out = overlay_object(&raw, &read, &obj(json!({"a": 1, "mode": "simple"})), &|_| None);
        assert_eq!(out, raw);
        let out = overlay_object(&raw, &read, &obj(json!({"a": 2, "mode": "simple"})), &|_| None);
        assert_eq!(out, obj(json!({"a": 2, "mode": "futur", "inconnue": {"x": 1}})));
        let out = overlay_object(&raw, &read, &obj(json!({"a": 1, "mode": "courrier"})), &|_| None);
        assert_eq!(out["mode"], json!("courrier"));
        assert_eq!(out["inconnue"], json!({"x": 1}));
    }

    #[test]
    fn a_known_key_the_new_value_leaves_out_is_removed_but_an_unreadable_one_is_kept() {
        let raw = obj(json!({"a": 1, "b": "illisible"}));
        let read = obj(json!({"a": 1}));
        let out = overlay_object(&raw, &read, &obj(json!({})), &|_| None);
        assert_eq!(out, obj(json!({"b": "illisible"})));
    }

    #[test]
    fn a_list_keeps_unreadable_items_and_the_unknown_fields_of_the_kept_ones() {
        let raw = [json!({"id": "a", "n": 1, "futur": true}), json!({"id": "x", "n": "?"}), json!({"id": "b", "n": 2})];
        // Inchangée : le disque tel quel.
        let same = [json!({"id": "a", "n": 1}), json!({"id": "b", "n": 2})];
        assert_eq!(overlay_list(&raw, NUMBERS, &same), raw.to_vec());
        // `a` change, `b` est supprimée, `c` ajoutée : `a` garde `futur`, l'illisible reste, à la fin.
        let new = [json!({"id": "a", "n": 5}), json!({"id": "c", "n": 3})];
        assert_eq!(
            overlay_list(&raw, NUMBERS, &new),
            vec![json!({"id": "a", "n": 5, "futur": true}), json!({"id": "c", "n": 3}), json!({"id": "x", "n": "?"})]
        );
    }
}
