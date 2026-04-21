use elf_merger::{parser::*, merger::*, injector::*};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 || args.len() > 4 {
        eprintln!("Usage: {} <bin1> <bin2> [output]

If `output` is omitted, bin1 is modified in-place.", args[0]);
        std::process::exit(1);
    }

    let bin1_path = &args[1];
    let bin2_path = &args[2];
    let output_path = if args.len() == 4 { &args[3] } else { bin1_path };

    let bin1 = parse_binary(bin1_path);
    let bin2 = parse_binary(bin2_path);

    // Merge data sections
    let mut merged = merge_data_sections(&bin1, &bin2);

    // Inject text section
    if let Err(e) = inject_text_section(&mut merged, &bin1, &bin2) {
        eprintln!("Error injecting text: {}", e);
        std::process::exit(1);
    }

    // Write the merged binary (headers not updated yet)
    std::fs::write(output_path, &merged.data).unwrap();
    println!("Merged binary written to {}", output_path);
}
