//! Garde-fou du registre pour la commande « Reformuler » : le texte reformulé garde le tutoiement ou le vouvoiement et les personnes du
//! texte d'origine (je, tu, nous, on, vous…). Le ton n'est pas vérifié par le code (consigne et banc seulement).
//!
//! **Règle** : pour chaque classe de personne de la langue, elle est présente avant si et seulement si elle est présente après. C'est plus
//! strict que nécessaire (un « je » qui disparaît d'une phrase qui garde « me » passe, mais une classe entière qui disparaît est refusée) :
//! on préfère un refus de trop à un « vous » glissé dans un message tutoyé.
//!
//! Les mots sont coupés aux espaces, aux signes et aux apostrophes (« t'as » → « t », « as »), en minuscules. Limites connues : l'impératif
//! sans pronom (« viens » → « venez ») n'est pas vu ; « ton » nom commun (« le ton ») compte comme TU ; en anglais « us » (les États-Unis)
//! compte comme WE ; « su » (espagnol) est ignoré (il peut être « son », « sa » ou « votre »). Une langue sans table ici (pack ajouté) n'a
//! pas de garde-fou : la reformulation y est refusée plutôt que laissée sans contrôle.

use crate::commands::Lang;

/// Une classe de personnes : son nom (affiché dans le journal, jamais un mot du texte) et les mots qui la marquent.
type Class = (&'static str, &'static [&'static str]);

const FR: &[Class] = &[
    ("TU", &["tu", "te", "t", "toi", "ton", "ta", "tes", "tien", "tienne", "tiens", "tiennes"]),
    ("VOUS", &["vous", "votre", "vos", "vôtre", "vôtres"]),
    ("JE", &["je", "j", "me", "m", "moi", "mon", "ma", "mes"]),
    ("NOUS", &["nous", "notre", "nos", "nôtre", "nôtres"]),
    ("ON", &["on"]),
];

const EN: &[Class] = &[
    ("I", &["i", "me", "my", "mine", "myself"]),
    ("WE", &["we", "us", "our", "ours", "ourselves"]),
    ("YOU", &["you", "your", "yours", "yourself", "yourselves"]),
];

const ES: &[Class] = &[
    ("TÚ", &["tú", "te", "ti", "contigo", "tu", "tus"]),
    ("USTED", &["usted", "ustedes"]),
    ("VOSOTROS", &["vosotros", "vosotras", "os", "vuestro", "vuestra", "vuestros", "vuestras"]),
    ("YO", &["yo", "me", "mí", "conmigo", "mi", "mis"]),
    ("NOSOTROS", &["nosotros", "nosotras", "nos", "nuestro", "nuestra", "nuestros", "nuestras"]),
];

fn classes(lang: Lang) -> Option<&'static [Class]> {
    match lang.code() {
        "fr" => Some(FR),
        "en" => Some(EN),
        "es" => Some(ES),
        _ => None,
    }
}

/// Le nombre de mots marqueurs de personnes que ce texte porte dans cette table.
fn hits(text: &str, classes: &[Class]) -> usize {
    let lower = text.to_lowercase();
    lower.split(|c: char| !c.is_alphanumeric()).filter(|w| classes.iter().any(|(_, marks)| marks.contains(w))).count()
}

/// La table à appliquer : celle de la langue de la phrase dite, sauf si la **sélection** est visiblement dans une autre langue (plus de
/// marqueurs de personnes dans la table d'une autre langue livrée : « you can send it » dit sous une commande française). Sans cela, la
/// table française laissait passer « you » → « we » (relecture C2, M1).
fn table_for(lang: Lang, before: &str) -> Option<&'static [Class]> {
    let spoken = classes(lang)?;
    let own = hits(before, spoken);
    let better = [FR, EN, ES].into_iter().map(|t| (hits(before, t), t)).filter(|(n, _)| *n > own).max_by_key(|(n, _)| *n);
    Some(better.map_or(spoken, |(_, t)| t))
}

