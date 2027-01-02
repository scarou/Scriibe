//! « Tester » une version d'un moteur (cadrage C3, § 5) : les mêmes requêtes que la dictée, passées d'abord à la version en service puis à
//! la version testée, chacune dans son propre serveur sur un port de réserve (un seul moteur chargé à la fois, R14). Rien n'est basculé,
//! rien n'est écrit, rien ne sort de l'ordinateur ; le résultat reste en mémoire.
//!
//! Ce module ne décide de rien : il mesure (durée, vitesse, texte) et résume (médianes, textes identiques, mots justes). Le verdict
//! « meilleur » n'existe pas : la personne juge.

use crate::http::HttpRequest;
use crate::server::{EngineServer, Launcher, Runtime};
use crate::whisper::{self, SHORT_AUDIO_CTX, SHORT_MAX_SECONDS, WARM_UP_SECONDS};
use scriibe_core::settings::DictationLanguage;
use serde_json::{json, Value};
use std::time::Duration;

/// Une requête de mise au propre : les messages que la dictée enverrait et la longueur de réponse permise.
#[derive(Debug, Clone)]
pub struct LlamaPrompt {
    pub messages: Vec<(String, String)>,
    pub max_tokens: usize,
}

/// Ce que donne une phrase passée à une version.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    /// Durée de la réponse (le chargement du modèle et la phrase de chauffe ne comptent pas).
    pub millis: u64,
    /// Jetons par seconde : `timings.predicted_per_second` de `llama-server` quand il est là, sinon jetons / durée.
    pub speed: Option<f64>,
    pub text: String,
    /// Pourquoi cette phrase n'a pas de résultat (le texte est alors vide).
    pub error: Option<String>,
    /// Mémoire occupée par le serveur de cette version, modèle chargé, relevée après les phrases (la même pour toutes).
    pub memory: Option<u64>,
}

impl Measure {
    fn failed(reason: impl Into<String>) -> Self {
        Self { millis: 0, speed: None, text: String::new(), error: Some(reason.into()), memory: None }
    }
}

/// Note dans chaque mesure la mémoire du serveur encore en marche.
fn note_memory(rt: &Runtime, needles: &[String], measures: &mut [Measure]) {
    let memory = rt.spawner.memory_matching(needles);
    measures.iter_mut().for_each(|m| m.memory = memory);
}

const REQUEST_LIMIT: Duration = Duration::from_secs(120);

fn elapsed(rt: &Runtime, since: Duration) -> Duration {
    rt.clock.now().saturating_sub(since)
}

/// Passe `prompts` à la version servie par `launcher` : démarrage, une requête de chauffe non comptée, puis chaque phrase ; `stop` est
/// relu **avant** chaque phrase (une dictée a commencé : le test s'arrête, ce qui est mesuré reste). Le serveur est toujours arrêté à la fin.
pub fn run_llama<L: Launcher>(
    rt: &Runtime,
    launcher: L,
    model: &str,
    label: &str,
    warm: &LlamaPrompt,
    prompts: &[LlamaPrompt],
    stop: &dyn Fn() -> bool,
) -> Result<Vec<Measure>, String> {
    let port = launcher.config().port;
    let needles = launcher.config().orphan_needles.clone();
    let server = EngineServer::new(launcher, rt.clone());
    if let Err(e) = server.ensure_running(model) {
        server.stop();
        return Err(e.to_string());
    }
    let ask = |prompt: &LlamaPrompt| llama_request(rt, port, label, prompt);
    // Chauffe : le premier appel paie l'initialisation (carte graphique, lecture du prompt).
    let _ = ask(warm);
    let mut out = Vec::new();
    for prompt in prompts {
        if stop() {
            break;
        }
        out.push(ask(prompt));
    }
    note_memory(rt, &needles, &mut out);
    server.stop();
    Ok(out)
}

