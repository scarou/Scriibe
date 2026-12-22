//! Micro : `cpal` (WASAPI sous Windows, ALSA sous Linux). Le flux vit sur un fil à lui (`Stream` n'est pas `Send` sur tous les systèmes) et verse ses tampons dans
//! un `Capture`, qui mélange les canaux, passe à 16 kHz et mesure le niveau.

use crate::audio::{Capture, LevelListener, Recorder, Recording, StartInfo, SKIPPED_SECONDS, SKIPPED_SECONDS_WINDOWS};
use crate::mic_open::{open_on_thread, open_with_retry, try_formats, AttemptError, MIC_UNAVAILABLE, OPEN_TIMEOUT, RETRY_PAUSES};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, SupportedStreamConfig};
use scriibe_core::microphone::Microphone;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

#[derive(Default)]
struct Shared {
    listener: Mutex<Option<LevelListener>>,
    description: Mutex<String>,
}

/// Ce qui appartient à une seule ouverture : une ouverture abandonnée (délai dépassé) qui aboutit tard écrit dans la sienne, pas dans
/// celle de la dictée suivante.
#[derive(Default)]
struct Session {
    capture: Mutex<Option<Capture>>,
    /// Trace de l'ouverture refusée (journal).
    trace: Mutex<String>,
}

impl Session {
    fn push(&self, shared: &Shared, samples: &[f32], channels: usize) {
        let level = lock(&self.capture).as_mut().map(|c| c.push(samples, channels));
        if let Some(level) = level {
            let listener = lock(&shared.listener).clone();
            if let Some(listener) = listener {
                listener(level);
            }
        }
    }
}

struct Running {
    stop: Sender<()>,
    thread: JoinHandle<()>,
}

#[derive(Default)]
pub struct CpalRecorder {
    shared: Arc<Shared>,
    running: Mutex<Option<Running>>,
    session: Mutex<Arc<Session>>,
    /// La dernière liste des micros et son heure (Linux : chaque parcours d'ALSA écrit des lignes d'erreur sur le terminal et la page
    /// redemande la liste à chaque rafraîchissement ; quelques secondes de mémoire suffisent).
    listed: Mutex<Option<(std::time::Instant, Vec<Microphone>)>>,
}

/// Durée pendant laquelle la liste des micros est gardée en mémoire (Linux seulement).
const MICROPHONES_CACHE: Duration = Duration::from_secs(5);

fn device_name(device: &Device) -> String {
    device.name().unwrap_or_else(|_| "micro sans nom".into())
}

fn is_bluetooth(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("bluetooth") || n.contains("hands-free") || n.contains("airpods")
}

/// Un format que le micro annonce, avec une écriture courte pour la trace du journal.
struct Candidate(SupportedStreamConfig);

impl std::fmt::Debug for Candidate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} canal(aux) {} Hz {:?}", self.0.channels(), self.0.sample_rate().0, self.0.sample_format())
    }
}

/// Un essai d'ouverture : relit le format par défaut du micro (il peut avoir changé depuis l'essai précédent), puis, s'il est refusé,
/// essaie chaque autre format annoncé à sa fréquence maximale. `Capture` mélange les canaux et passe à 16 kHz : tout format convient.
fn attempt(device: &Device, shared: &Arc<Shared>, session: &Arc<Session>) -> Result<(Stream, String), AttemptError> {
    let mut formats = Vec::new();
    let mut read_error = None;
    match device.default_input_config() {
        Ok(config) => formats.push(Candidate(config)),
        Err(e) => read_error = Some(e.to_string()),
    }
    if let Ok(supported) = device.supported_input_configs() {
        for range in supported {
            let config = range.with_max_sample_rate();
            if !formats.iter().any(|c| c.0 == config) {
                formats.push(Candidate(config));
            }
        }
    }
    if formats.is_empty() {
        return Err(AttemptError::new("lecture du format", read_error.unwrap_or_else(|| "aucun format annoncé".into())));
    }
    let mut taken = None;
    let stream = try_formats(&formats, |candidate| {
        let stream = build(device, shared, session, &candidate.0)?;
        taken = Some(format!("{} Hz, {} canal(aux)", candidate.0.sample_rate().0, candidate.0.channels()));
        Ok(stream)
    })?;
    stream.play().map_err(|e| AttemptError::new("démarrage", e.to_string()))?;
    Ok((stream, format!("{}, {}", device_name(device), taken.unwrap_or_default())))
}

/// Ouvre le flux d'un micro, avec relance (`mic_open`). Erreur : la trace complète, pour le journal.
fn open(device: &Device, shared: &Arc<Shared>, session: &Arc<Session>) -> Result<(Stream, String), String> {
    open_with_retry(&RETRY_PAUSES, &mut std::thread::sleep, &mut || attempt(device, shared, session)).map_err(|trace| {
        let announced: Vec<String> = device
            .supported_input_configs()
            .map(|all| {
                all.map(|r| format!("{}c {}–{} Hz {:?}", r.channels(), r.min_sample_rate().0, r.max_sample_rate().0, r.sample_format()))
                    .collect()
            })
            .unwrap_or_default();
        format!("micro « {} », formats annoncés [{}], {trace}", device_name(device), announced.join(" ; "))
    })
}

