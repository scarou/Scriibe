//! « Ajouter au dictionnaire » par la voix : le texte sélectionné attend, en mémoire seulement, que la page le prenne.
//!
//! Jamais écrit sur disque, jamais journalisé ; il disparaît dès que la page l'a pris, ou au bout de [`KEEP`] s'il n'a pas été pris.

use scriibe_pipeline::CommandSink;
use scriibe_platform::paste::{Origin, SelectedText};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Combien de temps la demande attend que la page vienne la chercher.
const KEEP: Duration = Duration::from_secs(60);
/// Combien de temps le mot d'origine reste corrigeable une fois la carte du Dictionnaire ouverte (le temps de réfléchir à l'écriture).
const KEEP_CORRECTION: Duration = Duration::from_secs(10 * 60);

/// Ce qu'il faut pour corriger aussi le mot dans l'appli d'origine : où elle est, et le texte qui y était sélectionné (pour s'assurer qu'il y
/// est toujours avant d'y coller quoi que ce soit). Tenu en mémoire seulement, pris une seule fois.
struct Correction {
    origin: Origin,
    original: SelectedText,
    at: Instant,
}

#[derive(Default)]
pub struct PrefillSink {
    pending: Mutex<Option<(SelectedText, Instant)>>,
    correction: Mutex<Option<Correction>>,
    /// L'adresse de l'interface (avec son jeton), connue quand le serveur local est démarré.
    url: Mutex<Option<String>>,
    /// Clic sur la pastille d'un message qui cite une page ou une carte : la fenêtre principale s'y ouvre dès que sa page vient le chercher.
    nav: Mutex<Option<(String, Instant)>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl PrefillSink {
    pub fn set_url(&self, url: String) {
        *lock(&self.url) = Some(url);
    }

    /// Clic sur la pastille : retient la page ou la carte à montrer et met la fenêtre principale devant. `kind` : « page » ou « carte »
    /// (inconnu ou absent du registre des menus : refusé). Rend faux si rien n'a été demandé.
    pub fn request_nav(&self, kind: &str, id: &str) -> bool {
        let known = match kind {
            "page" => scriibe_core::menus::page_exists(id),
            "carte" => scriibe_core::menus::card_exists(id),
            _ => false,
        };
        let Some(url) = lock(&self.url).clone().filter(|_| known) else { return false };
        *lock(&self.nav) = Some((format!("{kind}:{id}"), Instant::now()));
        scriibe_platform::open::open(&url);
        true
    }

    /// Une ouverture de page ou de carte attend-elle la fenêtre ? (Lue chaque seconde par la page.)
    pub fn has_nav(&self) -> bool {
        let mut nav = lock(&self.nav);
        if nav.as_ref().is_some_and(|(_, at)| at.elapsed() > KEEP) {
            *nav = None;
        }
        nav.is_some()
    }

    /// La page prend la demande (une seule fois) : `("carte", "commandes-reformulation")`.
    pub fn take_nav(&self) -> Option<(String, String)> {
        let (target, at) = lock(&self.nav).take()?;
        let (kind, id) = target.split_once(':')?;
        (at.elapsed() <= KEEP).then(|| (kind.to_string(), id.to_string()))
    }

    /// Une demande attend-elle la page ? (Lue chaque seconde par la page : ne rend jamais le texte.)
    pub fn has_pending(&self) -> bool {
        let mut pending = lock(&self.pending);
        if pending.as_ref().is_some_and(|(_, at)| at.elapsed() > KEEP) {
            *pending = None;
        }
        pending.is_some()
    }

    /// Le mot d'origine peut-il encore être corrigé ? (Lu par la page, qui n'y voit jamais le texte.)
    pub fn can_correct(&self) -> bool {
        let mut correction = lock(&self.correction);
        if correction.as_ref().is_some_and(|c| c.at.elapsed() > KEEP_CORRECTION) {
            *correction = None;
        }
        correction.is_some()
    }

    /// La page demande la correction : l'appli d'origine et le texte qui y était sélectionné, une seule fois.
    pub fn take_correction(&self) -> Option<(Origin, SelectedText)> {
        lock(&self.correction).take().filter(|c| c.at.elapsed() <= KEEP_CORRECTION).map(|c| (c.origin, c.original))
    }

    /// La page prend le texte : il n'est plus gardé ici.
    pub fn take(&self) -> Option<SelectedText> {
        lock(&self.pending).take().filter(|(_, at)| at.elapsed() <= KEEP).map(|(text, _)| text)
    }
}

impl CommandSink for PrefillSink {
    fn add_to_dictionary(&self, heard: SelectedText, origin: Option<Origin>) -> Result<(), &'static str> {
        let Some(url) = lock(&self.url).clone() else {
            return Err("Scriibe n'a pas pu ouvrir sa fenêtre");
        };
        // Une nouvelle commande remplace l'ancienne demande de correction (jamais deux en attente).
        *lock(&self.correction) =
            origin.map(|origin| Correction { origin, original: SelectedText::new(heard.expose().to_string()), at: Instant::now() });
        *lock(&self.pending) = Some((heard, Instant::now()));
        scriibe_platform::open::open(&url);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_is_taken_once_and_never_shown_by_debug() {
        let sink = PrefillSink::default();
        assert_eq!(
            sink.add_to_dictionary(SelectedText::new("cri be"), None),
            Err("Scriibe n'a pas pu ouvrir sa fenêtre"),
            "sans adresse, rien n'est gardé"
        );
        assert!(!sink.has_pending() && !sink.can_correct());
        *lock(&sink.pending) = Some((SelectedText::new("cri be"), Instant::now()));
        assert!(sink.has_pending());
        let text = sink.take().unwrap();
        assert_eq!(text.expose(), "cri be");
        assert!(!format!("{text:?}").contains("cri be"));
        assert!(!sink.has_pending() && sink.take().is_none());
    }

