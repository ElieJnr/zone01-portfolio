use std::env;

// Commande pwd: affiche le répertoire courant
pub fn cmd_pwd() {
    if let Ok(current_dir) = env::current_dir() {
        println!("{}", current_dir.display());
    } else {
        println!("Erreur lors de la récupération du répertoire courant");
    }
}
