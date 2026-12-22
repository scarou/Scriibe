//! Le menu de l'icône : ce qu'il montre (touches, mode en cours) et ce qu'il fait (changer de mode, copier la dernière dictée). L'icône
//! (`windows::tray`, et celle de la barre des menus du Mac, dans `crates/cli`) relit `view` régulièrement : le menu reste juste quand les
//! réglages changent. Le dessin de l'icône et le texte de l'infobulle, communs aux deux, sont ici.

use crate::indicator::IndicatorState;

/// Côté de l'icône, en points.
pub const ICON_SIZE: u32 = 32;

/// Transparence de la plume du logo (32×32, un octet par point), tracée depuis `logo/scriibe-symbole.svg` par `tools/faire_icones.*`.
const FEATHER: &[u8; (ICON_SIZE * ICON_SIZE) as usize] = include_bytes!("plume32.alpha");

fn color_of(state: &IndicatorState) -> [u8; 3] {
    match state {
        IndicatorState::Hidden => [120, 124, 134],
        IndicatorState::Listening => [224, 56, 56],
        IndicatorState::Working => [240, 160, 32],
        IndicatorState::Done => [64, 180, 96],
        IndicatorState::Message(_) => [64, 120, 224],
    }
}

/// L'icône pour cet état : un disque de la couleur de l'état, avec la plume du logo en blanc (RGBA, `ICON_SIZE` × `ICON_SIZE`).
pub fn status_icon_rgba(state: &IndicatorState) -> Vec<u8> {
    let color = color_of(state);
    let half = ICON_SIZE as f32 / 2.0;
    let mut rgba = Vec::with_capacity((ICON_SIZE * ICON_SIZE * 4) as usize);
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
            let distance = (dx * dx + dy * dy).sqrt();
            // Bord adouci sur un pixel.
            let alpha = (half - 1.5 - distance).clamp(0.0, 1.0);
            let feather = f32::from(FEATHER[(y * ICON_SIZE + x) as usize]) / 255.0;
            let mix = |c: u8| (f32::from(c) * (1.0 - feather) + 255.0 * feather) as u8;
            rgba.extend_from_slice(&[mix(color[0]), mix(color[1]), mix(color[2]), (alpha * 255.0) as u8]);
        }
    }
    rgba
}

/// L'infobulle de l'icône : au repos `idle_tip` (rappelle la touche), sinon l'état, avec la langue de traduction pendant l'écoute.
/// `mode` : le nom court du mode actif (`MenuView::mode_short`), ajouté en fin d'infobulle (« … · Mode : Simple ») ; vide : rien
/// (Mac, où le mode peut s'écrire à côté de l'icône). Un texte trop long est coupé avec « … », jamais le mode.
pub fn state_tooltip(state: &IndicatorState, idle_tip: &str, translation: Option<&str>, english: bool, mode: &str) -> String {
    // Seul Windows impose `TOOLTIP_MAX` (sous Linux, `tray-icon` ignore l'infobulle).
    let max = if cfg!(windows) && !mode.is_empty() { TOOLTIP_MAX } else { 120 };
    tooltip_within(max, state, idle_tip, translation, english, mode)
}

fn tooltip_within(max: usize, state: &IndicatorState, idle_tip: &str, translation: Option<&str>, english: bool, mode: &str) -> String {
    let tip = match state {
        IndicatorState::Hidden => idle_tip.to_string(),
        IndicatorState::Listening => match (translation, english) {
            (Some(language), false) => format!("Scriibe — à l'écoute (traduction : {language})"),
            (Some(language), true) => format!("Scriibe — listening (translation: {language})"),
            (None, false) => "Scriibe — à l'écoute…".to_string(),
            (None, true) => "Scriibe — listening…".to_string(),
        },
        other => format!("Scriibe — {}", crate::indicator::describe_in(other, english)),
    };
    let mut suffix = match mode {
        "" => String::new(),
        _ if english => format!(" · Mode: {mode}"),
        _ => format!(" · Mode : {mode}"),
    };
    if !mode.is_empty() && tip.chars().count() + suffix.chars().count() > max {
        suffix = format!(" · {mode}");
    }
    // Le mode reste en fin d'infobulle même quand le début est long : c'est le début qui est coupé.
    let room = max.saturating_sub(suffix.chars().count());
    format!("{}{suffix}", cut_with_ellipsis(&tip, room))
}

