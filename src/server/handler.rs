use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
};

use crate::{config::config::ServerConfig, server::cgi::run_cgi_script};

const MAX_REQUEST_SIZE: usize = 2048;

pub fn handle_connection(mut stream: TcpStream, server: ServerConfig) -> bool {
    let mut buffer = [0; MAX_REQUEST_SIZE];

    if let Err(e) = stream.read(&mut buffer) {
        eprintln!("Failed to read from stream: {}", e);
        return false;
    }
    println!("stream: {:?}", stream);

    let request = String::from_utf8_lossy(&buffer);

    if request.len() > MAX_REQUEST_SIZE {
        let response = serve_page(&server.err_path.bad_request, "400 BAD REQUEST");
        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("Failed to write to stream: {}", e);
            return false;
        }
        if let Err(e) = stream.flush() {
            eprintln!("Failed to flush stream: {}", e);
            return false;
        }
        return false;
    }

    let (_method, path) = parse_http_request(&request);

    let response = match path {
        Some(p) => match server.path.iter().find(|name| name.path == p) {
            Some(name) => {
                if name.default != "" {
                    serve_page(&name.default, "200 OK")
                } else if name.listing {
                    run_cgi_script("cgi/script.py", name.file.clone(), name.folder.clone())
                } else {
                    serve_page("public/403.html", "403 Forbidden")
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

fn parse_http_request(request: &str) -> (&str, Option<&str>) {
    let mut lines = request.lines();
    if let Some(first_line) = lines.next() {
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() >= 2 {
            return (parts[0], Some(parts[1]));
        }
    }
    ("", None)
}
