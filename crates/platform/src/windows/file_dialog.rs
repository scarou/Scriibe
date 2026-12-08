//! « Choisir un fichier… » et « Enregistrer sous… » : les boîtes standard de Windows (`GetOpenFileNameW`, `GetSaveFileNameW`).

use std::os::windows::ffi::OsStringExt;
use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};

/// Ouvre la boîte et rend le chemin choisi (rien si on annule). `filter` : « Modèles Whisper (*.bin) » et « *.bin », par paires.
/// Bloque jusqu'à la fermeture de la boîte : à appeler depuis un fil de travail, jamais depuis celui de l'icône.
pub fn pick_file(title: &str, filter: &[(&str, &str)]) -> Option<String> {
    let wide = |text: &str| text.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let mut filters: Vec<u16> = Vec::new();
    for (label, pattern) in filter {
        filters.extend(label.encode_utf16().chain(std::iter::once(0)));
        filters.extend(pattern.encode_utf16().chain(std::iter::once(0)));
    }
    filters.push(0);
    let title = wide(title);
    let mut path = vec![0u16; 1024];
    // SAFETY : la structure est initialisée à zéro puis remplie ; les tampons vivent pendant tout l'appel (qui est bloquant). La boîte
    // moderne de Windows a besoin de COM sur le fil qui l'ouvre (un fil de requête n'en a pas encore).
    let chosen = unsafe {
        let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let mut dialog: OPENFILENAMEW = std::mem::zeroed();
        dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        dialog.lpstrFilter = filters.as_ptr();
        dialog.lpstrFile = path.as_mut_ptr();
        dialog.nMaxFile = path.len() as u32;
        dialog.lpstrTitle = title.as_ptr();
        dialog.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        let picked = GetOpenFileNameW(&mut dialog) != 0;
        if com {
            CoUninitialize();
        }
        picked
    };
    if !chosen {
        return None;
    }
    let length = path.iter().position(|c| *c == 0).unwrap_or(path.len());
    Some(std::ffi::OsString::from_wide(&path[..length]).to_string_lossy().into_owned())
}

/// Ouvre la boîte « Rechercher un dossier » (`SHBrowseForFolderW`, nouveau style) et rend le dossier choisi (rien si on annule ou si
/// l'élément n'est pas un dossier du disque). Mêmes précautions que `pick_file` : bloquant, COM sur le fil appelant.
pub fn pick_folder(title: &str) -> Option<String> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{
        SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_NONEWFOLDERBUTTON, BIF_RETURNONLYFSDIRS, BROWSEINFOW,
    };
    let title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    // `SHGetPathFromIDListW` écrit au plus MAX_PATH (260) caractères ; le tampon est plus grand.
    let mut path = vec![0u16; 1024];
    // SAFETY : la structure est initialisée à zéro puis remplie ; les tampons vivent pendant tout l'appel (bloquant) ; la liste rendue
    // par la boîte est libérée par `CoTaskMemFree`, comme le veut la documentation.
    let chosen = unsafe {
        let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let mut info: BROWSEINFOW = std::mem::zeroed();
        info.lpszTitle = title.as_ptr();
        // Sans bouton « Nouveau dossier » : la fenêtre sert à désigner un dossier (souvent celui de LM Studio), pas à le modifier.
        info.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_NONEWFOLDERBUTTON;
        let list = SHBrowseForFolderW(&info);
        let picked = !list.is_null() && SHGetPathFromIDListW(list, path.as_mut_ptr()) != 0;
        if !list.is_null() {
            CoTaskMemFree(list as *const _);
        }
        if com {
            CoUninitialize();
        }
        picked
    };
    if !chosen {
        return None;
    }
    let length = path.iter().position(|c| *c == 0).unwrap_or(path.len());
    Some(std::ffi::OsString::from_wide(&path[..length]).to_string_lossy().into_owned()).filter(|p| !p.is_empty())
}

/// Ouvre la boîte « Enregistrer sous » avec un nom proposé et rend le chemin choisi (rien si on annule ; Windows demande
/// confirmation avant d'écraser). Mêmes précautions que `pick_file` : bloquant, COM sur le fil appelant.
pub fn pick_save(title: &str, default_name: &str, filter: &[(&str, &str)]) -> Option<String> {
    let wide = |text: &str| text.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let mut filters: Vec<u16> = Vec::new();
    for (label, pattern) in filter {
        filters.extend(label.encode_utf16().chain(std::iter::once(0)));
        filters.extend(pattern.encode_utf16().chain(std::iter::once(0)));
    }
    filters.push(0);
    let title = wide(title);
    let extension = wide("json");
    let mut path = vec![0u16; 1024];
    for (slot, unit) in path.iter_mut().zip(default_name.encode_utf16().take(1000)) {
        *slot = unit;
    }
    // SAFETY : comme `pick_file` ; le nom proposé est copié dans un tampon assez grand et terminé par un zéro.
    let chosen = unsafe {
        let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let mut dialog: OPENFILENAMEW = std::mem::zeroed();
        dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        dialog.lpstrFilter = filters.as_ptr();
        dialog.lpstrFile = path.as_mut_ptr();
        dialog.nMaxFile = path.len() as u32;
        dialog.lpstrTitle = title.as_ptr();
        dialog.lpstrDefExt = extension.as_ptr();
        dialog.Flags = OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        let picked = GetSaveFileNameW(&mut dialog) != 0;
        if com {
            CoUninitialize();
        }
        picked
    };
    if !chosen {
        return None;
    }
    let length = path.iter().position(|c| *c == 0).unwrap_or(path.len());
    Some(std::ffi::OsString::from_wide(&path[..length]).to_string_lossy().into_owned())
}
