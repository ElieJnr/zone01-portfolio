use std::{
    fs, io,
    io::{Read, Write},
    net::TcpStream,
    path::Path,
};

use crate::{
    config::config::ServerConfig, server::cgi::run_cgi_script, utils::helpers::prepare_cgi_env_vars,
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

pub fn generate_html(files: Vec<String>, folders: Vec<String>) -> String {
    let mut html = String::new();

    html.push_str("<!DOCTYPE html>\n");
    html.push_str("<html lang='en'>\n");
    html.push_str("<head>\n");
    html.push_str("<meta charset='UTF-8'>\n");
    html.push_str("<meta name='viewport' content='width=device-width, initial-scale=1.0'>\n");
    html.push_str("<title>Files and Folders</title>\n");
    html.push_str("<style>\n");
    html.push_str("  body { font-family: Arial, sans-serif; background-color: #f4f4f9; color: #333; margin: 0; padding: 0; }\n");
    html.push_str("  .container { margin: 20px auto; max-width: 800px; background: #fff; padding: 20px; border-radius: 8px; box-shadow: 0 4px 10px rgba(0, 0, 0, 0.1); }\n");
    html.push_str("  h1 { font-size: 1.5rem; color: #222; border-bottom: 1px solid #ddd; padding-bottom: 5px; }\n");
    html.push_str("  .item { display: flex; justify-content: space-between; align-items: center; margin: 10px 0; padding: 10px; border: 1px solid #ddd; border-radius: 4px; }\n");
    html.push_str("  .item a { text-decoration: none; color: #0066cc; flex-grow: 1; }\n");
    html.push_str("  .item a:hover { text-decoration: underline; }\n");
    html.push_str("  .button { background-color: #d9534f; color: white; border: none; padding: 5px 10px; cursor: pointer; border-radius: 3px; }\n");
    html.push_str("  .button:hover { background-color: #c9302c; }\n");
    html.push_str("  .icon { margin-right: 10px; }\n");
    html.push_str("  @media (max-width: 600px) { .item { flex-direction: column; align-items: flex-start; } }\n");
    html.push_str("</style>\n");
    html.push_str("</head>\n");
    html.push_str("<body>\n");

    html.push_str("<div class='container'>\n");

    // Section: Files
    html.push_str("<h1>Files</h1>\n");
    for file in &files {
        let file_name = file.split('/').last().unwrap_or(file);
        html.push_str("<div class='item'>\n");
        html.push_str(&format!(
            "<span class='icon'>📄</span><a href='{}'>{}</a>\n",
            file, file_name
        ));
        html.push_str(&format!(
            "<button class='button' data-path='{}' onclick='deleteItem(this)'>Delete</button>\n",
            file
        ));
        html.push_str("</div>\n");
    }

    // Section: Folders
    html.push_str("<h1>Folders</h1>\n");
    for folder in &folders {
        let folder_name = folder.split('/').last().unwrap_or(folder);
        html.push_str("<div class='item'>\n");
        html.push_str(&format!(
            "<span class='icon'>📁</span><a href='{}'>{}</a>\n",
            folder, folder_name
        ));
        html.push_str(&format!(
            "<button class='button' data-path='{}' onclick='deleteItem(this)'>Delete</button>\n",
            folder
        ));
        html.push_str("</div>\n");
    }

    html.push_str("</div>\n");

    // JavaScript
    html.push_str("<script>\n");
    html.push_str("function deleteItem(button) {\n");
    html.push_str("    const path = button.getAttribute('data-path');\n");
    html.push_str("    if (!path) return;\n");
    html.push_str("    if (!confirm(`Are you sure you want to delete \"${path}\"?`)) return;\n");
    html.push_str("    button.disabled = true;\n");
    html.push_str("    fetch('delete', {\n");
    html.push_str("        method: 'DELETE',\n");
    html.push_str("        headers: { 'Content-Type': 'application/json' },\n");
    html.push_str("        body: JSON.stringify({ path }),\n");
    html.push_str("    })\n");
    html.push_str(
        "    .then(response => response.ok ? location.reload() : response.text().then(alert))\n",
    );
    html.push_str("    .catch(err => alert(`Error: ${err.message}`))\n");
    html.push_str("    .finally(() => button.disabled = false);\n");
    html.push_str("}\n");
    html.push_str("</script>\n");

    html.push_str("</body>\n");
    html.push_str("</html>\n");

    html
}

fn list_directory_contents(path: &str) -> io::Result<(Vec<String>, Vec<String>)> {
    let entries = fs::read_dir(path)?;

    let mut folders = Vec::new();
    let mut files = Vec::new();

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let path_str = path.to_string_lossy().to_string();

        if path.is_file() {
            files.push(path_str);
        } else if path.is_dir() {
            folders.push(path_str);
        }
    }

    Ok((folders, files))
}

fn delete(chemin: &str) -> io::Result<()> {
    let chemin = Path::new(chemin);

    if chemin.is_file() {
        fs::remove_file(chemin)?;
        println!("Fichier supprimé : {}", chemin.display());
    } else if chemin.is_dir() {
        for entry in fs::read_dir(chemin)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                delete(path.to_str().unwrap())?;
            } else {
                fs::remove_file(path)?;
            }
        }
        fs::remove_dir(chemin)?;
        println!("Dossier supprimé : {}", chemin.display());
    }

    Ok(())
}
