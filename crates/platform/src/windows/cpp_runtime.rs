//! Lit la version de `msvcp140.dll` dans le dossier système de Windows, là où les moteurs la prennent.

use scriibe_engines::cpp_runtime::CppRuntime;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

/// Les DLL que le même installateur de Microsoft pose, et dont les moteurs ont besoin.
const LIBRARIES: [&str; 4] = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "vcomp140.dll"];

pub fn installed() -> CppRuntime {
    system_folder().map_or(CppRuntime::Unknown, |folder| installed_in(&folder))
}

fn installed_in(folder: &Path) -> CppRuntime {
    if LIBRARIES.iter().any(|name| !folder.join(name).is_file()) {
        return CppRuntime::Missing;
    }
    file_version(&folder.join(LIBRARIES[0])).map_or(CppRuntime::Unknown, |(major, minor)| CppRuntime::Found(major, minor))
}

fn system_folder() -> Option<PathBuf> {
    let mut buffer = [0u16; 512];
    // SAFETY : le tampon est local et sa taille est donnée.
    let length = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    (length > 0 && length < buffer.len()).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..length])))
}

/// Les deux premiers nombres de la version d'un fichier (14.28 pour « 14.28.29334.0 »).
fn file_version(path: &Path) -> Option<(u16, u16)> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY : `wide` se termine par zéro ; `data` a la taille que Windows demande et vit jusqu'à la fin de la lecture ; le bloc rendu par
    // `VerQueryValueW` pointe dans `data`, sa taille est contrôlée et il est lu sans supposer son alignement.
    unsafe {
        let size = GetFileVersionInfoSizeW(wide.as_ptr(), std::ptr::null_mut());
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(wide.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let root = [u16::from(b'\\'), 0];
        let (mut block, mut length) = (std::ptr::null_mut(), 0u32);
        if VerQueryValueW(data.as_ptr().cast(), root.as_ptr(), &mut block, &mut length) == 0
            || block.is_null()
            || (length as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
        {
            return None;
        }
        let info = std::ptr::read_unaligned(block.cast::<VS_FIXEDFILEINFO>());
        Some(((info.dwFileVersionMS >> 16) as u16, (info.dwFileVersionMS & 0xFFFF) as u16))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_library_has_a_version_and_a_plain_file_has_none() {
        let kernel = system_folder().expect("dossier système").join("kernel32.dll");
        assert!(file_version(&kernel).is_some_and(|(major, _)| major >= 6), "kernel32.dll porte la version de Windows");
        let plain = std::env::temp_dir().join(format!("scriibe-sans-version-{}.dll", std::process::id()));
        std::fs::write(&plain, b"rien").unwrap();
        assert_eq!(file_version(&plain), None);
        let _ = std::fs::remove_file(&plain);
    }

    #[test]
    fn a_folder_without_one_of_the_libraries_is_missing_the_component() {
        let folder = std::env::temp_dir().join(format!("scriibe-visual-cpp-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(installed_in(&folder), CppRuntime::Missing);
        for name in LIBRARIES {
            std::fs::write(folder.join(name), b"x").unwrap();
        }
        assert_eq!(installed_in(&folder), CppRuntime::Unknown, "version illisible : on n'accuse rien");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
