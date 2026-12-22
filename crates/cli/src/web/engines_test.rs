//! « Tester » une version d'un moteur et la veille des nouvelles versions (cadrage C3, tâche 4).
//!
//! Tester : les mêmes requêtes que la dictée, passées à la version en service puis à la version testée (`scriibe_engines::compare`).
//! Rien n'est basculé ni écrit ; le résultat reste **en mémoire** jusqu'à la fermeture de Scriibe. Pour whisper.cpp, la personne lit trois
//! phrases au micro : l'audio reste en mémoire aussi, n'est jamais écrit ni envoyé.
//!
//! Veille : un clic, lecture seule (API des releases de GitHub), refusée avant toute requête en « hors ligne strict ».

use super::update;
use super::{engines_step, lock, trial, Context};
use crate::app::App;
use scriibe_core::bench_archive::word_diff;
use scriibe_core::cleaner::{self, PromptLanguage};
use scriibe_core::dictionary;
use scriibe_core::modes::RewriteMode;
use scriibe_core::settings::{AppSettings, CleanupEngine};
use scriibe_engines::compare::{self, LlamaPrompt, Measure};
use scriibe_engines::engine_update::{self, VERIFIED_FILE};
use scriibe_engines::fs::{FileSystem, RealFs, CURRENT_ENGINES_FILE};
use scriibe_engines::llama::LlamaLauncher;
use scriibe_engines::managed::{self, Binary, Origin};
use scriibe_engines::runtime::Log;
use scriibe_engines::trial::{self as engine_trial, RESERVE_LLAMA_PORT, RESERVE_WHISPER_PORT};
use scriibe_engines::upstream;
use scriibe_engines::watch::{self, Watch};
use scriibe_engines::whisper::WhisperLauncher;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Une prise de whisper.cpp dure 15 s au plus (la page l'arrête d'elle-même) ; le serveur en refuse une beaucoup plus longue.
pub const MAX_TAKE_SECONDS: f64 = 20.0;
const PHRASES: usize = 3;

/// Ce que la page voit d'un test en cours.
#[derive(Debug, Clone)]
struct Running {
    id: String,
    version: String,
    step: &'static str,
}

#[derive(Default)]
pub struct EngineTest {
    /// Les trois prises lues au micro pour whisper.cpp : en mémoire seulement.
    takes: Mutex<[Option<Vec<u8>>; PHRASES]>,
    running: Mutex<Option<Running>>,
    /// Le dernier résultat de chaque moteur (`llama`, `whisper`) : en mémoire seulement, pas d'historique.
    results: Mutex<HashMap<String, Value>>,
    watch: Watch,
}

/// Les deux dossiers à comparer : la version en service (A) et la version testée (B).
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub a_program: PathBuf,
    pub b_program: PathBuf,
    pub a: managed::ListedVersion,
    pub b: managed::ListedVersion,
}

/// Quelles versions comparer, d'après le disque : A est le moteur **géré** en service (un moteur du système n'est pas vérifié, donc pas
/// comparé), B une version du catalogue livré, installée (ou gardée comme précédente), de la même variante, et autre que A.
pub fn plan(engines: &Path, id: &str, version: &str) -> Result<Plan, String> {
    if id != "whisper" && id != "llama" {
        return Err("moteur inconnu".into());
    }
    let current_text = std::fs::read_to_string(engines.join(CURRENT_ENGINES_FILE)).ok();
    let current = managed::current_folder(current_text.as_deref(), id)
        .ok_or("Aucune version gérée par Scriibe n'est en service : rien à comparer")?;
    let (current_version, variant) = managed::describe_folder(&current);
    let variant = variant.ok_or("La version en service n'a pas de variante connue : rien à comparer")?;
    if current_version == version {
        return Err("C'est la version en service : choisis-en une autre à comparer".into());
    }
    let listed = upstream::listed(engines, id);
    let pick = |wanted: &str| listed.iter().find(|l| l.version == wanted).cloned();
    let b = pick(version).ok_or("Cette version n'est pas au catalogue de cette version de Scriibe")?;
    let a = pick(&current_version).unwrap_or(managed::ListedVersion {
        version: current_version.clone(),
        label: current_version.clone(),
        is_default: false,
        recommended: false,
        unverified: false,
    });
    let program = engines_step::program_name(id);
    let b_folder = managed::version_folder(engines, id, version, &variant).ok_or("version illisible")?;
    if !b_folder.join(VERIFIED_FILE).is_file() || !b_folder.join(program).is_file() {
        return Err("Cette version n'est pas installée : installe-la d'abord".into());
    }
    let a_folder = engines.join(id).join(&current);
    Ok(Plan { a_program: a_folder.join(program), b_program: b_folder.join(program), a, b })
}

