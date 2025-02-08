use std::io::{self, Write};

use colored::*;
use shell0::{
    features::job_control::{
        bg_cmd, fg_cmd, jobs_cmd, kill_cmd, launch_process, setup_signal_handlers, JobStatus, Shell,
    },
    sunu_shell_cmd::{
        cat_cmd::cmd_cat, cd_cmd::cmd_cd, clear_cmd::clear_cmd, cp_cmd::cmd_cp, echo_cmd::cmd_echo,
        ls_cmd::cmd_ls, mkdir_cmd::cmd_mkdir, mv_cmd::cmd_mv, pwd_cmd::cmd_pwd, rm_cmd::cmd_rm,
        touch_cmd::touch_cmd,
    },
};

fn main() {
    let shell = Shell::new();
    setup_signal_handlers();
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
            }
            "pwd" => cmd_pwd(),
            "cd" => cmd_cd(arguments),
            "ls" => cmd_ls(arguments),
            "cat" => cmd_cat(arguments),
            "cp" => cmd_cp(arguments),
            "rm" => cmd_rm(arguments),
            "mv" => cmd_mv(arguments),
            "mkdir" => cmd_mkdir(arguments),
            "echo" => cmd_echo(arguments),
            "touch" => touch_cmd(arguments),
            "clear" => clear_cmd(),
            "jobs" => {
                let options = (
                    arguments.first().map(|&s| s == "-l").unwrap_or(false),
                    arguments.first().map(|&s| s == "-p").unwrap_or(false),
                    arguments.first().map(|&s| s == "-r").unwrap_or(false),
                    arguments.first().map(|&s| s == "-s").unwrap_or(false),
                );
                jobs_cmd(&shell, options);
            }
            "bg" => {
                if let Some(job_id) = arguments.get(0).and_then(|s| s.parse::<usize>().ok()) {
                    bg_cmd(&shell, job_id);
                } else {
                    println!("Usage: bg <job_id>");
                }
            }
            "fg" => {
                if let Some(job_id) = arguments.get(0).and_then(|s| s.parse::<usize>().ok()) {
                    fg_cmd(&shell, job_id);
                } else {
                    println!("Usage: fg <job_id>");
                }
            }
            "kill" => {
                if let Some(job_id) = arguments.get(0).and_then(|s| s.parse::<usize>().ok()) {
                    kill_cmd(&shell, job_id);
                } else {
                    println!("Usage: kill <job_id>");
                }
            }
            _ => {
                let background = trimmed.ends_with('&');
                let pid = launch_process(&shell, command, arguments, background);
                if pid > 0 && background {
                    shell.add_job(pid, trimmed.to_string(), JobStatus::Running);
                }
            }
        }
    }
}
