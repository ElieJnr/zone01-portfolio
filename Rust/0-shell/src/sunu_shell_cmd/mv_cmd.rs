use std::fs;

use crate::utils::utils::{get_destination_path, resolve_path};


// Commande mv: déplace ou renomme un fichier
pub fn cmd_mv(arguments: &[&str]) {
    if arguments.len() != 2 {
        println!("Usage: mv source destination");
        return;
    }
    let source = resolve_path(arguments[0]);
    let dest_path = get_destination_path(arguments[0], arguments[1]);
    if let Err(e) = fs::rename(source, dest_path) {
        println!("Erreur lors du déplacement: {}", e);
    }
}

