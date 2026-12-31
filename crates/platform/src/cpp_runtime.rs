//! Le composant Microsoft Visual C++ installé dans Windows (`scriibe_engines::cpp_runtime` dit ce qu'on en fait).

use scriibe_engines::cpp_runtime::{CppRuntime, CppRuntimeProbe};

/// Le vrai système. Mac et Linux : sans objet.
#[derive(Default)]
pub struct SystemCppRuntime;

impl CppRuntimeProbe for SystemCppRuntime {
    fn installed(&self) -> CppRuntime {
        #[cfg(windows)]
        {
            crate::windows::cpp_runtime::installed()
        }
        #[cfg(not(windows))]
        {
            CppRuntime::Unknown
        }
    }
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    #[test]
    fn other_systems_have_nothing_to_install() {
        assert_eq!(SystemCppRuntime.installed(), CppRuntime::Unknown);
    }
}
