//! Ouverture du micro : relance et formats de repli, sans `cpal` (testable avec une fausse horloge et de faux formats).
//!
//! Cause observée (tâche 1 du chantier C2) : après une dictée réussie, CoreAudio refuse parfois d'ouvrir le micro avec « The requested
//! stream configuration is not supported by the device », alors que le format demandé était celui que le micro venait d'annoncer ; la
//! tentative suivante, quelques secondes plus tard, réussit. On relit donc le format à chaque essai, on essaie les autres formats annoncés,
//! et on ne montre jamais à la personne le texte anglais du système : il reste dans la trace du journal.

use std::fmt::Debug;
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

/// Pauses avant le deuxième et le troisième essai : les essais tombent à 0, 250 et 750 ms.
pub const RETRY_PAUSES: [Duration; 2] = [Duration::from_millis(250), Duration::from_millis(500)];

/// Le message montré à la personne (la page le traduit : clé du pack de langue). Le texte du système va dans le journal seulement.
pub const MIC_UNAVAILABLE: &str =
    "Le micro n'a pas pu s'ouvrir : un autre programme l'utilise peut-être, ou il vient d'être reconfiguré. Débranche-le puis rebranche-le, et réessaie.";

/// Temps laissé au micro pour s'ouvrir avant d'abandonner.
pub const OPEN_TIMEOUT: Duration = Duration::from_secs(10);

/// Délai dépassé sous Windows : un antivirus (Kaspersky constaté) retient l'ouverture tant que la personne n'a pas répondu à sa fenêtre.
pub const MIC_TIMEOUT_WINDOWS: &str =
    "Le micro ne s'est pas ouvert à temps. Ton antivirus attend peut-être ton accord : cherche sa fenêtre, autorise Scriibe, puis réessaie.";

/// Délai dépassé sous Mac et Linux.
pub const MIC_TIMEOUT_OTHER: &str =
    "Le micro ne s'est pas ouvert à temps. Réponds à une éventuelle demande d'autorisation, ou débranche puis rebranche le micro, et réessaie.";

/// Le message de délai dépassé pour ce système.
pub const MIC_TIMEOUT: &str = if cfg!(windows) { MIC_TIMEOUT_WINDOWS } else { MIC_TIMEOUT_OTHER };

/// Un micro ouvert, tenu par son fil : `stop` puis `thread` pour le fermer.
#[derive(Debug)]
pub struct Opened<I> {
    pub info: I,
    pub stop: Sender<()>,
    pub thread: JoinHandle<()>,
}

/// Lance `open` sur un fil à lui, qui garde la poignée `H` (le flux, pas `Send` partout) jusqu'à l'arrêt. Au-delà de `timeout`, on abandonne :
/// le fil continue, et s'il finit par ouvrir le micro il le referme aussitôt, car plus personne ne tient `stop`.
pub fn open_on_thread<H: 'static, I: Send + 'static>(
    timeout: Duration,
    open: impl FnOnce() -> Result<(H, I), String> + Send + 'static,
) -> Result<Opened<I>, String> {
    let (ready_tx, ready_rx) = mpsc::channel::<Result<I, String>>();
    let (stop, stop_rx) = mpsc::channel::<()>();
    let thread = std::thread::Builder::new()
        .name("scriibe-micro".into())
        .spawn(move || match open() {
            Ok((handle, info)) => {
                if ready_tx.send(Ok(info)).is_ok() {
                    // Rend la main à l'arrêt, ou tout de suite si l'ouverture a été abandonnée (`stop` est alors détruit).
                    let _ = stop_rx.recv();
                }
                drop(handle);
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e));
            }
        })
        .map_err(|e| format!("fil du micro : {e}"))?;
    match ready_rx.recv_timeout(timeout) {
        Ok(Ok(info)) => Ok(Opened { info, stop, thread }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => Err(MIC_TIMEOUT.to_string()),
    }
}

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

    /// Une poignée qui signale sa destruction : tient lieu du flux du micro.
    struct Handle(Sender<()>);

    impl Drop for Handle {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    #[test]
    fn a_late_opening_is_abandoned_and_releases_the_micro_without_hindering_the_next_one() {
        let (gate_tx, gate_rx) = mpsc::channel::<()>();
        let (dropped_tx, dropped_rx) = mpsc::channel();
        let late = open_on_thread(Duration::from_millis(20), move || {
            let _ = gate_rx.recv();
            Ok((Handle(dropped_tx), 1))
        });
        assert_eq!(late.unwrap_err(), MIC_TIMEOUT);

        // La dictée suivante s'ouvre alors que la première est encore retenue.
        let (next_dropped_tx, next_dropped_rx) = mpsc::channel();
        let next = open_on_thread(OPEN_TIMEOUT, move || Ok((Handle(next_dropped_tx), 2))).unwrap();
        assert_eq!(next.info, 2);

        gate_tx.send(()).unwrap();
        dropped_rx.recv_timeout(Duration::from_secs(5)).expect("le micro ouvert trop tard est refermé");
        assert!(next_dropped_rx.try_recv().is_err(), "la dictée suivante garde son micro");
        next.stop.send(()).unwrap();
        next.thread.join().unwrap();
        assert!(next_dropped_rx.try_recv().is_ok());
    }

    #[test]
    fn an_opening_error_comes_back_as_it_is() {
        let r = open_on_thread::<(), ()>(OPEN_TIMEOUT, || Err("Aucun micro disponible".into()));
        assert_eq!(r.unwrap_err(), "Aucun micro disponible");
    }

    #[test]
    fn only_the_windows_timeout_message_names_the_antivirus() {
        assert!(MIC_TIMEOUT_WINDOWS.contains("antivirus"));
        assert!(!MIC_TIMEOUT_OTHER.contains("antivirus"));
        assert_eq!(MIC_TIMEOUT, if cfg!(windows) { MIC_TIMEOUT_WINDOWS } else { MIC_TIMEOUT_OTHER });
    }

    #[test]
    fn the_timeout_messages_are_translated_in_every_pack() {
        for pack in [include_str!("../../../langues/en/interface.json"), include_str!("../../../langues/es/interface.json")] {
            for message in [MIC_TIMEOUT_WINDOWS, MIC_TIMEOUT_OTHER] {
                assert!(pack.contains(&format!("\"{message}\": \"")), "{message}");
            }
        }
    }
}
