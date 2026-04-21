use libc::{execvp, fork, waitpid, WIFSTOPPED, WUNTRACED};
use libc::{kill, SIGCONT, SIGKILL};
use libc::{signal, SIGTSTP};

use std::ffi::CString;
use std::ptr;
use std::sync::{Arc, Mutex};

use crate::sunu_shell_cmd::cat_cmd::cmd_cat;
use crate::sunu_shell_cmd::cd_cmd::cmd_cd;
use crate::sunu_shell_cmd::clear_cmd::clear_cmd;
use crate::sunu_shell_cmd::cp_cmd::cmd_cp;
use crate::sunu_shell_cmd::echo_cmd::cmd_echo;
use crate::sunu_shell_cmd::ls_cmd::cmd_ls;
use crate::sunu_shell_cmd::mkdir_cmd::cmd_mkdir;
use crate::sunu_shell_cmd::mv_cmd::cmd_mv;
use crate::sunu_shell_cmd::pwd_cmd::cmd_pwd;
use crate::sunu_shell_cmd::rm_cmd::cmd_rm;
use crate::sunu_shell_cmd::touch_cmd::touch_cmd;

#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Running,
    Stopped,
}

struct Job {
    job_id: usize,
    pid: i32,
    command: String,
    status: JobStatus,
}

#[derive(Default)]
pub struct Shell {
    jobs: Arc<Mutex<Vec<Job>>>,
}

impl Shell {
    pub fn new() -> Self {
        Shell {
            jobs: Arc::new(Mutex::new(Vec::new()).into()),
        }
    }

    pub fn add_job(&self, pid: i32, command: String, status: JobStatus) {
        let mut jobs = self.jobs.lock().unwrap();
        let job_id = jobs.len() + 1; // Assign a new job ID
        jobs.push(Job {
            job_id,
            pid,
            command,
            status,
        });
    }
}

pub fn jobs_cmd(shell: &Shell, options: (bool, bool, bool, bool)) {
    let (show_pid, pid, running_jobs, stopped_jobs) = options;
    let jobs = shell.jobs.lock().unwrap();
    for job in jobs.iter() {
        let status_str = match job.status {
            JobStatus::Running => "Running",
            JobStatus::Stopped => "Stopped",
        };

        if show_pid {
            println!(
                "[{}] {} {} {}",
                job.job_id, job.pid, status_str, job.command
            );
        } else if pid {
            println!("{}", job.pid);
        } else if running_jobs && status_str == "Running" {
            println!("[{}] {} {}", job.job_id, status_str, job.command);
        } else if stopped_jobs && status_str == "Stopped" {
            println!("[{}] {} {}", job.job_id, status_str, job.command);
        } else {
            println!("[{}] {} {}", job.job_id, status_str, job.command);
        }
    }
}

pub fn fg_cmd(shell: &Shell, job_id: usize) {
    let mut jobs = shell.jobs.lock().unwrap();
    if let Some(pos) = jobs.iter().position(|j| j.job_id == job_id) {
        let job = jobs.remove(pos);
        unsafe { kill(job.pid, SIGCONT) };
        let mut status = 0;
        unsafe { waitpid(job.pid, &mut status, 0) };
    } else {
        println!("No such job: {}", job_id);
    }
}

pub fn bg_cmd(shell: &Shell, job_id: usize) {
    let mut jobs = shell.jobs.lock().unwrap();
    if let Some(job) = jobs
        .iter_mut()
        .find(|j| j.job_id == job_id && j.status == JobStatus::Stopped)
    {
        unsafe { kill(job.pid, SIGCONT) };
        job.status = JobStatus::Running;
    } else {
        println!("No such stopped job: {}", job_id);
    }
}

pub fn kill_cmd(shell: &Shell, job_id: usize) {
    let mut jobs = shell.jobs.lock().unwrap();
    if let Some(pos) = jobs.iter().position(|j| j.job_id == job_id) {
        let job = jobs.remove(pos);
        unsafe { kill(job.pid, SIGKILL) };
    } else {
        println!("No such job: {}", job_id);
    }
}
extern "C" fn handle_sigtstp(_signum: i32) {
    println!("\nJob stopped with Ctrl+Z");
}

pub fn setup_signal_handlers() {
    unsafe {
        signal(SIGTSTP, handle_sigtstp as usize);
    }
}

pub fn launch_process(shell: &Shell, command: &str, args: &[&str], background: bool) -> i32 {
    unsafe {
        let pid = fork();
        if pid == 0 {
            match command {
                "pwd" => cmd_pwd(),
                "cd" => cmd_cd(args),
                "ls" => cmd_ls(args),
                "cat" => cmd_cat(args),
                "cp" => cmd_cp(args),
                "rm" => cmd_rm(args),
                "mv" => cmd_mv(args),
                "mkdir" => cmd_mkdir(args),
                "echo" => cmd_echo(args),
                "touch" => touch_cmd(args),
                "clear" => clear_cmd(),
                _ => {
                    let cmd_c = CString::new(command).unwrap();
                    let args_c: Vec<CString> =
                        args.iter().map(|&arg| CString::new(arg).unwrap()).collect();
                    let mut args_ptr: Vec<*const i8> = args_c.iter().map(|s| s.as_ptr()).collect();
                    args_ptr.insert(0, cmd_c.as_ptr());
                    args_ptr.push(ptr::null());

                    execvp(cmd_c.as_ptr(), args_ptr.as_ptr());
                }
            };
            std::process::exit(1);
        } else if pid > 0 {
            if background {
                shell.add_job(
                    pid,
                    format!("{} {}", command, args.join(" ")),
                    JobStatus::Running,
                );
                println!("[{}] {}", shell.jobs.lock().unwrap().len(), pid);
            } else {
                let mut status = 0;
                waitpid(pid, &mut status, WUNTRACED);
                if WIFSTOPPED(status) {
                    shell.add_job(
                        pid,
                        format!("{} {}", command, args.join(" ")),
                        JobStatus::Stopped,
                    );
                }
            }
            return pid;
        } else {
            eprintln!("Fork failed");
            return -1;
        }
    }
}
