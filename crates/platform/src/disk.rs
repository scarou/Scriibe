//! Place libre sur le disque qui porte un dossier (contrôle avant le téléchargement d'un moteur).

use std::path::Path;

/// Octets libres pour l'utilisateur sur le volume de ce dossier ; `None` si le système ne le dit pas (le contrôle est alors sauté : le
/// téléchargement échouerait de lui-même, sans rien abîmer).
pub fn free_space(folder: &Path) -> Option<u64> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let wide: Vec<u16> = folder.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
        let (mut free, mut total, mut total_free) = (0u64, 0u64, 0u64);
        // SAFETY : pointeurs vers des variables locales valides pendant l'appel.
        let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut total_free) } != 0;
        ok.then_some(free)
    }
    #[cfg(not(windows))]
    {
        let output = std::process::Command::new("df").arg("-Pk").arg(folder).output().ok()?;
        output.status.success().then(|| parse_df(&String::from_utf8_lossy(&output.stdout))).flatten()
    }
}

/// `df -Pk` : une ligne d'en-tête, puis `système  blocs-de-1K  utilisé  disponible  capacité  point`. Rend la colonne « disponible » en
/// octets.
#[cfg(not(windows))]
fn parse_df(text: &str) -> Option<u64> {
    let line = text.lines().nth(1)?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    // Un nom de système de fichiers avec des espaces décale les colonnes : on compte depuis la fin (disponible, capacité, point).
    let available = fields.iter().rev().nth(2).or_else(|| fields.get(3))?;
    available.parse::<u64>().ok().map(|kib| kib.saturating_mul(1024))
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    #[test]
    fn the_available_column_of_df_is_read_in_bytes() {
        let text = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/disk3s5 971350180 700000000 250000000 74% /System/Volumes/Data\n";
        assert_eq!(parse_df(text), Some(250_000_000 * 1024));
        assert_eq!(parse_df("rien"), None);
    }

    #[test]
    fn the_temporary_folder_has_a_free_size() {
        assert!(free_space(&std::env::temp_dir()).is_some_and(|free| free > 0));
    }
}
