use std::fs;

use crate::utils::utils::resolve_path;

// Commande mkdir: crée un nouveau répertoire
pub fn cmd_mkdir(arguments: &[&str]) {
    if arguments.is_empty() {
        println!("Veuillez spécifier un nom de répertoire");
        return;
    }
    for path in arguments {
        let dir_path = resolve_path(path);
        if let Err(e) = fs::create_dir(dir_path) {
            println!("Erreur lors de la création du répertoire: {}", e);
        }
    }
}
