use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
};

use crate::{
    config::config::ServerConfig,
    server::cgi::run_cgi_script,
    utils::helpers::{delete, generate_html, list_directory_contents, prepare_cgi_env_vars},
};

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

    let (method, path) = parse_http_request(&request);
    let body = request.split("\r\n\r\n").nth(1).unwrap_or("");

    let response = match path {
        Some(p) => match server.path.iter().find(|name| p == name.path) {
            Some(route) => {
                if route.methods.contains(&method.to_string()) {
                    if route.path.ends_with(".py") {
                        let script = &route.path[1..];
                        let env_vars = prepare_cgi_env_vars(
                            method,
                            p,
                            "",
                            body.len(),
                            &stream.peer_addr().unwrap().ip().to_string(),
                            stream.peer_addr().unwrap().port(),
                            &stream.local_addr().unwrap().ip().to_string(),
                            stream.local_addr().unwrap().port(),
                        );
                        run_cgi_script(script, env_vars, body)
                    } else if route.path == "/delete" {
                        let provenance = take_path(&request);
                        match delete(provenance) {
                            Ok(_) => {
                                let response = "HTTP/1.1 200 OK\r\n";
                                stream.write(response.as_bytes()).unwrap();
                            }
                            Err(_) => {
                                serve_page("public/500.html", "500");
                            }
                        }
                        return true;
                    } else if !route.default.is_empty() {
                        let default_file_path =
                            format!("{}{}", route.root_directory, route.default);
                        serve_page(&default_file_path, "200 OK")
                    } else if route.listing {
                        match list_directory_contents(&route.root_directory) {
                            Ok((folders, files)) => serve_dyn_page(files, folders, "200 OK"),
                            Err(_) => serve_page("public/403.html", "403 Forbidden"),
                        }
                    } else {
                        serve_page("public/403.html", "403 Forbidden")
                    }
                } else {
                    serve_page(&server.err_path.not_allowed, "405 Method Not Allowed")
                }
            }
            None => serve_page(&server.err_path.not_found, "404 Not Found"),
        },
        None => serve_page(&server.err_path.bad_request, "400 Bad Request"),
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

fn take_path(request: &str) -> &str {
    let lines = request.lines();
    if let Some(li) = lines.last() {
        let r: Vec<&str> = li.split('"').collect();
        return r[3];
    }
    ""
}

fn serve_dyn_page(files: Vec<String>, folders: Vec<String>, status: &str) -> String {
    let html = generate_html(files, folders);

    format!(
        "HTTP/1.1 {}\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\n\r\n{}",
        status,
        html.len(),
        html
    )
}