/// Les requêtes de la dictée pour les phrases types du mode Simple (celui des exemples fidèles), dans la langue de dictée en cours :
/// dictionnaire et signes dictés appliqués avant le modèle, comme en vraie dictée.
fn llama_prompts(ctx: &App, settings: &AppSettings) -> (LlamaPrompt, Vec<(String, LlamaPrompt)>) {
    let mut settings = settings.clone();
    settings.rewrite_mode = RewriteMode::Simple;
    settings.custom_mode_id = None;
    let language = settings.language;
    let dictionary = ctx.config.dictionary();
    let make = |line: &str| LlamaPrompt {
        messages: cleaner::messages_in(line, &dictionary.words, &settings.active_profile(), PromptLanguage::of(language))
            .into_iter()
            .map(|m| (m.role.to_string(), m.content))
            .collect(),
        max_tokens: line.chars().count(),
    };
    let warm = LlamaPrompt {
        messages: cleaner::warm_up_messages(&settings, &dictionary.words, None)
            .into_iter()
            .map(|m| (m.role.to_string(), m.content))
            .collect(),
        max_tokens: 1,
    };
    let prompts = trial::sample_list(&settings, language)
        .into_iter()
        .map(|sample| {
            let line = dictionary::apply(&dictionary, &sample, settings.list_bullet, true).text;
            let prompt = make(&line);
            (sample, prompt)
        })
        .collect();
    (warm, prompts)
}

fn measure_json(m: &Measure, extra: Value) -> Value {
    let mut out = json!({"millis": m.millis, "speed": m.speed, "text": m.text, "error": m.error, "memory": m.memory});
    if let (Some(base), Some(more)) = (out.as_object_mut(), extra.as_object()) {
        base.extend(more.clone());
    }
    out
}

fn version_json(v: &managed::ListedVersion) -> Value {
    json!({"version": v.version, "label": v.label})
}

/// Le résultat d'un test llama.cpp : un tableau phrase par phrase, A | B, et la synthèse. `accept` : le verdict des garde-fous de Scriibe
/// sur la sortie d'une phrase (même code que la dictée). Pas de verdict « meilleur » : la personne juge.
pub fn llama_result(
    plan: &Plan,
    samples: &[String],
    a: &[Measure],
    b: &[Measure],
    accept: &dyn Fn(&str, &str) -> bool,
    partial: bool,
) -> Value {
    let n = a.len().min(b.len());
    let mut identical = 0;
    let (mut accepted_a, mut accepted_b) = (0, 0);
    let rows: Vec<Value> = (0..n)
        .map(|i| {
            let same = compare::same_text(&a[i], &b[i]);
            let (ok_a, ok_b) =
                (a[i].error.is_none() && accept(&samples[i], &a[i].text), b[i].error.is_none() && accept(&samples[i], &b[i].text));
            identical += usize::from(same);
            accepted_a += usize::from(ok_a);
            accepted_b += usize::from(ok_b);
            let (old, new) = word_diff(&a[i].text, &b[i].text);
            json!({
                "sample": samples[i],
                "a": measure_json(&a[i], json!({"accepted": ok_a})),
                "b": measure_json(&b[i], json!({"accepted": ok_b})),
                "identical": same,
                "diff": if same { Value::Null } else { json!({"a": old, "b": new}) },
            })
        })
        .collect();
    json!({
        "ok": true, "engine": "llama", "a": version_json(&plan.a), "b": version_json(&plan.b), "partial": partial || n < samples.len(),
        "rows": rows,
        "summary": {"a": compare::side_summary(&a[..n]), "b": compare::side_summary(&b[..n]),
                    "identical": identical, "of": n, "accepted_a": accepted_a, "accepted_b": accepted_b},
    })
}

