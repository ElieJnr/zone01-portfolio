use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
};

use crate::{config::config::ServerConfig, server::cgi::run_cgi_script};

pub fn handle_connection(mut stream: TcpStream, server: ServerConfig) -> bool {
    let mut buffer = [0; 2048];

    if let Err(e) = stream.read(&mut buffer) {
        eprintln!("Failed to read from stream: {}", e);
        return false;
    }
    println!("stream: {:?}", stream);

    let request = String::from_utf8_lossy(&buffer);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1));

    let response = match path {
        Some(p) => match server.path.iter().find(|name| name.path == p) {
            Some(name) => {
                if name.file.ends_with(".py") {
                    run_cgi_script(&name.file)
                } else {
                    serve_page(&name.file.clone(), "200 OK")
                }
            }
            None => serve_page(&server.err_path.not_found, "404 NOT FOUND"),
        },
        None => serve_page(&server.err_path.bad_request, "400 BAD REQUEST"),
    };

    if let Err(e) = stream.write_all(response.as_bytes()) {
        eprintln!("Failed to write to stream: {}", e);
        return false;
    }
    if let Err(e) = stream.flush() {
        eprintln!("Failed to flush stream: {}", e);
        return false;
    }

    true
}

fn serve_page(path: &str, status: &str) -> String {
    match fs::read_to_string(path) {
        Ok(contents) => format!(
            "HTTP/1.1 {}\r\nContent-Length: {}\r\n\r\n{}",
            status,
            contents.len(),
            contents
        ),
        Err(_) => "HTTP/1.1 500 INTERNAL SERVER ERROR\r\n\r\nInternal Server Error".to_string(),
    }
}
