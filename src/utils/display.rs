use std::{io::{self, Write}, process::Command};

pub fn display_progress_bar(current: i32, total: i32) {
    let progress = (current as f64 / total as f64) * 100.0;
    let bar_width = 50;
    let filled = (progress / 100.0 * bar_width as f64) as usize;
    let empty = bar_width - filled;

    let green = "\x1b[32m";
    let reset = "\x1b[0m";

    let bar = format!(
        "[{}{}] {:.2}%",
        format!("{}>{}", "=".repeat(filled), green),
        " ".repeat(empty),
        progress
    );

    eprint!(
        "\r{}{}{} Scanlines remaining: {} ",
        green,
        bar,
        reset,
        total - current
    );

    io::stderr().flush().unwrap();
}

pub fn display_completion_message() {
    let green = "\x1b[32m";
    let yellow = "\x1b[33m";
    let reset = "\x1b[0m";

    eprintln!(
        "\n\n{}[==========✅ ✨🎉✨ RENDER COMPLETE! ✨🎉✨ ✅==========]{}",
        green, reset
    );
    // eprintln!(
    //     "{}The image has been successfully rendered and saved. Enjoy the view!{}",
    //     green, reset
    // );
    eprintln!(
        "{}  [=========✅ ✨🎉✨ ENJOY THE VIEW ✨🎉✨ ✅=========] {}",
        yellow, reset
    );
}

pub fn open_img(output_filename: &str) {
    let open_result = Command::new("xdg-open").arg(output_filename).output();
    let green = "\x1b[32m";
    let red = "\x1b[31m";
    let reset = "\x1b[0m";

    match open_result {
        Ok(_) => println!("{}✨ The image has been successfully generated and opened! 🖼️{}", green, reset),
        Err(e) => eprintln!("{}⚠️ Oops! An error occurred while opening the image: {}. Try opening it manually. 💻{}", red, e, reset),
    }
}