    #[test]
    fn an_old_request_is_dropped() {
        let sink = PrefillSink::default();
        *lock(&sink.pending) = Some((SelectedText::new("mot"), Instant::now() - KEEP - Duration::from_secs(1)));
        assert!(!sink.has_pending());
        assert!(sink.take().is_none());
    }

    fn origin() -> Origin {
        Origin { app: "TextEdit".into(), handle: 42, id: Some("com.apple.TextEdit".into()) }
    }

    #[test]
    fn the_origin_is_kept_for_one_correction_only_and_expires() {
        let sink = PrefillSink::default();
        sink.set_url("http://127.0.0.1:1/x/".into());
        // `open::open` lancerait le navigateur : on pose l'état comme la méthode le ferait.
        *lock(&sink.correction) = Some(Correction { origin: origin(), original: SelectedText::new("cri be"), at: Instant::now() });
        assert!(sink.can_correct());
        let (kept, original) = sink.take_correction().unwrap();
        assert_eq!(kept, origin());
        assert_eq!(original.expose(), "cri be");
        assert!(!sink.can_correct() && sink.take_correction().is_none(), "une seule correction par commande");
        *lock(&sink.correction) = Some(Correction {
            origin: origin(),
            original: SelectedText::new("mot"),
            at: Instant::now() - KEEP_CORRECTION - Duration::from_secs(1),
        });
        assert!(!sink.can_correct());
        assert!(sink.take_correction().is_none());
    }

    /// Tâche 2 de C1 : le clic sur la pastille ne retient que ce que le registre des menus connaît, et la page ne le prend qu'une fois.
    #[test]
    fn a_nav_request_needs_a_known_target_and_is_taken_once() {
        let sink = PrefillSink::default();
        // Sans adresse de l'interface ou avec une cible inconnue : rien n'est retenu ni ouvert (`open` lancerait le navigateur).
        assert!(!sink.request_nav("carte", "commandes-reformulation"));
        sink.set_url("http://127.0.0.1:1/x/".into());
        assert!(!sink.request_nav("carte", "n-existe-pas"));
        assert!(!sink.request_nav("page", "n-existe-pas"));
        assert!(!sink.request_nav("script", "commands"));
        assert!(!sink.has_nav() && sink.take_nav().is_none());
        *lock(&sink.nav) = Some(("carte:commandes-reformulation".into(), Instant::now()));
        assert!(sink.has_nav());
        assert_eq!(sink.take_nav(), Some(("carte".into(), "commandes-reformulation".into())));
        assert!(!sink.has_nav() && sink.take_nav().is_none(), "une seule fois");
        *lock(&sink.nav) = Some(("page:commands".into(), Instant::now() - KEEP - Duration::from_secs(1)));
        assert!(!sink.has_nav(), "une demande ancienne tombe");
    }
}
