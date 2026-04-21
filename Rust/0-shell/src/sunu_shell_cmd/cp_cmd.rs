use std::{fs, path::Path};

use crate::utils::utils::{get_destination_path, resolve_path};

// Commande cp: copie un fichier ou plusieurs fichiers vers un répertoire
pub fn cmd_cp(arguments: &[&str]) {
    if arguments.len() < 2 {
        println!("Usage: cp source... destination");
        return;
    }

    let last_arg = resolve_path(arguments[arguments.len() - 1]);

    if arguments.len() > 2 && last_arg.is_dir() {
        for &arg in &arguments[..arguments.len() - 1] {
            let source = resolve_path(arg);
            if !source.exists() {
                println!("Erreur: Le fichier source '{}' n'existe pas", arg);
                continue;
            }

            let file_name = Path::new(&source)
                .file_name()
                .unwrap_or_default();

            let dest_file = last_arg.join(file_name);

            if let Err(e) = fs::copy(&source, &dest_file) {
                println!("Erreur lors de la copie de '{}': {}", arg, e);
            }
        }
    } else if arguments.len() == 2 {
        let source = resolve_path(arguments[0]);
        if !source.exists() {
            println!("Erreur: Le fichier source n'existe pas");
            return;
        }

        let dest_path = get_destination_path(arguments[0], arguments[1]);

        if let Err(e) = fs::copy(source, dest_path) {
            println!("Erreur lors de la copie: {}", e);
        }
    } else {
        println!("Erreur: Destination invalide");
    }
}
