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

    let (method, path) = parse_http_request(&request);


    let response = match path {
        Some(p) => match server.path.iter().find(|name| p == name.path) {
            Some(route) => {
                if route.methods.contains(&method.to_string()) {
                    if route.file.iter().any(|f| f.ends_with(".py")) && route.path == "/cgi" {
                        let script = route.file.iter().find(|f| f.ends_with(".py")).unwrap();
                        run_cgi_script(script)
                    } else if route.listing {
                        serve_dyn_page(route.file.clone(), route.folder.clone(), "200 OK")
                    } else if !route.default.is_empty() {
                        serve_page(&route.default, "200 OK")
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

fn serve_dyn_page(files: Vec<String>, folders: Vec<String>, status: &str) -> String {
    let html = generate_html(files, folders);

    format!(
        "HTTP/1.1 {}\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\n\r\n{}",
        status,
        html.len(),
        html
    )
}

pub fn generate_html(files: Vec<String>, folders: Vec<String>) -> String {
    let mut html = String::new(); // Crée une nouvelle chaîne vide pour stocker le HTML

    html.push_str("<!DOCTYPE html>\n");
    html.push_str("<html>\n");
    html.push_str("<body>\n");

    html.push_str("<h1>Files</h1>\n");
    for file in files {
        let file_name = file.split('/').last().unwrap_or(&file);
        html.push_str(&format!("<p>{}</p>\n", file_name));
    }

    html.push_str("<h1>Folders</h1>\n");
    for folder in folders {
        let folder_name = folder.split('/').last().unwrap_or(&folder);
        html.push_str(&format!("<a href='{}'>{}</a><br>\n", folder, folder_name));
    }

    html.push_str("</body>\n");
    html.push_str("</html>\n");

    html
}
