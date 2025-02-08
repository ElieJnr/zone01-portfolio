use libc::waitpid;
use libc::{kill, SIGCONT, SIGKILL};
use libc::{signal, SIGTSTP};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
enum JobStatus {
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
}


pub fn jobs_cmd(shell: &Shell) {
    let jobs = shell.jobs.lock().unwrap();
    for job in jobs.iter() {
        let status_str = match job.status {
            JobStatus::Running => "Running",
            JobStatus::Stopped => "Stopped",
        };
        println!("[{}] {} ({})", job.job_id, job.command, status_str);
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
