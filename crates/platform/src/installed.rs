//! Ce que l'installateur Windows a inscrit pour « Applications installées » (`packaging/windows/scriibe.nsi`) : la clé de désinstallation
//! de l'utilisateur. On n'y touche que si elle désigne le dossier de ce programme (une Scriibe décompressée à la main ne change rien).
//! Ailleurs que sous Windows : rien.

/// La clé écrite par l'installateur, sous `HKEY_CURRENT_USER`.
pub const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Scriibe";

/// Après une mise à jour intégrée, le numéro affiché est réécrit.
pub fn refresh_version(version: &str) {
    #[cfg(windows)]
    if let Some(key) = std::env::current_exe().ok().and_then(|exe| registry::open_ours(&exe)) {
        registry::set_string(&key, "DisplayVersion", version);
    }
    #[cfg(not(windows))]
    let _ = version;
}

/// Désinstallation intégrée réussie : l'entrée « Applications installées » part aussi.
pub fn unregister(exe: &std::path::Path) {
    #[cfg(windows)]
    if let Some(key) = registry::open_ours(exe) {
        drop(key);
        registry::delete();
    }
    #[cfg(not(windows))]
    let _ = exe;
}

#[cfg(windows)]
mod registry {
    use super::UNINSTALL_KEY;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteKeyW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE,
        REG_SZ,
    };

    pub struct Key(HKEY);

    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY : clé ouverte par `RegOpenKeyExW`, fermée une seule fois.
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// La clé, seulement si son `InstallLocation` est le dossier de `exe`.
    pub fn open_ours(exe: &std::path::Path) -> Option<Key> {
        let mut handle: HKEY = std::ptr::null_mut();
        // SAFETY : chaîne terminée par zéro, `handle` reçoit la clé ouverte.
        let code = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(UNINSTALL_KEY).as_ptr(), 0, KEY_READ | KEY_SET_VALUE, &mut handle) };
        if code != ERROR_SUCCESS {
            return None;
        }
        let key = Key(handle);
        let mut buffer = [0u16; 1024];
        let mut bytes = std::mem::size_of_val(&buffer) as u32;
        // SAFETY : `bytes` est la taille du tampon passé, en octets.
        let code = unsafe {
            RegQueryValueExW(
                key.0,
                wide("InstallLocation").as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if code != ERROR_SUCCESS {
            return None;
        }
        let location = String::from_utf16_lossy(&buffer[..(bytes as usize / 2).min(buffer.len())]);
        let folder = exe.parent()?.to_string_lossy().to_lowercase();
        (location.trim_end_matches('\0').to_lowercase() == folder).then_some(key)
    }

    pub fn set_string(key: &Key, name: &str, value: &str) {
        let data = wide(value);
        // SAFETY : la longueur passée est celle de `data`, en octets.
        unsafe { RegSetValueExW(key.0, wide(name).as_ptr(), 0, REG_SZ, data.as_ptr().cast(), (data.len() * 2) as u32) };
    }

    pub fn delete() {
        // SAFETY : chaîne terminée par zéro ; la clé n'a pas de sous-clé.
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(UNINSTALL_KEY).as_ptr()) };
    }
}