/// Pose le flux d'un micro dans un format donné. Erreur : le texte du système (pour la trace seulement).
fn build(device: &Device, shared: &Arc<Shared>, session: &Arc<Session>, config: &SupportedStreamConfig) -> Result<Stream, String> {
    let channels = usize::from(config.channels());
    let rate = config.sample_rate().0;
    // Windows : le « bang » de certains pilotes à l'ouverture du flux (voir `audio.rs`) ; ailleurs, le seuil de Scribe.
    let skip = if cfg!(windows) { SKIPPED_SECONDS_WINDOWS } else { SKIPPED_SECONDS };
    *lock(&session.capture) = Some(Capture::with_skip(rate, skip));
    let on_error = |e| eprintln!("micro : erreur du flux ({e})");
    let target = (Arc::clone(shared), Arc::clone(session));
    let built = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[f32], _| target.1.push(&target.0, data, channels),
            on_error,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[i16], _| {
                let floats: Vec<f32> = data.iter().map(|s| f32::from(*s) / 32768.0).collect();
                target.1.push(&target.0, &floats, channels);
            },
            on_error,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[u16], _| {
                let floats: Vec<f32> = data.iter().map(|s| (f32::from(*s) - 32768.0) / 32768.0).collect();
                target.1.push(&target.0, &floats, channels);
            },
            on_error,
            None,
        ),
        other => return Err(format!("format audio non pris en charge ({other:?})")),
    };
    built.map_err(|e| e.to_string())
}

impl Recorder for CpalRecorder {
    fn microphones(&self) -> Vec<Microphone> {
        if cfg!(target_os = "linux") {
            if let Some((when, list)) = lock(&self.listed).as_ref() {
                if when.elapsed() < MICROPHONES_CACHE {
                    return list.clone();
                }
            }
        }
        let host = cpal::default_host();
        let list: Vec<Microphone> = host
            .input_devices()
            .map(|devices| {
                devices
                    .enumerate()
                    .map(|(i, d)| {
                        let name = device_name(&d);
                        Microphone { id: i as i64, uid: name.clone(), bluetooth: is_bluetooth(&name), name }
                    })
                    .collect()
            })
            .unwrap_or_default();
        if cfg!(target_os = "linux") {
            *lock(&self.listed) = Some((std::time::Instant::now(), list.clone()));
        }
        list
    }

    fn start(&self, microphone_uid: &str) -> Result<StartInfo, String> {
        let _ = self.stop();
        let session = Arc::new(Session::default());
        *lock(&self.session) = Arc::clone(&session);
        let uid = microphone_uid.to_string();
        let shared = Arc::clone(&self.shared);
        let opened = open_on_thread(OPEN_TIMEOUT, move || {
            let host = cpal::default_host();
            let mut fallback = None;
            let chosen = if uid.is_empty() {
                None
            } else {
                let found = host.input_devices().ok().and_then(|mut all| all.find(|d| device_name(d) == uid));
                if found.is_none() {
                    fallback = Some("absent".to_string());
                }
                found
            };
            let mut traces = Vec::new();
            let first = chosen.as_ref().map(|d| open(d, &shared, &session));
            let opened = match first {
                Some(Ok(ok)) => Ok(ok),
                other => {
                    if let Some(Err(e)) = other {
                        fallback = Some("en échec au démarrage".to_string());
                        traces.push(e);
                    }
                    match host.default_input_device() {
                        Some(device) => open(&device, &shared, &session).map_err(|trace| {
                            traces.push(trace);
                            MIC_UNAVAILABLE.to_string()
                        }),
                        None => Err("Aucun micro disponible".to_string()),
                    }
                }
            };
            if opened.is_err() || !traces.is_empty() {
                let visible = host.input_devices().map(|all| all.map(|d| device_name(&d)).collect::<Vec<_>>().join(" ; "));
                traces.push(format!("micros visibles : [{}]", visible.unwrap_or_default()));
                *lock(&session.trace) = traces.join(" || ");
            }
            opened.map(|(stream, description)| (stream, StartInfo { description, fallback }))
        })?;
        *lock(&self.shared.description) = opened.info.description.clone();
        *lock(&self.running) = Some(Running { stop: opened.stop, thread: opened.thread });
        Ok(opened.info)
    }

    fn stop(&self) -> Recording {
        let running = lock(&self.running).take();
        if let Some(running) = running {
            let _ = running.stop.send(());
            let _ = running.thread.join();
        }
        match lock(&lock(&self.session).capture).take() {
            Some(capture) => capture.finish(),
            None => Recording { wav: crate::audio::wav(&[]), duration: 0.0, level: 0.0, gain: 1.0 },
        }
    }

    fn loudest_so_far(&self) -> f32 {
        lock(&lock(&self.session).capture).as_ref().map_or(0.0, Capture::loudest)
    }

    fn input_description(&self) -> String {
        lock(&self.shared.description).clone()
    }

    fn open_failure_trace(&self) -> String {
        std::mem::take(&mut *lock(&lock(&self.session).trace))
    }

    fn set_level_listener(&self, listener: Option<LevelListener>) {
        *lock(&self.shared.listener) = listener;
    }
}
