//! `scriibe` : la dictée, avec une icône dans la zone de notification (Windows) ou la barre des menus (macOS) et une fenêtre.
//!
//! Sous-commandes (sans argument : `lancer`) :
//! - `verifier` : ce qui est installé, trouvé, manquant (moteurs, modèles, micro, clés) ;
//! - `langue verifier <dossier>` / `langue liste` : vérifie un pack de langue ajouté, liste ceux que le lancement verrait ;
//! - `micro [secondes]` : enregistre le micro et dit si le niveau convient ;
//! - `essai [fichier.wav] [--traduire]` : transcrit un fichier (ou la dernière prise du micro) avec la vraie chaîne, sans toucher au clavier ;
//! - `cle deepgram|openrouter|github` : enregistre une clé d'API dans le Gestionnaire d'identifiants (lue sur l'entrée standard) ;
//! - `revenir` : remet la version précédente gardée par la dernière mise à jour ;
//! - `lancer` : la dictée, touche maintenue (Ctrl droit sous Windows), icône dans la zone de notification et page d'essais dans le
//!   navigateur (téléchargements, micro, phrases du banc, rapport) ; c'est ce que fait un double-clic.
// L'état de la page (`status_view`) est un seul `json!` très long : il dépasse la limite par défaut de la macro.
#![recursion_limit = "256"]

mod app;
mod assistant;
mod commands;
#[cfg(test)]
mod extra_folder_tests;
mod langues;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod mac_tray;
#[cfg(test)]
mod mode_sync;
mod overlay;
mod prefill;
mod tray_source;
mod web;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
mod window;

use std::process::ExitCode;

const HELP: &str = "Scriibe — dictée vocale\n\n\
Usage : scriibe [commande]\n\n\
  lancer                     la dictée (maintiens la touche de dictée, parle, relâche) + la fenêtre de Scriibe (par défaut ; --navigateur : dans le navigateur ; --sans-navigateur : sans rien ouvrir)\n\
  verifier                   ce qui est installé, trouvé ou manquant\n\
  langue verifier <dossier>  vérifie le dossier d'un pack de langue (ce qui va, ce qui manque, ce qui bloque ; code non nul si bloqué) ; langue liste : les packs vus au lancement\n\
  micro [secondes]           enregistre le micro (3 s par défaut) et mesure le niveau\n\
  essai [fichier.wav] [--traduire]\n\
                             transcrit un fichier WAV (ou la dernière prise) avec la vraie chaîne, sans coller\n\
  messages-mise-au-propre <dictees.json> [dictionnaire.json]
                             banc : écrit sur la sortie les messages exacts (mode Simple, cran Léger) envoyés au modèle pour chaque dictée (liste de textes)\n\
  messages-reformuler <textes.json> [langue]
                             banc : les messages exacts envoyés au modèle par la commande « Reformuler » pour chaque texte (liste de textes)\n\
  controler-reformulation <paires.json> [langue]
                             banc : passe des paires [texte, réponse du modèle] par le garde-fou de la reformulation et celui du registre\n\
  verifier-mise-a-jour       la dernière version publiée et la vérification de son manifeste signé (rien n'est installé)\n\
  revenir                    remet la version précédente (gardée par la dernière mise à jour), sans réseau ; Scriibe doit être fermée. Sur Mac, la relance se fait par `open`\n\
  veiller-mise-a-jour [--attendre <pid>]
                             (interne) surveille la version qui vient d'être installée et rétablit l'ancienne si elle ne démarre pas\n\
  cle deepgram|openrouter|github
                             enregistre une clé d'API (lue sur l'entrée standard, jamais affichée ensuite)\n\
  desinstaller [--liste] [--garder-les-modeles]
                             désinstalle Scriibe (tout à la Corbeille) ; --liste montre ce qui partirait, sans rien toucher\n\
  aide                       ce message\n";

fn main() -> ExitCode {
    // Les packs de langue ajoutés (`<dossier de données>/langues/<code>/`) se lisent avec le registre : le dire avant sa première lecture.
    scriibe_core::packs::set_added_folder(scriibe_platform::storage::data_folder().join("langues"));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        None | Some("lancer") => commands::run(),
        // Relance après une mise à jour d'un programme lancé sans commande.
        Some(flag) if flag == commands::RESTARTED => commands::run(),
        Some("verifier") => commands::check(),
        Some("langue") => commands::language(&args[1..]),
        Some("micro") => commands::microphone(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(3.0)),
        Some("essai") => commands::trial(&args[1..]),
        Some("desinstaller") => commands::uninstall(&args[1..]),
        // L'assistant de la désinstallation (copie du programme lancée par Scriibe) : code de sortie propre.
        Some("desinstaller-fin") => {
            return match args.get(1) {
                Some(file) => ExitCode::from(u8::try_from(scriibe_platform::uninstall::finish(std::path::Path::new(file))).unwrap_or(1)),
                None => ExitCode::from(2),
            };
        }
        Some("messages-mise-au-propre") => commands::cleanup_messages(&args[1..]),
        Some("controler-mot-a-mot") => commands::word_guard_batch(&args[1..]),
        Some("messages-reformuler") => commands::rephrase_messages(&args[1..]),
        Some("controler-reformulation") => commands::rephrase_check(&args[1..]),
        Some("verifier-mise-a-jour") => {
            // Hors du serveur local, rien ne tient l'état de l'option à jour : le lire ici, avant toute requête (R2).
            scriibe_core::offline::set_strict(app::open_config().settings().strict_offline);
            web::update_report().map(|text| println!("{text}"))
        }
        Some("revenir") => commands::revert(),
        Some(commands::WATCH) => commands::watch_update(&args[1..]),
        Some("cle") => commands::key(args.get(1).map(String::as_str)),
        Some("aide" | "--aide" | "-h" | "--help" | "help") => {
            print!("{HELP}");
            Ok(())
        }
        Some(other) => Err(format!("commande inconnue : « {other} »\n\n{HELP}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
