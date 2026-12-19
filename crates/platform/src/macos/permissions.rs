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

pub fn microphone() -> Grant {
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
    }
}
