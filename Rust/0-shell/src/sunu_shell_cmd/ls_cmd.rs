use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    time::UNIX_EPOCH,
};

use colored::Colorize;
use users::{get_group_by_gid, get_user_by_uid};

use crate::utils::utils::{format_date, get_permissions};

// Struct to hold entry data for sorting before formatting
struct EntryData {
    original_name: String,
    is_dir: bool,
    metadata: fs::Metadata,
    classify_marker: Option<char>,
}

pub fn cmd_ls(arguments: &[&str]) {
    let mut options = (false, false, false); // (show_hidden, long_format, classify)
    let mut path = ".".to_string();
    let mut block = 0;
    for &arg in arguments {
        match arg {
            "-a" => options.0 = true,
            "-l" => options.1 = true,
            "-F" => options.2 = true,
            _ => {
                if !arg.starts_with("-") {
                    path = arg.to_string()
                }
            }
        }
    }

    let (show_hidden, long_format, classify) = options;

    if let Ok(entries) = fs::read_dir(&path) {
        let mut entries_data: Vec<EntryData> = entries
            .filter_map(Result::ok)
            .filter(|entry| show_hidden || !entry.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|entry| {
                let original_name = entry.file_name().to_string_lossy().into_owned();
                let metadata = entry.metadata().ok()?;
                let is_dir = metadata.is_dir();

                block += metadata.blocks();

                let classify_marker = if classify {
                    Some(if is_dir {
                        '/'
                    } else if metadata.permissions().mode() & 0o111 != 0 {
                        '*'
                    } else {
                        ' '
                    })
                } else {
                    None
                };

                Some(EntryData {
                    original_name,
                    is_dir,
                    metadata,
                    classify_marker,
                })
            })
            .collect();

        if show_hidden {
            let dot_metadata = fs::metadata(&path).ok();
            if let Some(md) = dot_metadata.clone() {
                block += md.blocks();
                entries_data.push(EntryData {
                    original_name: ".".to_string(),
                    is_dir: md.is_dir(),
                    metadata: md,
                    classify_marker: classify.then(|| '/'),
                });
            }
            if let Some(md) = fs::metadata(format!("{}/..", path)).ok() {
                block += md.blocks();
                entries_data.push(EntryData {
                    original_name: "..".to_string(),
                    is_dir: md.is_dir(),
                    metadata: md,
                    classify_marker: classify.then(|| '/'),
                });
            }
        }

        entries_data.sort_by(|a, b| a.original_name.cmp(&b.original_name));

        let files: Vec<String> = entries_data
            .into_iter()
            .map(|entry| {
                let mut display_name = if entry.is_dir {
                    entry.original_name.blue().to_string()
                } else {
                    entry.original_name.clone()
                };

                if let Some(marker) = entry.classify_marker {
                    display_name.push(marker);
                }

                if long_format {
                    let permissions = get_permissions(&entry.metadata);
                    let nlink = entry.metadata.nlink();
                    let uid = entry.metadata.uid();
                    let gid = entry.metadata.gid();
                    let owner = get_user_by_uid(uid)
                        .map_or(uid.to_string(), |u| u.name().to_string_lossy().into_owned());
                    let group = get_group_by_gid(gid)
                        .map_or(gid.to_string(), |g| g.name().to_string_lossy().into_owned());
                    let size = entry.metadata.len();
                    let formatted_date =
                        format_date(entry.metadata.modified().unwrap_or(UNIX_EPOCH));

                    format!(
                        "{:<11} {:>3} {:<8} {:<8} {:>8} {} {}",
                        permissions, nlink, owner, group, size, formatted_date, display_name
                    )
                } else {
                    display_name
                }
            })
            .collect();

        if long_format {
            println!("total {}", block / 2);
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
