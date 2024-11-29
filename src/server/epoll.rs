use colored::*;
use libc::{epoll_ctl, EPOLLIN, EPOLL_CTL_ADD};
use std::collections::HashMap;
use std::io::{self, Error, ErrorKind};
use std::net::TcpListener;
use std::os::unix::io::{AsRawFd, RawFd};
use std::time::{Duration, Instant};

use super::handler::handle_connection;
use crate::config::config::Data;

const MAX_EVENTS: usize = 1024;

#[allow(unused_macros)]
macro_rules! syscall {
    ($fn: ident ( $($arg: expr),* $(,)* ) ) => {{
        let res = unsafe { libc::$fn($($arg, )*) };
        if res == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(res)
        }
    }};
}

fn epoll_create() -> io::Result<RawFd> {
    let fd = syscall!(epoll_create1(0))?;
    if let Ok(flags) = syscall!(fcntl(fd, libc::F_GETFD)) {
        let _ = syscall!(fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC));
    }
    Ok(fd)
}

fn add_fd_to_epoll(epoll_fd: RawFd, fd: RawFd) -> Result<(), io::Error> {
    let mut ev = libc::epoll_event {
        events: (EPOLLIN) as u32, // Only listen for incoming data by default
        u64: fd as u64,
    };
    let res = unsafe { epoll_ctl(epoll_fd, EPOLL_CTL_ADD, fd, &mut ev as *mut _) };
    if res == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn poll_events(epoll_fd: RawFd) -> io::Result<Vec<libc::epoll_event>> {
    let mut events = vec![libc::epoll_event { events: 0, u64: 0 }; MAX_EVENTS];
    let nfds = syscall!(epoll_wait(
        epoll_fd,
        events.as_mut_ptr(),
        MAX_EVENTS as i32,
        1000
    ))?;
    Ok(events.into_iter().take(nfds as usize).collect())
}

fn bind_and_listen(host: &str, port: u16) -> Result<TcpListener, io::Error> {
    let listener = TcpListener::bind(format!("{}:{}", host, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

fn handle_epoll_events(
    epoll_fd: RawFd,
    listener_map: &HashMap<RawFd, TcpListener>,
    data: &Data,
    connection_timeouts: &mut HashMap<RawFd, Instant>,
) -> Result<(), io::Error> {
    loop {
        let events = poll_events(epoll_fd)?;

        for event in events {
            let fd = event.u64 as RawFd;

            if let Some(listener) = listener_map.get(&fd) {
                if let Ok((stream, _)) = listener.accept() {
                    println!(
                        "📞 New connection from {}",
                        stream.peer_addr().unwrap().ip().to_string()
                    );

                    // Timeout tracking
                    let connection_fd = stream.as_raw_fd();
                    connection_timeouts.insert(connection_fd, Instant::now());

                    let server = data.get_path(listener.local_addr()?.to_string());
                    if let Some(server) = server {
                        if handle_connection(stream, server) {
                            connection_timeouts.remove(&connection_fd);
                        }
                    } else {
                        return Err(Error::new(ErrorKind::NotFound, "Server not found"));
                    }
                } else {
                    eprintln!("Failed to accept connection on listener");
                }
            } else if connection_timeouts.contains_key(&fd) {
                // Timeout handling
                if let Some(&start_time) = connection_timeouts.get(&fd) {
                    if start_time.elapsed() > Duration::from_secs(30) {
                        eprintln!("Closing idle connection: fd {}", fd);
                        let _ = unsafe { libc::close(fd) };
                        connection_timeouts.remove(&fd);
                    }
                }
            }
        }
    }
}

pub fn run_servers(data: &Data) -> Result<(), io::Error> {
    let epoll_fd = epoll_create()?;
    let mut listener_map = HashMap::new();
    let mut connection_timeouts: HashMap<RawFd, Instant> = HashMap::new();

    for server_config in &data.config {
        for &port in &server_config.port {
            match bind_and_listen(&server_config.host, port) {
                Ok(listener) => {
                    add_fd_to_epoll(epoll_fd, listener.as_raw_fd())?;
                    listener_map.insert(listener.as_raw_fd(), listener);

                    println!("{}", "🚀 Starting the Rust HTTP Server".bold().green());
                    println!(
                        "{} {}://{}:{}",
                        "🌐 Listening on".blue(),
                        "http".bold().yellow(),
                        server_config.host.bold().cyan(),
                        port.to_string().bold().cyan()
                    );
                }
                Err(ref e) if e.kind() == io::ErrorKind::AddrInUse => {
                    println!("Port {} is already in use, skipping...", port);
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
    }
    println!("{}", "Press Ctrl+C to stop the server".italic().dimmed());
    handle_epoll_events(epoll_fd, &listener_map, data, &mut connection_timeouts)
}