/// `text` en `max` signes au plus, « … » compris quand il est coupé.
fn cut_with_ellipsis(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let kept: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// L'infobulle au repos sous Windows (rappelle les touches), courte pour laisser la place au mode.
pub const WINDOWS_IDLE_TIP: &str = "Scriibe — Ctrl droit : dicter, +Maj traduire";
pub const WINDOWS_IDLE_TIP_EN: &str = "Scriibe — Right Ctrl dictate, +Shift translate";

/// Longueur maximale, en signes, d'une infobulle de Windows qui porte le mode (limite constatée).
pub const TOOLTIP_MAX: usize = 63;

/// Longueur maximale, en signes, du nom de mode écrit à côté de l'icône ou dans l'infobulle (un mode personnel peut avoir un nom long).
pub const MODE_NAME_MAX: usize = 14;

/// Le nom court d'un mode : tel quel jusqu'à `MODE_NAME_MAX` signes, sinon coupé avec « … ».
pub fn short_mode_name(name: &str) -> String {
    let name = name.trim();
    if name.chars().count() <= MODE_NAME_MAX {
        return name.to_string();
    }
    let kept: String = name.chars().take(MODE_NAME_MAX - 1).collect();
    format!("{}…", kept.trim_end())
}

/// Le texte écrit à côté de l'icône (barre des menus du Mac, barre du haut de Linux) : le nom court du mode actif, seulement si le réglage est coché.
pub fn menu_bar_title(view: &MenuView) -> Option<String> {
    (view.mode_in_bar && !view.mode_short.is_empty()).then(|| view.mode_short.clone())
}

/// Un texte de menu pour Windows : le « & » y marque le raccourci clavier de la lettre suivante (« Tom & Jerry » s'afficherait « Tom  Jerry »).
/// Doublé, il s'affiche tel quel.
pub fn windows_menu_text(text: &str) -> String {
    text.replace('&', "&&")
}

/// Un mode du sous-menu « Mode ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeEntry {
    /// Valeur d'un mode livré ou identifiant d'un mode personnel (ce que `choose_mode` reçoit).
    pub id: String,
    pub label: String,
    pub summary: String,
    pub checked: bool,
}

/// Un utilisateur du sous-menu « Utilisateur » (étape 4c).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileEntry {
    /// L'identifiant de l'utilisateur (ce que `choose_profile` reçoit).
    pub id: String,
    /// Son nom affiché.
    pub label: String,
    pub checked: bool,
}

/// Les textes fixes du menu, dans la langue de l'interface.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuLabels {
    pub open_page: String,
    pub copy_last: String,
    pub mode: String,
    /// « Utilisateur » : le titre du sous-menu des utilisateurs, avant le nom de l'utilisateur actif.
    pub user: String,
    pub open_data: String,
    pub open_log: String,
    pub quit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuView {
    /// L'interface est en anglais (pour l'infobulle de l'icône).
    pub english: bool,
    pub labels: MenuLabels,
    /// « Maintiens Ctrl droit pour dicter ».
    pub dictation_hint: String,
    pub translate_hint: String,
    /// « Mode : Simple », « Mode : reformulation coupée »…
    pub mode_title: String,
    /// Le nom court du mode actif (« Simple ») pour l'infobulle et la barre des menus du Mac ; « Littéral » quand la reformulation est coupée
    /// ou qu'il n'y a aucun moteur (le texte sort tel que transcrit).
    pub mode_short: String,
    /// Mac et Linux : écrire `mode_short` à côté de l'icône (réglage `menuBarMode`).
    pub mode_in_bar: bool,
    /// Aucun moteur de mise au propre : les modes ne sont pas choisissables.
    pub modes_enabled: bool,
    /// Les modes livrés par groupes (séparés par un trait), puis les modes personnels.
    pub groups: Vec<Vec<ModeEntry>>,
    pub version: String,
    /// L'identifiant de l'utilisateur actif ; vide : rien n'est rangé par utilisateur. Le menu le renvoie quand on choisit un mode (`choose_mode`) :
    /// un changement d'utilisateur fait entre l'ouverture du menu et le clic ne doit pas appliquer le mode à l'autre utilisateur.
    pub profile_id: String,
    /// « Utilisateur : Anne » : le titre du sous-menu des utilisateurs.
    pub profile_title: String,
    /// Les utilisateurs. **Vide tant qu'il n'y en a pas au moins deux** : une personne seule ne voit aucun changement (décision 3).
    pub profiles: Vec<ProfileEntry>,
    /// « Nouvelle version disponible (abc1234) » quand la vérification en a trouvé une : entrée en tête du menu, qui ouvre la fenêtre.
    pub update: Option<String>,
}

