//! Le composant Microsoft Visual C++ dont `whisper-server` et `llama-server` ont besoin sous Windows.
//!
//! Les programmes publiés par whisper.cpp et llama.cpp prennent `msvcp140.dll` dans Windows, où elle peut dater de plusieurs années. Avant
//! 14.40, le premier verrou (`std::mutex`) d'un programme compilé récemment y plante : `--help` répond, le modèle se charge, puis le
//! serveur s'arrête à la première requête avec le code -1073741819 (essai du 28/12 : 14.12, 14.28 et 14.30 plantent, 14.42 et 14.51
//! marchent). Scriibe ne livre pas ces DLL : il dit quoi installer. La lecture du système est dans `crates/platform`.

/// Première version de `msvcp140.dll` avec laquelle les moteurs démarrent.
pub const MINIMUM: (u16, u16) = (14, 40);

/// Où prendre la version à jour, chez Microsoft (adresse stable, écrite aussi dans les messages).
pub const DOWNLOAD_URL: &str = "https://aka.ms/vc14/vc_redist.x64.exe";

const ACCESS_VIOLATION: u32 = 0xC000_0005;
const DLL_NOT_FOUND: u32 = 0xC000_0135;
const ENTRY_POINT_NOT_FOUND: u32 = 0xC000_0139;

/// Ce que le système a comme composant Visual C++.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CppRuntime {
    /// Sans objet (Mac, Linux), ou version illisible : on n'accuse rien.
    #[default]
    Unknown,
    /// Une des DLL manque.
    Missing,
    Found(u16, u16),
}

impl CppRuntime {
    /// Ce qu'il faut installer, pour la pastille et la page ; `None` : rien à reprocher à ce composant.
    pub fn problem(self) -> Option<String> {
        match self {
            CppRuntime::Missing => Some(
                "Il manque à ce PC un composant de Microsoft, Visual C++, dont les moteurs ont besoin : installe-le (https://aka.ms/vc14/vc_redist.x64.exe), puis redémarre le PC"
                    .into(),
            ),
            CppRuntime::Found(major, minor) if (major, minor) < MINIMUM => {
                let version = format!("{major}.{minor}");
                Some(format!(
                    "Le composant Microsoft Visual C++ de ce PC est trop ancien pour les moteurs ({version}) : installe sa version à jour (https://aka.ms/vc14/vc_redist.x64.exe), puis redémarre le PC"
                ))
            }
            _ => None,
        }
    }

    /// Ce composant explique-t-il l'arrêt d'un moteur avec ce code ? Le code **et** la version doivent concorder : un moteur qui plante pour
    /// une autre raison garde son message, et un moteur qui marche n'est jamais empêché de démarrer.
    pub fn explains(self, exit_code: i32) -> Option<String> {
        let code = exit_code as u32;
        let matches = match self {
            CppRuntime::Unknown => false,
            CppRuntime::Missing => code == DLL_NOT_FOUND,
            CppRuntime::Found(..) => code == ACCESS_VIOLATION || code == ENTRY_POINT_NOT_FOUND,
        };
        matches.then(|| self.problem()).flatten()
    }
}

/// Lire le composant installé (relu à chaque demande : la personne peut l'installer pendant que Scriibe tourne).
pub trait CppRuntimeProbe: Send + Sync {
    fn installed(&self) -> CppRuntime;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le code du rapport du 28/12 (0.33.0, Windows).
    const CRASH: i32 = -1_073_741_819;

    #[test]
    fn versions_seen_to_crash_are_too_old_and_versions_seen_to_work_are_fine() {
        for minor in [12, 28, 30, 39] {
            let message = CppRuntime::Found(14, minor).explains(CRASH).expect("trop ancien");
            assert!(message.contains(&format!("(14.{minor})")) && message.contains(DOWNLOAD_URL), "{message}");
        }
        for minor in [40, 42, 51] {
            assert_eq!(CppRuntime::Found(14, minor).problem(), None);
            assert_eq!(CppRuntime::Found(14, minor).explains(CRASH), None, "composant à jour : le plantage vient d'ailleurs");
        }
    }

    #[test]
    fn a_missing_library_is_named_only_for_the_code_windows_gives_for_it() {
        let message = CppRuntime::Missing.explains(0xC000_0135_u32 as i32).expect("DLL absente");
        assert!(message.contains("Il manque") && message.contains(DOWNLOAD_URL), "{message}");
        assert_eq!(CppRuntime::Missing.explains(CRASH), None);
    }

    #[test]
    fn another_exit_code_or_another_system_blames_nothing() {
        assert_eq!(CppRuntime::Found(14, 28).explains(1), None);
        assert_eq!(CppRuntime::Unknown.explains(CRASH), None);
        assert_eq!(CppRuntime::Unknown.problem(), None);
    }
}