/// Ce qui a changé entre le texte d'origine et le texte reformulé : les classes de personnes qui ont disparu et celles qui sont apparues.
/// Seuls des **noms de classes** (« TU », « VOUS »…) : jamais un mot du texte, donc sans risque pour le journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub lost: Vec<&'static str>,
    pub gained: Vec<&'static str>,
    /// La langue n'a pas de table de personnes : rien n'a pu être contrôlé.
    pub unsupported: bool,
}

impl std::fmt::Display for Change {
    /// « TU → VOUS » ; une classe seule disparue : « TU → aucune » ; seule apparue : « aucune → ON » ; plusieurs : « TU+JE → VOUS ».
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.unsupported {
            return f.write_str("langue sans table de personnes");
        }
        let side = |list: &[&str]| if list.is_empty() { "aucune".to_string() } else { list.join("+") };
        write!(f, "{} → {}", side(&self.lost), side(&self.gained))
    }
}

fn present(text: &str, classes: &[Class]) -> Vec<bool> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    classes.iter().map(|(_, marks)| words.iter().any(|w| marks.contains(w))).collect()
}

/// Le texte reformulé (`after`) garde-t-il le registre du texte d'origine (`before`) ? `Err` : la sélection ne doit pas être remplacée.
pub fn same_register(lang: Lang, before: &str, after: &str) -> Result<(), Change> {
    let Some(classes) = table_for(lang, before) else {
        return Err(Change { lost: Vec::new(), gained: Vec::new(), unsupported: true });
    };
    let (had, has) = (present(before, classes), present(after, classes));
    let pick = |wanted: fn(bool, bool) -> bool| -> Vec<&'static str> {
        classes.iter().zip(had.iter().zip(&has)).filter(|(_, (b, a))| wanted(**b, **a)).map(|((name, _), _)| *name).collect()
    };
    let (lost, gained) = (pick(|b, a| b && !a), pick(|b, a| !b && a));
    if lost.is_empty() && gained.is_empty() {
        Ok(())
    } else {
        Err(Change { lost, gained, unsupported: false })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fr(before: &str, after: &str) -> Result<(), String> {
        same_register(Lang::FR, before, after).map_err(|c| c.to_string())
    }

    #[test]
    fn the_same_persons_pass() {
        assert_eq!(
            fr(
                "euh tu sais le rapport là je l'ai pas fini parce que bon j'ai eu la réunion et du coup tu l'auras demain matin",
                "Tu sais, je n'ai pas fini le rapport parce que j'ai eu la réunion : tu l'auras demain matin."
            ),
            Ok(())
        );
        assert_eq!(fr("t'as vu ça ?", "Tu as vu ça ?"), Ok(()), "t'as → tu as");
        assert_eq!(fr("dis-moi si t'es dispo", "Dis-moi si tu es disponible."), Ok(()));
    }

    #[test]
    fn a_vous_slipped_into_a_message_with_tu_is_refused() {
        assert_eq!(fr("tu peux m'envoyer le fichier", "Pouvez-vous m'envoyer le fichier ?"), Err("TU → VOUS".into()));
        assert_eq!(fr("vous trouverez le devis", "Tu trouveras le devis."), Err("VOUS → TU".into()));
    }

    #[test]
    fn a_class_that_disappears_or_appears_is_refused() {
        assert_eq!(fr("je pense que tu as raison", "Tu as raison."), Err("JE → aucune".into()));
        assert_eq!(fr("la réunion est déplacée", "On déplace la réunion."), Err("aucune → ON".into()));
        assert_eq!(fr("on a fini le chantier", "Nous avons fini le chantier."), Err("ON → NOUS".into()));
        assert_eq!(fr("tu et je", "vous et nous"), Err("TU+JE → VOUS+NOUS".into()));
    }

    #[test]
    fn possessives_and_pronouns_of_one_class_are_interchangeable() {
        assert_eq!(fr("ton idée est bien", "Tu as une bonne idée."), Ok(()), "ton → tu : même classe");
        assert_eq!(fr("votre retour me plaît", "Vous m'avez fait un retour qui me plaît."), Ok(()));
        assert_eq!(fr("je te remercie", "Merci à toi, je suis ravi."), Ok(()));
    }

    #[test]
    fn capitals_accents_and_apostrophes_do_not_matter() {
        assert_eq!(fr("TU PEUX VENIR", "Tu peux venir."), Ok(()));
        assert_eq!(fr("c’est à vôtre avis", "C'est à votre avis."), Ok(()));
        assert_eq!(fr("qu’on se voie", "Qu'on se voie."), Ok(()));
    }

    #[test]
    fn the_table_follows_the_selection_not_the_spoken_command() {
        // Commande dite en français, sélection en anglais ou en espagnol (relecture C2, M1).
        assert_eq!(same_register(Lang::FR, "you can send it", "We can send it").map_err(|c| c.to_string()), Err("YOU → WE".into()));
        assert_eq!(same_register(Lang::FR, "you can send it", "You can send it.").map_err(|c| c.to_string()), Ok(()));
        assert_eq!(
            same_register(Lang::FR, "ustedes pueden venir", "Vosotros podéis venir").map_err(|c| c.to_string()),
            Err("USTED → VOSOTROS".into())
        );
        // « on » anglais (préposition) ne ramène pas la table française : « you » pèse autant ou plus.
        assert_eq!(
            same_register(Lang::FR, "you and I left it on the table", "You and I left it there.").map_err(|c| c.to_string()),
            Ok(())
        );
    }

    #[test]
    fn known_limits_are_not_seen() {
        // L'impératif sans pronom : « viens » → « venez » passe (le garde-fou ne le voit pas).
        assert_eq!(fr("viens demain", "Venez demain."), Ok(()));
        // « ton » nom commun compte comme TU.
        assert_eq!(fr("le ton est bon", "Le ton est bon."), Ok(()));
        assert_eq!(fr("le ton est bon", "Le style est bon."), Err("TU → aucune".into()));
    }

    #[test]
    fn english_and_spanish_have_their_own_classes() {
        assert_eq!(same_register(Lang::EN, "I think you are right", "You are right, I think."), Ok(()));
        let c = same_register(Lang::EN, "you can send it", "We can send it.").unwrap_err();
        assert_eq!(c.to_string(), "YOU → WE");
        assert_eq!(same_register(Lang::ES, "tú puedes venir", "Tú puedes venir."), Ok(()));
        assert_eq!(same_register(Lang::ES, "tú puedes venir", "Usted puede venir.").unwrap_err().to_string(), "TÚ → USTED");
        assert_eq!(
            same_register(Lang::ES, "vosotros venís y yo también", "Venid vosotros, yo también.").map_err(|c| c.to_string()),
            Ok(())
        );
        assert_eq!(same_register(Lang::ES, "su casa", "Su casa."), Ok(()), "« su » est ignoré");
    }

    #[test]
    fn a_language_without_a_table_is_shown_as_such() {
        // Les trois langues livrées ont une table ; un pack ajouté n'en a pas (la reformulation y est refusée, voir `Cleaner::rephrase_selection`).
        assert!([Lang::FR, Lang::EN, Lang::ES].into_iter().all(|l| classes(l).is_some()));
        let unsupported = Change { lost: vec![], gained: vec![], unsupported: true };
        assert_eq!(unsupported.to_string(), "langue sans table de personnes");
    }

    #[test]
    fn the_log_line_names_classes_only() {
        let c = same_register(Lang::FR, "tu es là", "Vous êtes là").unwrap_err();
        let shown = c.to_string();
        assert!(!shown.contains("là") && !shown.contains("êtes"), "{shown}");
    }
}
