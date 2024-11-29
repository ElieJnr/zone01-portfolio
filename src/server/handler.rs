use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Write},
    net::TcpStream,
};

use serde_json::Value;

use crate::{
    config::config::ServerConfig,
    server::cgi::run_cgi_script,
    utils::helpers::{
        delete, generate_html, list_directory_contents, parse_request_body, prepare_cgi_env_vars,
    },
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
        let response = serve_page(&server.err_path.error, "413 Too Large");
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
    let body = match parse_request_body(&request) {
        Some(body) => body,
        None => "".to_string(), // Return an empty string if body parsing fails
    };
    let response = match path {
        Some(p) => match server.path.iter().find(|name| p == name.path) {
            Some(route) => {
                if route.methods.contains(&method.to_string()) {
                    if !route.redirection.is_empty() {
                        let response = format!(
                            "HTTP/1.1 302 Found\r\n\
                    Location: {}\r\n\
                    Content-Length: 0\r\n\r\n",
                            route.redirection
                        );

                        stream.write_all(response.as_bytes()).unwrap();
                        stream.flush().unwrap();

                        return true;
                    } else if route.path.ends_with(".py") {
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
                        run_cgi_script(script, env_vars, &body)
                    } else if route.path == "/delete" {
                        let provenance = take_path(&request);
                        match delete(provenance) {
                            Ok(_) => {
                                let response = "HTTP/1.1 200 OK\r\n";
                                stream.write(response.as_bytes()).unwrap();
                            }
                            Err(_) => {
                                serve_page("public/error.html", "500");
                            }
                        }
                        return true;
                    } else if route.path == "/upload" {
                        let response = handle_file_upload(&request, &body);

                        if let Err(e) = stream.write_all(response.as_bytes()) {
                            eprintln!("Failed to write to stream: {}", e);
                        }
                        if let Err(e) = stream.flush() {
                            eprintln!("Failed to flush stream: {}", e);
                        }
                        return true;
                    } else if !route.default.is_empty() {
                        let default_file_path =
                            format!("{}{}", route.root_directory, route.default);
                        serve_page(&default_file_path, "200 OK")
                    } else if route.listing {
                        match list_directory_contents(&route.root_directory) {
                            Ok((folders, files)) => serve_dyn_page(files, folders, "200 OK"),
                            Err(_) => serve_page("public/error.html", "403 Forbidden"),
                        }
                    } else {
                        serve_page("public/error.html", "403 Forbidden")
                    }
                } else {
                    serve_page(&server.err_path.error, "405 Method Not Allowed")
                }
            }
            None => serve_page(&server.err_path.error, "404 Not Found"),
        },
        None => serve_page(&server.err_path.error, "400 Bad Request"),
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

fn generate_error_page(status: &str, content: &str) -> String {
    let mut error_messages = HashMap::new();
    error_messages.insert("400", "Bad Request");
    error_messages.insert("403", "Forbidden");
    error_messages.insert("404", "Page Not Found");
    error_messages.insert("405", "Method Not Allowed");
    error_messages.insert("413", "Too Large");
    error_messages.insert("500", "Internal Server Error");
    let message = error_messages
        .get(status.split_whitespace().nth(0).unwrap_or(""))
        .unwrap_or(&"Unknown Error");
    let rslt = content.replace("{CODE}", status.split_whitespace().nth(0).unwrap_or(""));
    rslt.replace("{MESSAGE}", &message)
}

fn serve_page(path: &str, status: &str) -> String {
    match fs::read_to_string(path) {
        Ok(contents) => {
            let response_content = if status != "200 OK" {
                generate_error_page(status, &contents)
            } else {
                contents
            };

            format!(
                "HTTP/1.1 {}\r\nContent-Length: {}\r\n\r\n{}",
                status,
                response_content.len(),
                response_content
            )
        }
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

fn handle_file_upload(request: &str, body: &str) -> String {
    if !request.contains("Content-Type: application/json") {
        return "HTTP/1.1 400 Bad Request\r\n\r\nExpected Content-Type: application/json."
            .to_string();
    }

    let mut payload: Result<Value, serde_json::Error> = Ok("".into());
    if let Some(index) = body.find('}') {
        let json_body = &body[..=index];
        println!("Trimmed valid JSON body: {}", json_body);
        payload = serde_json::from_str(json_body);
    }

    println!("{:?}", payload);

    match payload {
        Ok(payload) => {
            let file_name = payload["name"].as_str().unwrap_or("");
            let file_content = payload["content"].as_str().unwrap_or("");

            if !file_name.ends_with(".txt") {
                return "HTTP/1.1 400 Bad Request\r\n\r\nOnly .txt files are allowed.".to_string();
            }

            let upload_folder = "uploads";
            if let Err(e) = fs::create_dir_all(upload_folder) {
                eprintln!("Failed to create upload folder: {}", e);
                return "HTTP/1.1 500 Internal Server Error\r\n\r\nFailed to create upload folder."
                    .to_string();
            }

            let file_path = format!("{}/{}", upload_folder, file_name);

            if let Err(e) = save_file(&file_path, file_content.as_bytes()) {
                eprintln!("Failed to save file: {}", e);
                return "HTTP/1.1 500 Internal Server Error\r\n\r\nFailed to save file."
                    .to_string();
            }

            return format!(
                "HTTP/1.1 200 OK\r\n\r\nFile '{}' uploaded successfully to '{}'",
                file_name, file_path
            );
        }
        Err(e) => {
            eprintln!("Error parsing JSON: {}", e);

            return "HTTP/1.1 400 Bad Request\r\n\r\nInvalid JSON payload.".to_string();
        }
    }
}

fn save_file(path: &str, content: &[u8]) -> Result<(), io::Error> {
    let mut file = File::create(path)?;
    file.write_all(content)?;
    Ok(())
}
