use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::env;
use std::fs;
use colored::*;

// Fonction qui convertit un chemin relatif en chemin absolu
fn resolve_path(path_str: &str) -> PathBuf {
    let path = Path::new(path_str);
    if path.is_absolute() {
        return path.to_path_buf();
    }
    
    if let Ok(current_dir) = env::current_dir() {
        if let Ok(canonical) = current_dir.join(path).canonicalize() {
            return canonical;
        }
    }
    
    path.to_path_buf()
}

// Gestion des chemins de destination pour cp et mv
fn get_destination_path(source: &str, destination: &str) -> PathBuf {
    let dest_path = resolve_path(destination);
    
    if dest_path.is_dir() {
        let source_name = Path::new(source)
            .file_name()
            .unwrap_or_default();
        dest_path.join(source_name)
    } else {
        dest_path
    }
}

// Suppression de fichiers/dossiers
fn remove_path(path: &Path, recursive: bool) -> io::Result<()> {
    if path.is_dir() {
        if recursive {
            fs::remove_dir_all(path)
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Cannot remove directory without -r option"
            ))
        }
    } else {
        fs::remove_file(path)
    }
}

// Commande pwd: affiche le répertoire courant
fn cmd_pwd() {
    if let Ok(current_dir) = env::current_dir() {
        println!("{}", current_dir.display());
    } else {
        println!("Erreur lors de la récupération du répertoire courant");
    }
}

// Commande cd: change le répertoire courant
fn cmd_cd(arguments: &[&str]) {
    let new_dir = if arguments.is_empty() {
        env::var("HOME").unwrap_or_default()
    } else {
        resolve_path(arguments[0]).to_string_lossy().to_string()
    };
    
    if let Err(e) = env::set_current_dir(Path::new(&new_dir)) {
        println!("Erreur lors du changement de répertoire: {}", e);
    }
}

// Commande ls: liste le contenu d'un répertoire
fn cmd_ls(arguments: &[&str]) {
    let dir_path = if arguments.is_empty() {
        ".".to_string()
    } else {
        resolve_path(arguments[0]).to_string_lossy().to_string()
    };

    if let Ok(entries) = fs::read_dir(dir_path) {
        for entry in entries {
            if let Ok(entry) = entry {
                println!("{}", entry.path().display());
            }
        }
    } else {
        println!("Erreur lors de la lecture du répertoire");
    }
}

// Commande cat: affiche le contenu d'un fichier
fn cmd_cat(arguments: &[&str]) {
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

// Commande cp: copie un fichier
fn cmd_cp(arguments: &[&str]) {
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

// Commande rm: supprime fichiers et dossiers
fn cmd_rm(arguments: &[&str]) {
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
                    println!("Erreur: {} est un dossier. Utilisez -r pour supprimer les dossiers", path.display());
                } else {
                    println!("Erreur lors de la suppression de {}: {}", path.display(), e);
                }
            }
        }
    }
}

// Commande mv: déplace ou renomme un fichier
fn cmd_mv(arguments: &[&str]) {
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

// Commande mkdir: crée un nouveau répertoire
fn cmd_mkdir(arguments: &[&str]) {
    if arguments.is_empty() {
        println!("Veuillez spécifier un nom de répertoire");
        return;
    }
    let dir_path = resolve_path(arguments[0]);
    if let Err(e) = fs::create_dir(dir_path) {
        println!("Erreur lors de la création du répertoire: {}", e);
    }
}

// Commande echo: affiche les arguments
fn cmd_echo(arguments: &[&str]) {
    println!("{}", arguments.join(" "));
}

fn main() {
    loop {
        // Affiche le prompt en rouge
        print!("{}", "sunu-0shell$ ".red());
        io::stdout().flush().unwrap();

        // Lecture de la commande utilisateur
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Erreur de lecture");
            continue;
        }

        // Traitement de la commande
        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Découpage de la commande en arguments
        let args: Vec<&str> = trimmed.split_whitespace().collect();
        if args.is_empty() {
            continue;
        }

        // Extraction de la commande et des arguments
        let command = args[0];
        let arguments = &args[1..];

        // Exécution de la commande appropriée
        match command {
            "exit" => {
                println!("Au revoir !");
                break;
            },
            "pwd" => cmd_pwd(),
            "cd" => cmd_cd(arguments),
            "ls" => cmd_ls(arguments),
            "cat" => cmd_cat(arguments),
            "cp" => cmd_cp(arguments),
            "rm" => cmd_rm(arguments),
            "mv" => cmd_mv(arguments),
            "mkdir" => cmd_mkdir(arguments),
            "echo" => cmd_echo(arguments),
            _ => println!("Commande non reconnue: {}", command),
        }
    }
}