/// Une requête de mise au propre, comme `Cleaner::complete_on` : température 0, `max_tokens` de la dictée, `reasoning_effort` coupé.
fn llama_request(rt: &Runtime, port: u16, label: &str, prompt: &LlamaPrompt) -> Measure {
    let body = json!({
        "model": label,
        "temperature": 0,
        "max_tokens": prompt.max_tokens.max(200),
        "messages": prompt.messages.iter().map(|(role, content)| json!({"role": role, "content": content})).collect::<Vec<_>>(),
        "reasoning_effort": "none",
    });
    let request = HttpRequest::post(format!("http://127.0.0.1:{port}/v1/chat/completions"), body.to_string().into_bytes(), REQUEST_LIMIT)
        .header("Content-Type", "application/json");
    let started = rt.clock.now();
    let response = match rt.http.send(request) {
        Ok(r) => r,
        Err(e) => return Measure::failed(format!("pas de réponse ({})", e.0)),
    };
    let took = elapsed(rt, started);
    let status = response.status;
    if status != 200 {
        return Measure::failed(format!("réponse {status}"));
    }
    let Ok(json) = serde_json::from_slice::<Value>(&response.body) else { return Measure::failed("réponse illisible") };
    let choice = &json["choices"][0];
    let Some(content) = choice["message"]["content"].as_str() else { return Measure::failed("réponse illisible") };
    if choice["finish_reason"].as_str() == Some("length") {
        return Measure::failed("réponse coupée");
    }
    let speed = json["timings"]["predicted_per_second"].as_f64().or_else(|| {
        let tokens = json["usage"]["completion_tokens"].as_f64()?;
        (took > Duration::ZERO).then_some(tokens / took.as_secs_f64())
    });
    Measure { millis: took.as_millis() as u64, speed, text: scriibe_core::cleaner::strip(content), error: None, memory: None }
}

/// Passe les enregistrements `wavs` à la version servie par `launcher` (même modèle, même langue, mêmes options que la dictée) : une
/// seconde de silence de chauffe non comptée, puis chaque prise. `stop` : comme pour llama.
pub fn run_whisper<L: Launcher>(
    rt: &Runtime,
    launcher: L,
    model: &str,
    language: DictationLanguage,
    wavs: &[Vec<u8>],
    stop: &dyn Fn() -> bool,
) -> Result<Vec<Measure>, String> {
    let port = launcher.config().port;
    let needles = launcher.config().orphan_needles.clone();
    let server = EngineServer::new(launcher, rt.clone());
    if let Err(e) = server.ensure_running(model) {
        server.stop();
        return Err(e.to_string());
    }
    let _ = whisper_request(rt, port, &whisper::silent_wav(WARM_UP_SECONDS), language);
    let mut out = Vec::new();
    for wav in wavs {
        if stop() {
            break;
        }
        out.push(whisper_request(rt, port, wav, language));
    }
    note_memory(rt, &needles, &mut out);
    server.stop();
    Ok(out)
}

/// Une prise du test, comme la dictée : prise courte en contexte réduit, refaite en plein contexte si la réponse se répète
/// (`repeats_itself`) ; sans cette reprise, le test montrait des boucles que la dictée réelle ne produit pas (essai du 15/12, D8).
fn whisper_request(rt: &Runtime, port: u16, wav: &[u8], language: DictationLanguage) -> Measure {
    let short = whisper::wav_seconds(wav).is_some_and(|s| s <= SHORT_MAX_SECONDS);
    let first = whisper_request_with(rt, port, wav, language, short.then_some(SHORT_AUDIO_CTX));
    if short && first.error.is_none() && whisper::repeats_itself(&first.text) {
        let again = whisper_request_with(rt, port, wav, language, None);
        if again.error.is_none() {
            return Measure { millis: first.millis + again.millis, ..again };
        }
    }
    first
}

fn whisper_request_with(rt: &Runtime, port: u16, wav: &[u8], language: DictationLanguage, audio_ctx: Option<u32>) -> Measure {
    let boundary = "scriibe-test";
    let body = whisper::multipart_body(boundary, wav, language, &[], audio_ctx);
    let request = HttpRequest::post(format!("http://127.0.0.1:{port}/inference"), body, Duration::from_secs(60))
        .header("Content-Type", format!("multipart/form-data; boundary={boundary}"));
    let started = rt.clock.now();
    let response = match rt.http.send(request) {
        Ok(r) => r,
        Err(e) => return Measure::failed(format!("pas de réponse ({})", e.0)),
    };
    let took = elapsed(rt, started);
    let status = response.status;
    if status != 200 {
        return Measure::failed(format!("réponse {status}"));
    }
    let text = serde_json::from_slice::<Value>(&response.body).ok().and_then(|j| j["text"].as_str().map(whisper::clean));
    match text {
        Some(text) => Measure { millis: took.as_millis() as u64, speed: None, text, error: None, memory: None },
        None => Measure::failed("réponse illisible"),
    }
}

/// Les trois phrases que la personne lit pour tester whisper.cpp : courtes, avec des mots que le moteur peut manquer. L'anglais et
/// l'espagnol ont les leurs ; toute autre langue dictée lit les françaises.
pub fn whisper_phrases(language: DictationLanguage) -> [&'static str; 3] {
    if language == DictationLanguage::EN {
        [
            "Hello, I would like to book a table for four people on Saturday evening.",
            "Could you send me the report before Thursday noon, please?",
            "It was sunny this morning, so we went for a walk by the lake.",
        ]
    } else if language == DictationLanguage::ES {
        [
            "Hola, quisiera reservar una mesa para cuatro personas el sábado por la noche.",
            "¿Puedes enviarme el informe antes del jueves a mediodía, por favor?",
            "Esta mañana hacía buen tiempo, así que fuimos a pasear junto al lago.",
        ]
    } else {
        [
            "Bonjour, je voudrais réserver une table pour quatre personnes samedi soir.",
            "Peux-tu m'envoyer le rapport avant jeudi midi, s'il te plaît ?",
            "Il faisait beau ce matin, alors nous sommes allés marcher au bord du lac.",
        ]
    }
}

