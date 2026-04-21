// Commande echo: affiche les arguments
pub fn cmd_echo(arguments: &[&str]) {
    println!("{}", arguments.join(" "));
}