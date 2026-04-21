use std::{env, path::Path};

use crate::utils::utils::resolve_path;

// Commande cd: change le répertoire courant
pub fn cmd_cd(arguments: &[&str]) {
    let new_dir = if arguments.is_empty() {
        env::var("HOME").unwrap_or_default()
    } else {
        if arguments.len() != 1 {
            println!("cd: too many arguments");
            return;
        } else {
            resolve_path(arguments[0]).to_string_lossy().to_string()
        }
    };
    if let Err(e) = env::set_current_dir(Path::new(&new_dir)) {
        println!("Erreur lors du changement de répertoire: {}", e);
    }
}
