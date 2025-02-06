use std::{fs, os::unix::fs::{MetadataExt, PermissionsExt}, time::UNIX_EPOCH};

use colored::Colorize;
use users::{get_group_by_gid, get_user_by_uid};

use crate::utils::utils::{format_date, get_permissions};

// Commande ls: liste le contenu d'un répertoire
pub fn cmd_ls(arguments: &[&str]) {
    let mut options = (false, false, false); // (show_hidden, long_format, classify)
    let mut path = ".".to_string();
    let mut block = 0;
    for &arg in arguments {
        match arg {
            "-a" => options.0 = true,
            "-l" => options.1 = true,
            "-F" => options.2 = true,
            _ => path = arg.to_string(),
        }
    }

    let (show_hidden, long_format, classify) = options;

    if let Ok(entries) = fs::read_dir(&path) {
        let files: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| show_hidden || !entry.file_name().to_string_lossy().starts_with('.'))
            .map(|entry| {
                let file_name = entry.file_name().to_string_lossy().into_owned();
                let metadata = entry.metadata().ok()?;
                let is_dir = metadata.is_dir();

                block+=metadata.blocks();

                let mut display_name = if is_dir {
                    file_name.blue().to_string() // Dossiers en bleu
                } else {
                    file_name
                };

                if classify {
                    display_name.push(if is_dir {
                        '/'
                    } else if metadata.permissions().mode() & 0o111 != 0 {
                        '*'
                    } else {
                        ' '
                    });
                }

                if long_format {
                    let permissions = get_permissions(&metadata);
                    let nlink = metadata.nlink();
                    let uid = metadata.uid();
                    let gid = metadata.gid();
                    let owner = get_user_by_uid(uid)
                        .map_or(uid.to_string(), |u| u.name().to_string_lossy().into_owned());
                    let group = get_group_by_gid(gid)
                        .map_or(gid.to_string(), |g| g.name().to_string_lossy().into_owned());
                    let size = metadata.len();
                    let formatted_date = format_date(metadata.modified().unwrap_or(UNIX_EPOCH));

                    Some(format!(
                        "{:<11} {:>3} {:<8} {:<8} {:>8} {} {}",
                        permissions, nlink, owner, group, size, formatted_date, display_name
                    ))
                } else {
                    Some(display_name)
                }
            })
            .flatten()
            .collect();

        if long_format {
            println!("total {}", block/2);
            for file in files {
                println!("{}", file);
            }
        } else {
            println!("{}", files.join("  "));
        }
    } else {
        eprintln!("Erreur : Impossible d'ouvrir le répertoire `{}`", path);
    }
}
