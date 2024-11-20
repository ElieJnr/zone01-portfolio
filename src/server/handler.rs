use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
};

use crate::config::config::ServerConfig;

pub fn handle_connection(mut stream: TcpStream, server: ServerConfig) {
    let mut buffer = [0; 1024];


    if stream.read(&mut buffer).is_err() {
        eprintln!("Failed to read from stream.");
        return;
    }

    println!("Request received: {:?}", stream);

    let request = String::from_utf8_lossy(&buffer);

    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1));

    let response = match path {
        Some(p) => match server.path.iter().find(|name| name.path == p) {
            Some(name) => serve_page(name.file.clone(), "200 OK".to_string()),
            None => serve_page(server.err_path.not_found, "404 NOT FOUND".to_string()),
        },
        None => serve_page(server.err_path.bad_request, "400 BAD REQUEST".to_string()),
    };

    if stream.write_all(response.as_bytes()).is_err() {
        eprintln!("Failed to write to stream.");
    }
    let _ = stream.flush();
}

fn serve_page(path: String, status: String) -> String {
    let response = match fs::read_to_string(path) {
        Ok(contents) => {
            format!(
                "HTTP/1.1 {}\r\nContent-Length: {}\r\n\r\n{}",
                status,
                contents.len(),
                contents
            )
        }
        Err(_) => format!("HTTP/1.1 500 INTERNAL SERVER ERROR\r\n\r\nInternal Server Error"),
    };
    response
}
