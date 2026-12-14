//! Ouverture du micro : relance et formats de repli, sans `cpal` (testable avec une fausse horloge et de faux formats).
//!
//! Cause observée (tâche 1 du chantier C2) : après une dictée réussie, CoreAudio refuse parfois d'ouvrir le micro avec « The requested
//! stream configuration is not supported by the device », alors que le format demandé était celui que le micro venait d'annoncer ; la
//! tentative suivante, quelques secondes plus tard, réussit. On relit donc le format à chaque essai, on essaie les autres formats annoncés,
//! et on ne montre jamais à la personne le texte anglais du système : il reste dans la trace du journal.

use std::fmt::Debug;
use std::time::Duration;

/// Pauses avant le deuxième et le troisième essai : les essais tombent à 0, 250 et 750 ms.
pub const RETRY_PAUSES: [Duration; 2] = [Duration::from_millis(250), Duration::from_millis(500)];

/// Le message montré à la personne (la page le traduit : clé du pack de langue). Le texte du système va dans le journal seulement.
pub const MIC_UNAVAILABLE: &str =
    "Le micro n'a pas pu s'ouvrir : un autre programme l'utilise peut-être, ou il vient d'être reconfiguré. Débranche-le puis rebranche-le, et réessaie.";

/// Un essai raté : l'étape qui a échoué (lecture du format, ouverture, démarrage) et ce que le système en a dit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptError {
    pub step: &'static str,
    pub detail: String,
}

impl AttemptError {
    pub fn new(step: &'static str, detail: impl Into<String>) -> Self {
        Self { step, detail: detail.into() }
    }
}

/// Essaie chaque format dans l'ordre (le format par défaut du micro d'abord, puis les autres annoncés) jusqu'au premier qui s'ouvre.
pub fn try_formats<F: Debug, T>(formats: &[F], mut build: impl FnMut(&F) -> Result<T, String>) -> Result<T, AttemptError> {
    let mut refused = Vec::new();
    for format in formats {
        match build(format) {
            Ok(opened) => return Ok(opened),
            Err(e) => refused.push(format!("{format:?} → {e}")),
        }
    }
    let detail = if refused.is_empty() { "aucun format annoncé".to_string() } else { refused.join(" ; ") };
    Err(AttemptError::new("ouverture", detail))
}

/// Relance `attempt` après chaque pause de `pauses` tant qu'il échoue. Succès au premier essai : aucune pause. Échec persistant : la trace
/// de tous les essais (étape, détail, délai écoulé), pour le journal.
pub fn open_with_retry<T>(
    pauses: &[Duration],
    sleep: &mut dyn FnMut(Duration),
    attempt: &mut dyn FnMut() -> Result<T, AttemptError>,
) -> Result<T, String> {
    let mut trace = Vec::new();
    let mut elapsed = Duration::ZERO;
    let mut next = 0;
    loop {
        match attempt() {
            Ok(opened) => return Ok(opened),
            Err(e) => trace.push(format!("essai {} à {} ms, étape « {} » : {}", trace.len() + 1, elapsed.as_millis(), e.step, e.detail)),
        }
        match pauses.get(next) {
            Some(pause) => {
                sleep(*pause);
                elapsed += *pause;
                next += 1;
            }
            None => return Err(trace.join(" | ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Debug)]
    struct Fmt(u16, u32);

    #[test]
    fn opens_at_the_first_try_without_any_pause() {
        let slept = RefCell::new(Vec::new());
        let mut calls = 0;
        let r = open_with_retry(&RETRY_PAUSES, &mut |d| slept.borrow_mut().push(d), &mut || {
            calls += 1;
            Ok::<_, AttemptError>(7)
        });
        assert_eq!(r, Ok(7));
        assert_eq!(calls, 1);
        assert!(slept.borrow().is_empty());
    }

    #[test]
    fn a_passing_refusal_is_retried_and_then_opens() {
        let slept = RefCell::new(Vec::new());
        let mut calls = 0;
        let r = open_with_retry(&RETRY_PAUSES, &mut |d| slept.borrow_mut().push(d), &mut || {
            calls += 1;
            if calls < 3 {
                Err(AttemptError::new("ouverture", "The requested stream configuration is not supported"))
            } else {
                Ok(calls)
            }
        });
        assert_eq!(r, Ok(3));
        assert_eq!(*slept.borrow(), RETRY_PAUSES.to_vec());
    }

    #[test]
    fn a_persistent_refusal_gives_the_trace_of_every_try() {
        let slept = RefCell::new(Vec::new());
        let r: Result<(), String> = open_with_retry(&RETRY_PAUSES, &mut |d| slept.borrow_mut().push(d), &mut || {
            Err(AttemptError::new("lecture du format", "device busy"))
        });
        let trace = r.unwrap_err();
        assert_eq!(slept.borrow().len(), 2);
        assert!(trace.contains("essai 1 à 0 ms, étape « lecture du format » : device busy"), "{trace}");
        assert!(trace.contains("essai 2 à 250 ms"), "{trace}");
        assert!(trace.contains("essai 3 à 750 ms"), "{trace}");
    }

    #[test]
    fn the_default_format_is_refused_so_another_announced_format_is_taken() {
        let formats = [Fmt(1, 44_100), Fmt(1, 48_000)];
        let mut tried = Vec::new();
        let r = try_formats(&formats, |f| {
            tried.push((f.0, f.1));
            if f.1 == 48_000 {
                Ok(f.1)
            } else {
                Err("not supported".to_string())
            }
        });
        assert_eq!(r, Ok(48_000));
        assert_eq!(tried, vec![(1, 44_100), (1, 48_000)]);
    }

    #[test]
    fn every_format_refused_names_them_all_in_the_error() {
        let formats = [Fmt(1, 44_100), Fmt(2, 48_000)];
        let e = try_formats::<_, ()>(&formats, |_| Err("not supported".to_string())).unwrap_err();
        assert_eq!(e.step, "ouverture");
        assert!(e.detail.contains("44100") && e.detail.contains("48000"), "{}", e.detail);
        assert_eq!(try_formats::<Fmt, ()>(&[], |_| Ok(())).unwrap_err().detail, "aucun format annoncé");
    }

    #[test]
    fn the_message_shown_never_carries_the_system_text() {
        assert!(!MIC_UNAVAILABLE.contains("configuration"));
        assert!(MIC_UNAVAILABLE.contains("Débranche-le"));
    }
}
