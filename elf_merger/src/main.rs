use elf_merger::parser::*;

fn main() {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_else(|| "elf_merger".to_string());

    let Some(bin1) = args.next() else {
        eprintln!("Usage: {program} <path_to_binary>");
        std::process::exit(1);
    };

    let buffer = read_binary(&bin1);
    let elf = parse(&buffer);
    println!("Is 64-bit: {}", elf.is_64);
}
