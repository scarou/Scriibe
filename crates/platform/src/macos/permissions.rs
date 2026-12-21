//! Les trois autorisations de macOS que Scriibe attend, **lues sans jamais rien demander** (aucune fenêtre du système ne s'ouvre) :
//! micro (AVFoundation), surveillance de l'entrée (`IOHIDCheckAccess`), accessibilité (`AXIsProcessTrusted`).

use super::ffi;
use crate::permissions::Grant;

#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    /// `type_` : 1 = écoute des événements d'entrée. Rend 0 (accordée), 1 (refusée) ou 2 (pas encore décidée).
    fn IOHIDCheckAccess(type_: u32) -> u32;
}

const HID_LISTEN_EVENT: u32 = 1;

/// Lecture de l'état de `IOHIDCheckAccess` (0 accordée, 1 refusée, 2 pas décidée ; le reste : inconnu).
pub(crate) fn grant_from_hid(code: u32) -> Grant {
    match code {
        0 => Grant::Granted,
        1 => Grant::Denied,
        2 => Grant::Undetermined,
        _ => Grant::Unknown,
    }
}

/// Lecture de `AVAuthorizationStatus` (0 pas décidée, 1 restreinte, 2 refusée, 3 accordée).
pub(crate) fn grant_from_av(status: isize) -> Grant {
    match status {
        0 => Grant::Undetermined,
        1 | 2 => Grant::Denied,
        3 => Grant::Granted,
        _ => Grant::Unknown,
    }
}

pub fn input_monitoring() -> Grant {
    // SAFETY : fonction du système sans effet de bord, à un paramètre entier.
    grant_from_hid(unsafe { IOHIDCheckAccess(HID_LISTEN_EVENT) })
}

pub fn accessibility() -> Grant {
    // SAFETY : fonction du système sans paramètre ni effet de bord (contrairement à `…WithOptions`, elle ne montre aucune fenêtre).
    if unsafe { ffi::AXIsProcessTrusted() } {
        Grant::Granted
    } else {
        Grant::Denied
    }
}

/// Lecture de `AVAudioApplication.recordPermission` (macOS 14 et après) : codes sur quatre caractères (`undt`, `deny`, `grnt`).
pub(crate) fn grant_from_audio_app(code: isize) -> Grant {
    match code {
        0x756E_6474 => Grant::Undetermined,
        0x6465_6E79 => Grant::Denied,
        0x6772_6E74 => Grant::Granted,
        _ => Grant::Unknown,
    }
}

/// Deux lectures du micro (AVCaptureDevice, AVAudioApplication) : la demande du lancement vient du flux audio (CoreAudio) et AVFoundation
/// garde parfois « pas décidée » dans le processus qui l'a posée, jusqu'à la relance (écart 1 de l'essai Mac du 19/12). Une seule
/// lecture « accordée » suffit ; sinon on garde la plus parlante (refusée avant pas décidée avant inconnue).
pub(crate) fn merge_microphone(a: Grant, b: Grant) -> Grant {
    if a == Grant::Granted || b == Grant::Granted {
        return Grant::Granted;
    }
    for g in [Grant::Denied, Grant::Undetermined] {
        if a == g || b == g {
            return g;
        }
    }
    Grant::Unknown
}

pub fn microphone() -> Grant {
    merge_microphone(microphone_capture_device(), microphone_audio_application())
}

fn microphone_audio_application() -> Grant {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    objc2::rc::autoreleasepool(|_| {
        // Absente avant macOS 14 : `Unknown`, sans effet sur la fusion.
        let Some(app) = AnyClass::get("AVAudioApplication") else { return Grant::Unknown };
        // SAFETY : `sharedInstance` (classe) rend l'objet unique, `recordPermission` (instance) un entier ; lecture seule, aucune fenêtre
        // (seul `requestRecordPermission:` en montre une).
        unsafe {
            let shared: *mut AnyObject = msg_send![app, sharedInstance];
            if shared.is_null() {
                return Grant::Unknown;
            }
            let code: isize = msg_send![shared, recordPermission];
            grant_from_audio_app(code)
        }
    })
}

fn microphone_capture_device() -> Grant {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    objc2::rc::autoreleasepool(|_| {
        let Some(device) = AnyClass::get("AVCaptureDevice") else { return Grant::Unknown };
        // SAFETY : `authorizationStatusForMediaType:` est une méthode de classe qui prend un NSString (« soun » = audio) et rend un entier ;
        // elle ne montre aucune demande à la personne (seul `requestAccess…` le fait).
        unsafe {
            let media: *mut AnyObject = msg_send![objc2::class!(NSString), stringWithUTF8String: c"soun".as_ptr()];
            let status: isize = msg_send![device, authorizationStatusForMediaType: media];
            grant_from_av(status)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_codes_are_read_as_documented() {
        assert_eq!([0, 1, 2, 9].map(grant_from_hid), [Grant::Granted, Grant::Denied, Grant::Undetermined, Grant::Unknown]);
        assert_eq!([0, 1, 2, 3, 7].map(grant_from_av), [Grant::Undetermined, Grant::Denied, Grant::Denied, Grant::Granted, Grant::Unknown]);
        assert_eq!(
            [0x756E_6474, 0x6465_6E79, 0x6772_6E74, 7].map(grant_from_audio_app),
            [Grant::Undetermined, Grant::Denied, Grant::Granted, Grant::Unknown]
        );
    }

    #[test]
    fn the_microphone_is_granted_as_soon_as_one_reading_says_so() {
        use Grant::*;
        // Écart 1 : AVFoundation reste « pas décidée » après l'accord donné au flux audio ; l'autre lecture dit « accordée ».
        assert_eq!(merge_microphone(Undetermined, Granted), Granted);
        assert_eq!(merge_microphone(Granted, Unknown), Granted);
        assert_eq!(merge_microphone(Denied, Granted), Granted);
        // Sans « accordée » : la lecture la plus parlante, jamais un « accordée » inventé.
        assert_eq!(merge_microphone(Undetermined, Denied), Denied);
        assert_eq!(merge_microphone(Unknown, Undetermined), Undetermined);
        assert_eq!(merge_microphone(Unknown, Unknown), Unknown);
    }
}