pub trait TrayMenuSource: Send + Sync {
    fn view(&self) -> MenuView;
    /// Choisit un mode. `profile` : l'utilisateur actif que le menu montrait (`MenuView::profile_id`, vide s'il n'y en avait pas) ; si ce
    /// n'est plus lui, rien ne change.
    fn choose_mode(&self, profile: &str, id: &str);
    /// Passe à un autre utilisateur (l'identifiant d'un `ProfileEntry`).
    fn choose_profile(&self, id: &str);
    fn copy_last_dictation(&self);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tooltip_names_the_mode_after_the_state_and_stays_short() {
        let hidden = IndicatorState::Hidden;
        assert_eq!(
            state_tooltip(&hidden, "Maintiens Ctrl droit pour dicter", None, false, "Simple"),
            "Maintiens Ctrl droit pour dicter · Mode : Simple"
        );
        assert_eq!(state_tooltip(&IndicatorState::Listening, "x", None, true, "Formal"), "Scriibe — listening… · Mode: Formal");
        assert_eq!(
            state_tooltip(&IndicatorState::Listening, "x", Some("anglais"), false, "Simple"),
            "Scriibe — à l'écoute (traduction : anglais) · Mode : Simple"
        );
        assert_eq!(state_tooltip(&hidden, "Au repos", None, false, ""), "Au repos", "Mac : mode vide, infobulle d'avant");
        // Le message le plus long avec le mode le plus long : « … » et le mode entier, sous Windows comme ailleurs.
        let mode = "m".repeat(MODE_NAME_MAX);
        for max in [TOOLTIP_MAX, 120] {
            let long = tooltip_within(max, &IndicatorState::Listening, "", Some(&"y".repeat(200)), false, &mode);
            assert_eq!(long.chars().count(), max, "{long}");
            assert!(long.contains('…') && long.ends_with(&mode), "{long}");
        }
        assert!(state_tooltip(&hidden, &"x".repeat(200), None, false, "").ends_with('…'));
        // Les infobulles de repos de Windows tiennent avec leur mode, même le plus long (limite de Windows).
        for (idle, english) in [(WINDOWS_IDLE_TIP, false), (WINDOWS_IDLE_TIP_EN, true)] {
            let short = tooltip_within(TOOLTIP_MAX, &hidden, idle, None, english, "Simple");
            assert!(short.starts_with(idle) && short.ends_with(": Simple") && short.chars().count() <= TOOLTIP_MAX, "{short}");
            let longest = tooltip_within(TOOLTIP_MAX, &hidden, idle, None, english, &"m".repeat(MODE_NAME_MAX));
            assert!(longest.starts_with(idle) && longest.chars().count() <= TOOLTIP_MAX, "{longest}");
        }
    }

    #[test]
    fn a_long_mode_name_is_cut_with_an_ellipsis() {
        assert_eq!(short_mode_name("Simple"), "Simple");
        assert_eq!(short_mode_name("  Formel  "), "Formel");
        assert_eq!(short_mode_name("Courriel au client"), "Courriel au c…");
        assert_eq!(short_mode_name("Courriel au client").chars().count(), MODE_NAME_MAX);
    }

    #[test]
    fn the_menu_bar_text_needs_the_setting_and_a_mode() {
        let view = MenuView { mode_short: "Simple".into(), ..MenuView::default() };
        assert_eq!(menu_bar_title(&view), None, "réglage décoché (par défaut) : rien à côté de l'icône");
        assert_eq!(menu_bar_title(&MenuView { mode_in_bar: true, ..view.clone() }), Some("Simple".to_string()));
        assert_eq!(menu_bar_title(&MenuView { mode_in_bar: true, ..MenuView::default() }), None);
    }

    #[test]
    fn an_ampersand_in_a_name_is_doubled_for_the_windows_menu_so_it_shows_as_written() {
        assert_eq!(windows_menu_text("Tom & Jerry"), "Tom && Jerry");
        assert_eq!(windows_menu_text("Anne"), "Anne");
        assert_eq!(windows_menu_text("A&&B"), "A&&&&B", "chaque « & » est doublé, même ceux qui l'étaient déjà dans le nom");
    }
}
