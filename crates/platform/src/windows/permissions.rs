//! L'accès au micro dans « Confidentialité → Microphone » de Windows, lu dans le registre (lecture seule).

use crate::permissions::Grant;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ};

const CONSENT: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Lecture de la valeur `Value` (« Allow » ou « Deny ») ; absente : Windows n'a rien décidé.
pub(crate) fn grant_from_consent(value: Option<&str>) -> Grant {
    match value {
        Some("Allow") => Grant::Granted,
        Some("Deny") => Grant::Denied,
        None => Grant::Undetermined,
        Some(_) => Grant::Unknown,
    }
}

pub fn microphone() -> Grant {
    let mut handle: HKEY = std::ptr::null_mut();
    let name = wide("Value");
    // SAFETY: pointeurs vers des tampons locaux valides pendant l'appel ; le handle est refermé avant de sortir.
    let text = unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, wide(CONSENT).as_ptr(), 0, KEY_READ, &mut handle) != ERROR_SUCCESS {
            return Grant::Undetermined;
        }
        let (mut kind, mut size) = (0u32, 0u32);
        let mut out = None;
        if RegQueryValueExW(handle, name.as_ptr(), std::ptr::null(), &mut kind, std::ptr::null_mut(), &mut size) == ERROR_SUCCESS {
            let mut buffer = vec![0u8; size as usize];
            if RegQueryValueExW(handle, name.as_ptr(), std::ptr::null(), &mut kind, buffer.as_mut_ptr(), &mut size) == ERROR_SUCCESS {
                let units: Vec<u16> = buffer[..size as usize].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                out = Some(String::from_utf16_lossy(&units).trim_end_matches('\0').to_string());
            }
        }
        RegCloseKey(handle);
        out
    };
    grant_from_consent(text.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_consent_value_is_read_as_windows_writes_it() {
        assert_eq!(grant_from_consent(Some("Allow")), Grant::Granted);
        assert_eq!(grant_from_consent(Some("Deny")), Grant::Denied);
        assert_eq!(grant_from_consent(None), Grant::Undetermined);
        assert_eq!(grant_from_consent(Some("autre")), Grant::Unknown);
    }
}
