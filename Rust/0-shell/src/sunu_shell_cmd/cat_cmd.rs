use crate::utils::utils::resolve_path;
use std::fs;

// Commande cat: affiche le contenu d'un fichier
pub fn cmd_cat(arguments: &[&str]) {
    if arguments.is_empty() {
        println!("Veuillez spécifier un fichier");
        return;
    }
    let file_path = resolve_path(arguments[0]);
    match fs::read_to_string(file_path) {
        Ok(content) => println!("{}", content),
        Err(e) => println!("Erreur lors de la lecture du fichier: {}", e),
    }
}