/// Les mots justes (mots significatifs, comme le banc de dictée), de 0 à 1 : les mots attendus retrouvés, **moins les mots en trop**.
/// Chaque mot attendu ne compte qu'une fois par occurrence ; la part est rapportée au plus grand des deux textes, si bien qu'un mot
/// ou une phrase répétés (boucle de whisper) font baisser le score au lieu de le laisser à 100 %.
pub fn words_right(expected: &str, heard: &str) -> f64 {
    use scriibe_core::text::significant_word_list as words;
    let (want, got) = (words(expected), words(heard));
    if want.is_empty() && got.is_empty() {
        return 1.0;
    }
    let mut left = got.clone();
    let matched = want
        .iter()
        .filter(|w| match left.iter().position(|g| g == *w) {
            Some(at) => {
                left.swap_remove(at);
                true
            }
            None => false,
        })
        .count();
    matched as f64 / want.len().max(got.len()) as f64
}

/// Médiane d'une liste (la moyenne des deux du milieu si elle est paire) ; `None` si elle est vide.
pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let middle = sorted.len() / 2;
    Some(if sorted.len() % 2 == 1 { sorted[middle] } else { (sorted[middle - 1] + sorted[middle]) / 2.0 })
}

/// Le résumé d'un côté : durée et vitesse médianes sur les phrases qui ont abouti.
pub fn side_summary(measures: &[Measure]) -> Value {
    let done: Vec<&Measure> = measures.iter().filter(|m| m.error.is_none()).collect();
    let millis: Vec<f64> = done.iter().map(|m| m.millis as f64).collect();
    let speeds: Vec<f64> = done.iter().filter_map(|m| m.speed).collect();
    json!({"done": done.len(), "median_millis": median(&millis), "median_speed": median(&speeds)})
}

/// Le texte de A et celui de B sont-ils identiques (à la casse et aux espaces près) ? Faux si l'un des deux a échoué.
pub fn same_text(a: &Measure, b: &Measure) -> bool {
    let fold = |m: &Measure| m.text.split_whitespace().collect::<Vec<_>>().join(" ");
    a.error.is_none() && b.error.is_none() && fold(a) == fold(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_median_takes_the_middle_value_or_the_mean_of_the_two_middle_ones() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), Some(2.5));
    }

    #[test]
    fn a_failed_phrase_counts_for_neither_median_nor_identical_text() {
        let ok = |millis, text: &str| Measure { millis, speed: Some(10.0), text: text.into(), error: None, memory: None };
        let measures = [ok(100, "a"), Measure::failed("réponse 500"), ok(300, "b")];
        let summary = side_summary(&measures);
        assert_eq!(summary["done"], 2);
        assert_eq!(summary["median_millis"], 200.0);
        assert!(!same_text(&measures[0], &measures[1]));
        assert!(same_text(&ok(1, "Bonjour  toi"), &ok(2, "Bonjour toi")));
    }

    #[test]
    fn words_right_is_the_share_of_the_displayed_words_that_were_heard() {
        assert_eq!(words_right("il faisait beau ce matin", "il faisait beau ce matin"), 1.0);
        assert!(words_right("il faisait beau ce matin", "il faisait chaud") < 1.0);
        assert_eq!(words_right("", ""), 1.0);
    }

    /// D7 : une phrase répétée (boucle d'hallucination de whisper) ou un mot ajouté ne laissent plus le score à 100 %.
    #[test]
    fn words_right_counts_the_extra_and_repeated_words_too() {
        let phrase = "Bonjour, je voudrais réserver une table pour quatre personnes samedi soir.";
        assert_eq!(words_right(phrase, phrase), 1.0);
        let looped = [phrase; 9].join(" ");
        assert!(words_right(phrase, &looped) < 0.2, "{}", words_right(phrase, &looped));
        let one_more = format!("{phrase} merci beaucoup");
        let score = words_right(phrase, &one_more);
        assert!(score < 1.0 && score > 0.7, "{score}");
        // L'ordre ne compte pas, et la casse non plus.
        assert_eq!(words_right("beau matin", "MATIN beau"), 1.0);
        assert_eq!(whisper_phrases(DictationLanguage::MULTI), whisper_phrases(DictationLanguage::FR));
    }
}
