use std::fs;

use crate::utils::utils::{get_destination_path, resolve_path};

// Commande cp: copie un fichier
pub fn cmd_cp(arguments: &[&str]) {
    if arguments.len() != 2 {
        println!("Usage: cp source destination");
        return;
    }

    let source = resolve_path(arguments[0]);
    if !source.exists() {
        println!("Erreur: Le fichier source n'existe pas");
        return;
    }

    let dest_path = get_destination_path(arguments[0], arguments[1]);

    if let Err(e) = fs::copy(source, dest_path) {
        println!("Erreur lors de la copie: {}", e);
    }
}