/// Le résultat d'un test whisper.cpp : une ligne par prise lue (ou la seule seconde de silence quand aucune prise n'existe : le test
/// dit alors seulement « démarre et répond »).
pub fn whisper_result(plan: &Plan, phrases: &[Option<String>], a: &[Measure], b: &[Measure], partial: bool) -> Value {
    let n = a.len().min(b.len());
    let right =
        |expected: &Option<String>, m: &Measure| expected.as_ref().filter(|_| m.error.is_none()).map(|e| compare::words_right(e, &m.text));
    let mean = |list: Vec<Option<f64>>| {
        let values: Vec<f64> = list.into_iter().flatten().collect();
        (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
    };
    let mut identical = 0;
    let rows: Vec<Value> = (0..n)
        .map(|i| {
            let same = compare::same_text(&a[i], &b[i]);
            identical += usize::from(same);
            let (old, new) = word_diff(&a[i].text, &b[i].text);
            json!({
                "expected": phrases[i],
                "a": measure_json(&a[i], json!({"right": right(&phrases[i], &a[i])})),
                "b": measure_json(&b[i], json!({"right": right(&phrases[i], &b[i])})),
                "identical": same,
                "diff": if same { Value::Null } else { json!({"a": old, "b": new}) },
            })
        })
        .collect();
    let silence_only = phrases.iter().all(Option::is_none);
    json!({
        "ok": true, "engine": "whisper", "a": version_json(&plan.a), "b": version_json(&plan.b), "partial": partial || n < phrases.len(),
        "silence_only": silence_only, "rows": rows,
        "summary": {"a": compare::side_summary(&a[..n]), "b": compare::side_summary(&b[..n]), "identical": identical, "of": n,
                    "right_a": mean((0..n).map(|i| right(&phrases[i], &a[i])).collect()),
                    "right_b": mean((0..n).map(|i| right(&phrases[i], &b[i])).collect())},
    })
}

impl EngineTest {
    fn set_step(&self, step: &'static str) {
        if let Some(running) = lock(&self.running).as_mut() {
            running.step = step;
        }
    }

    /// Un test de version tourne-t-il ? (désinstaller refuse alors : le test se sert d'un dossier de version.)
    pub fn is_running(&self) -> bool {
        lock(&self.running).is_some()
    }

    /// L'état que la page relit tant qu'un test tourne : où on en est, les résultats gardés, les prises faites et les phrases à lire.
    pub fn state(&self, settings: &AppSettings) -> Value {
        let running = lock(&self.running).clone();
        let takes: Vec<bool> = lock(&self.takes).iter().map(Option::is_some).collect();
        json!({
            "running": running.map(|r| json!({"id": r.id, "version": r.version, "step": r.step})),
            "results": *lock(&self.results),
            "phrases": compare::whisper_phrases(settings.language),
            "recorded": takes,
        })
    }

    /// Garde la prise `index` (en mémoire) ; refusée si elle est beaucoup plus longue que prévu.
    pub fn keep_take(&self, index: usize, wav: Vec<u8>, seconds: f64) -> Result<(), String> {
        if index >= PHRASES {
            return Err("phrase inconnue".into());
        }
        if seconds > MAX_TAKE_SECONDS {
            return Err("Prise trop longue : 15 secondes au plus par phrase".into());
        }
        lock(&self.takes)[index] = Some(wav);
        Ok(())
    }

    /// Efface les prises et les résultats (l'audio ne reste pas plus longtemps que la personne ne le veut).
    pub fn clear(&self) {
        *lock(&self.takes) = Default::default();
        lock(&self.results).clear();
    }

    /// « Installer » une version vue par la veille : elle est notée dans `amont.json` (rien n'est encore téléchargé ; la page montre
    /// ensuite la source et la taille et demande confirmation). Le serveur choisit le fichier : la page ne donne jamais d'adresse.
    pub fn choose_upstream(&self, ctx: &Context, kind: &str) -> Value {
        let refused = |message: &str| json!({"ok": false, "error": message});
        if ctx.app.config.settings().strict_offline {
            return refused(&watch::WatchError::StrictOffline.message());
        }
        let (Some(report), Some(engines)) = (self.watch.kept(), scriibe_engines::engines_folder()) else {
            return refused("Cherche d'abord les nouvelles versions");
        };
        let (engine, seen) = match kind {
            "llama" => ("llama", &report.llama),
            "whisper" => ("whisper", &report.whisper),
            "unsloth" => ("llama", &report.unsloth),
            _ => return refused("moteur inconnu"),
        };
        let variant = engines_step::variant_in_service(&engines, engine);
        let Some(entry) = upstream::candidate(kind, seen, update::system_key(), &variant) else {
            return refused("Cet auteur ne publie pas de fichier pour cet ordinateur");
        };
        match upstream::add(&engines, &entry) {
            Ok(()) => json!({"ok": true, "engine": engine, "version": entry.version}),
            Err(e) => refused(&e.to_string()),
        }
    }

    /// La veille : un clic, lecture seule. Refusée avant toute requête en « hors ligne strict ».
    pub fn watch(&self, ctx: &Context, refresh: bool) -> Value {
        let strict = ctx.app.config.settings().strict_offline;
        let http = scriibe_engines::http::UreqHttp::default();
        let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
        match self.watch.check(&http, now, strict, refresh) {
            Ok(report) => {
                let mut view = report.to_json();
                // « 403 builds depuis b12864 » : l'écart entre la dernière build amont et la version par défaut du catalogue.
                for (engine, key) in [("llama", "llama"), ("unsloth", "unsloth")] {
                    let reference = managed::embedded_versions("llama").into_iter().find(|v| v.is_default).map(|v| v.version);
                    let latest = view[engine]["latest"]["tag"].as_str().map(str::to_string);
                    if let (Some(latest), Some(reference)) = (latest, reference) {
                        view[key]["builds_since"] = json!(watch::builds_since(&latest, &reference));
                        view[key]["reference"] = json!(reference);
                    }
                }
                // Ce qui s'installe directement sur cet ordinateur : le bouton de chaque ligne.
                if let Some(engines) = scriibe_engines::engines_folder() {
                    for (kind, engine, seen) in
                        [("llama", "llama", &report.llama), ("whisper", "whisper", &report.whisper), ("unsloth", "llama", &report.unsloth)]
                    {
                        let variant = engines_step::variant_in_service(&engines, engine);
                        let found = upstream::candidate(kind, seen, update::system_key(), &variant);
                        view[kind]["installable"] = json!(found.map(|e| json!({"tag": e.tag, "version": e.version})));
                    }
                }
                json!({"ok": true, "report": view})
            }
            Err(e) => json!({"ok": false, "error": e.message(), "strict": e == watch::WatchError::StrictOffline}),
        }
    }

    /// Lance le test en arrière-plan (la page relit `state`). Un seul test à la fois.
    pub fn start(self: &Arc<Self>, app: &Arc<App>, id: &str, version: &str) -> Result<(), String> {
        let engines = scriibe_engines::engines_folder().ok_or("dossier des moteurs introuvable")?;
        let plan = plan(&engines, id, version)?;
        if app.controller.is_recording() || app.controller.is_busy() {
            return Err("dictée en cours : réessaie quand elle est finie".into());
        }
        {
            let mut running = lock(&self.running);
            if running.is_some() {
                return Err("Un test est déjà en cours".into());
            }
            *running = Some(Running { id: id.to_string(), version: version.to_string(), step: "start" });
        }
        let (me, app, id) = (Arc::clone(self), Arc::clone(app), id.to_string());
        std::thread::spawn(move || {
            let outcome = me.run(&app, &id, &plan);
            let value = outcome.unwrap_or_else(|e| json!({"ok": false, "engine": id, "error": e}));
            lock(&me.results).insert(id.clone(), value);
            *lock(&me.running) = None;
        });
        Ok(())
    }

    fn run(&self, app: &Arc<App>, id: &str, plan: &Plan) -> Result<Value, String> {
        let _operation = engine_update::operation_lock();
        let log: Arc<dyn Log> = app.log.clone();
        let rt = engines_step::runtime(log.clone());
        let settings = app.config.settings();
        let data = app.config.folder().to_path_buf();
        // Un seul moteur chargé à la fois (R14) ; jamais pendant une dictée. Le serveur en service se relance à la prochaine dictée.
        engines_step::stop_if_idle(app, id)?;
        let stop = || app.controller.is_recording() || app.controller.is_busy();
        let model = engines_step::configured_model(id, &settings, &data);
        let fs: Arc<dyn FileSystem> = Arc::new(RealFs);
        log.write(&format!("test de version: {id} {} contre {} (rien n'est changé)", plan.a.version, plan.b.version));
        if id == "llama" {
            if model.is_empty() {
                return Err("Aucun modèle de mise au propre installé : rien à tester".into());
            }
            let label = CleanupEngine::LlamaCpp.display_model(&model);
            let (warm, prompts) = llama_prompts(app, &settings);
            let launcher = |program: &Path| {
                let l = LlamaLauncher::with_binary(
                    fs.clone(),
                    engine_trial::free_port(RESERVE_LLAMA_PORT),
                    Some(data.join("essai-llama.log")),
                    Binary::new(Some((program.to_path_buf(), Origin::Managed))),
                );
                l.set_device(&settings.llama_device);
                l
            };
            let only: Vec<LlamaPrompt> = prompts.iter().map(|(_, p)| p.clone()).collect();
            self.set_step("a");
            let a = compare::run_llama(&rt, launcher(&plan.a_program), &model, &label, &warm, &only, &stop)?;
            self.set_step("b");
            let b = compare::run_llama(&rt, launcher(&plan.b_program), &model, &label, &warm, &only, &stop)?;
            let samples: Vec<String> = prompts.into_iter().map(|(s, _)| s).collect();
            let profile = settings.active_profile();
            let accept = |sample: &str, out: &str| cleaner::accepts_in(sample, out, profile.fidelity, settings.language);
            let partial = stop() || a.len() < only.len() || b.len() < only.len();
            return Ok(llama_result(plan, &samples, &a, &b, &accept, partial));
        }
        if model.is_empty() {
            return Err("Aucun modèle Whisper installé : rien à tester".into());
        }
        // Les prises lues, dans l'ordre des phrases ; aucune : une seconde de silence, le test dit seulement « démarre et répond ».
        let phrases = compare::whisper_phrases(settings.language);
        let takes = lock(&self.takes).clone();
        let mut shown: Vec<Option<String>> = Vec::new();
        let mut wavs: Vec<Vec<u8>> = Vec::new();
        for (phrase, take) in phrases.iter().zip(takes) {
            if let Some(wav) = take {
                shown.push(Some(phrase.to_string()));
                wavs.push(wav);
            }
        }
        if wavs.is_empty() {
            shown.push(None);
            wavs.push(engine_trial::sample_wav());
        }
        let launcher = |program: &Path| {
            WhisperLauncher::with_binary(
                fs.clone(),
                engine_trial::free_port(RESERVE_WHISPER_PORT),
                Binary::new(Some((program.to_path_buf(), Origin::Managed))),
            )
            .with_log_file(data.join("essai-whisper.log"))
        };
        self.set_step("a");
        let a = compare::run_whisper(&rt, launcher(&plan.a_program), &model, settings.language, &wavs, &stop)?;
        self.set_step("b");
        let b = compare::run_whisper(&rt, launcher(&plan.b_program), &model, settings.language, &wavs, &stop)?;
        let partial = stop() || a.len() < wavs.len() || b.len() < wavs.len();
        Ok(whisper_result(plan, &shown, &a, &b, partial))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("scriibe-engines-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Un dossier versionné installé : le programme et la marque de vérification.
    fn install(engines: &Path, id: &str, folder: &str) {
        let dir = engines.join(id).join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(engines_step::program_name(id)), b"x").unwrap();
        std::fs::write(dir.join(VERIFIED_FILE), b"{}").unwrap();
    }

    fn serve(engines: &Path, id: &str, folder: &str) {
        std::fs::write(engines.join(CURRENT_ENGINES_FILE), json!({id: folder}).to_string()).unwrap();
    }

    fn catalogue(id: &str) -> (String, Option<String>) {
        let all = managed::embedded_versions(id);
        let default = all.iter().find(|v| v.is_default).unwrap().version.clone();
        let other = all.iter().find(|v| !v.is_default).map(|v| v.version.clone());
        (default, other)
    }

    #[test]
    fn only_an_installed_catalogue_version_other_than_the_one_in_service_can_be_tested() {
        let engines = temp("plan");
        let variant = if cfg!(target_os = "macos") { "metal" } else { "cpu" };
        let (default, other) = catalogue("llama");
        let other = other.expect("le catalogue livré a une seconde version de llama.cpp");
        serve(&engines, "llama", &format!("{default}-{variant}"));
        install(&engines, "llama", &format!("{default}-{variant}"));

        assert!(plan(&engines, "llama", &default).unwrap_err().contains("version en service"));
        assert!(plan(&engines, "llama", &other).unwrap_err().contains("pas installée"), "au catalogue mais pas installée");
        assert!(plan(&engines, "llama", "b1").unwrap_err().contains("catalogue"), "hors catalogue : refusée (R1)");
        assert!(plan(&engines, "autre", &other).is_err());

        install(&engines, "llama", &format!("{other}-{variant}"));
        let ok = plan(&engines, "llama", &other).unwrap();
        assert_eq!((ok.a.version.as_str(), ok.b.version.as_str()), (default.as_str(), other.as_str()));
        assert!(ok.a_program.starts_with(engines.join("llama").join(format!("{default}-{variant}"))));
        assert!(ok.b_program.starts_with(engines.join("llama").join(format!("{other}-{variant}"))));

        // Sans moteur géré en service (système, rien) : rien à comparer.
        std::fs::remove_file(engines.join(CURRENT_ENGINES_FILE)).unwrap();
        assert!(plan(&engines, "llama", &other).unwrap_err().contains("rien à comparer"));
        let _ = std::fs::remove_dir_all(&engines);
    }

    fn ok(millis: u64, text: &str) -> Measure {
        Measure { millis, speed: Some(30.0), text: text.into(), error: None, memory: None }
    }

    fn fake_plan() -> Plan {
        let v = |version: &str| managed::ListedVersion {
            version: version.into(),
            label: version.into(),
            is_default: false,
            unverified: false,
            recommended: false,
        };
        Plan { a_program: "a".into(), b_program: "b".into(), a: v("b1"), b: v("b2") }
    }

    #[test]
    fn the_llama_result_compares_phrase_by_phrase_without_naming_a_winner() {
        let samples = vec!["un".to_string(), "deux".to_string(), "trois".to_string()];
        let a = [ok(400, "Bonjour tout le monde"), ok(300, "Salut"), ok(200, "Ça va")];
        let b = [ok(250, "Bonjour tout le monde"), ok(280, "Salut toi"), Measure { error: Some("réponse 500".into()), ..ok(0, "") }];
        let accept = |_: &str, out: &str| out != "Salut toi";
        let result = llama_result(&fake_plan(), &samples, &a, &b, &accept, false);
        assert_eq!(result["rows"][0]["identical"], true);
        assert_eq!(result["rows"][0]["diff"], Value::Null);
        assert_eq!(result["rows"][1]["identical"], false);
        assert_eq!(result["rows"][1]["diff"]["b"][1]["changed"], true, "« toi » est surligné côté B");
        assert_eq!(result["rows"][2]["b"]["error"], "réponse 500");
        let s = &result["summary"];
        assert_eq!((s["identical"].as_u64(), s["of"].as_u64()), (Some(1), Some(3)));
        assert_eq!(s["a"]["median_millis"], 300.0);
        assert_eq!(s["b"]["median_millis"], 265.0, "la phrase en échec ne compte pas");
        assert_eq!((s["accepted_a"].as_u64(), s["accepted_b"].as_u64()), (Some(3), Some(1)));
        assert!(result.to_string().contains("\"partial\":false"));
        assert!(result.get("winner").is_none() && result.get("verdict").is_none(), "pas de verdict « meilleur »");
        let partial = llama_result(&fake_plan(), &samples, &a[..2], &b[..2], &accept, false);
        assert_eq!(partial["partial"], true, "moins de phrases que prévu : résultat partiel");
    }

    #[test]
    fn the_whisper_result_scores_the_displayed_words_and_says_when_it_only_listened_to_silence() {
        let shown = vec![Some("il faisait beau ce matin".to_string())];
        let result = whisper_result(&fake_plan(), &shown, &[ok(900, "il faisait beau ce matin")], &[ok(700, "il faisait chaud")], false);
        assert_eq!(result["silence_only"], false);
        assert_eq!(result["summary"]["right_a"], 1.0);
        assert!(result["summary"]["right_b"].as_f64().unwrap() < 1.0);
        let silence = whisper_result(&fake_plan(), &[None], &[ok(100, "")], &[ok(90, "")], false);
        assert_eq!(silence["silence_only"], true);
        assert_eq!(silence["summary"]["right_a"], Value::Null);
    }

    #[test]
    fn takes_stay_in_memory_are_refused_when_too_long_and_cleared_on_demand() {
        let test = EngineTest::default();
        assert!(test.keep_take(3, vec![1], 1.0).is_err());
        assert!(test.keep_take(0, vec![1], MAX_TAKE_SECONDS + 1.0).unwrap_err().contains("15 secondes"));
        test.keep_take(0, vec![1, 2], 4.0).unwrap();
        let settings = AppSettings::default();
        assert_eq!(test.state(&settings)["recorded"], json!([true, false, false]));
        assert_eq!(test.state(&settings)["phrases"].as_array().unwrap().len(), 3);
        test.clear();
        assert_eq!(test.state(&settings)["recorded"], json!([false, false, false]));
    }

    /// Le test n'écrit ni dans les réglages, ni dans `actuels.json`, ni dans `choix.json` : aucune de ces fonctions n'est appelée ici.
    #[test]
    fn the_test_code_never_switches_or_writes_the_choice() {
        let source = include_str!("engines_test.rs");
        let code = source.split("#[cfg(test)]").next().unwrap();
        for forbidden in ["write_choice", "write_current", "switch(", "put_in_service", "save_settings", "std::fs::write", "create_dir"] {
            assert!(!code.contains(forbidden), "engines_test.rs ne doit pas appeler {forbidden}");
        }
    }
}
