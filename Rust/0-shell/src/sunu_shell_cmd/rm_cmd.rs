use crate::utils::utils::{remove_path, resolve_path};

// Commande rm: supprime fichiers et dossiers
pub fn cmd_rm(arguments: &[&str]) {
    if arguments.is_empty() {
        println!("Usage: rm [-r] fichier_ou_dossier");
        return;
    }

    let mut recursive = false;
    let mut paths_to_remove = Vec::new();

    for arg in arguments {
        if *arg == "-r" {
            recursive = true;
        } else {
            paths_to_remove.push(*arg);
        }
    }

    if paths_to_remove.is_empty() {
        println!("Veuillez spécifier au moins un fichier ou dossier à supprimer");
        return;
    }

    for path_str in paths_to_remove {
        let path = resolve_path(path_str);

        match remove_path(&path, recursive) {
            Ok(_) => (),
            Err(e) => {
                if path.is_dir() && !recursive {
                    println!(
                        "Erreur: {} est un dossier. Utilisez -r pour supprimer les dossiers",
                        path.display()
                    );
                } else {
                    println!("Erreur lors de la suppression de {}: {}", path.display(), e);
                }
            }
        }
    }
}
