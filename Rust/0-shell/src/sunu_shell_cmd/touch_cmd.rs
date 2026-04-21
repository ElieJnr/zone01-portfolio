use std::fs;

pub fn touch_cmd(args: &[&str]) {
    if args.is_empty() {
        println!("touch: missing file operand");
        return;
    }
    for filename in args {
        if fs::File::create(filename).is_err() {
            println!("Erreur lors de la creationn du fichier. ");
        }
    }
}
