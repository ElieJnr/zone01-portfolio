use libc::{epoll_create1, epoll_ctl, epoll_wait, EPOLLIN, EPOLL_CTL_ADD};
use std::collections::HashMap;
use std::io::{self, Error, ErrorKind};
use std::net::TcpListener;
use std::os::unix::io::{AsRawFd, RawFd};

use crate::config::config::Data;
use super::handler::handle_connection;

const MAX_EVENTS: usize = 10;

fn create_epoll() -> Result<RawFd, io::Error> {
    let epoll_fd = unsafe { epoll_create1(0) };
    if epoll_fd == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(epoll_fd)
}

fn add_fd_to_epoll(epoll_fd: RawFd, fd: RawFd) -> Result<(), io::Error> {
    let mut ev = libc::epoll_event {
        events: EPOLLIN as u32,
        u64: fd as u64,
    };
    let res = unsafe {
        epoll_ctl(epoll_fd, EPOLL_CTL_ADD, fd, &mut ev as *mut libc::epoll_event)
    };
    if res == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn bind_and_listen(host: &str, port: u16) -> Result<TcpListener, io::Error> {
    let listener = TcpListener::bind(format!("{}:{}", host, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

fn handle_epoll_events(epoll_fd: RawFd, listener_map: &HashMap<RawFd, TcpListener>, data: &Data) -> Result<(), io::Error> {
    let mut events = vec![libc::epoll_event { events: 0, u64: 0 }; MAX_EVENTS];

    loop {
        let nfds = unsafe { epoll_wait(epoll_fd, events.as_mut_ptr(), MAX_EVENTS as i32, 1000) };

        if nfds == -1 {
            return Err(io::Error::last_os_error());
        }

        for i in 0..nfds as usize {
            let event = &events[i];
            let fd = event.u64 as RawFd;

            if event.events & EPOLLIN as u32 != 0 {
                if let Some(listener) = listener_map.get(&fd) {
                    let (stream, _) = listener.accept()?;
                    let server = data.get_path(listener.local_addr()?.to_string());
                    if let Some(server) = server {
                        handle_connection(stream, server);
                    } else {
                        return Err(Error::new(ErrorKind::NotFound, "Server not found"));
                    }
                }
            }
        }
    }
}

pub fn run_servers(data: &Data) -> Result<(), io::Error> {
    let epoll_fd = create_epoll()?;
    let mut listener_map = HashMap::new();

    for server_config in &data.config {
        for &port in &server_config.port {
            let listener = bind_and_listen(&server_config.host, port)?;
            add_fd_to_epoll(epoll_fd, listener.as_raw_fd())?;
            listener_map.insert(listener.as_raw_fd(), listener);
            println!(
                "{} server running on {}:{}",
                server_config.name, server_config.host, port
            );
        }
    }

    handle_epoll_events(epoll_fd, &listener_map, data)
}