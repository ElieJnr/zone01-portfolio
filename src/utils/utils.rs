use chrono::{DateTime, Local};
use std::env;
use std::fs;
use std::io;
// Pour nlink(), gid()
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

// Gestion des chemins de destination pour cp et mv
pub fn get_destination_path(source: &str, destination: &str) -> PathBuf {
    let dest_path = resolve_path(destination);

    if dest_path.is_dir() {
        let source_name = Path::new(source).file_name().unwrap_or_default();
        dest_path.join(source_name)
    } else {
        dest_path
    }
}

// Fonction qui convertit un chemin relatif en chemin absolu
pub fn resolve_path(path_str: &str) -> PathBuf {
    let path = Path::new(path_str);
    if path.is_absolute() {
        return path.to_path_buf();
    }

    if let Ok(current_dir) = env::current_dir() {
        if let Ok(canonical) = current_dir.join(path).canonicalize() {
            return canonical;
        }
    }

    path.to_path_buf()
}

pub fn get_permissions(metadata: &fs::Metadata) -> String {
    let mode = metadata.permissions().mode();
    let file_type = if metadata.is_dir() { 'd' } else { '-' };

    let rwx = |perm, shift| {
        ['r', 'w', 'x']
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if (perm >> (shift - i)) & 1 != 0 {
                    *c
                } else {
                    '-'
                }
            })
            .collect::<String>()
    };

    format!(
        "{}{}{}{}",
        file_type,
        rwx(mode, 8),
        rwx(mode, 5),
        rwx(mode, 2)
    )
}

// Suppression de fichiers/dossiers
pub fn remove_path(path: &Path, recursive: bool) -> io::Result<()> {
    if path.is_dir() {
        if recursive {
            fs::remove_dir_all(path)
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Cannot remove directory without -r option",
            ))
        }
    } else {
        fs::remove_file(path)
    }
}

pub fn format_date(modified: SystemTime) -> String {
    let datetime: DateTime<Local> = DateTime::from(modified);
    datetime.format("%b %d  %Y %H:%M").to_string()
}
