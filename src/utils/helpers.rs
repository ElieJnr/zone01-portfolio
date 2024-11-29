use std::{collections::HashMap, fs, io, path::Path};

pub fn prepare_cgi_env_vars(
    method: &str,
    path: &str,
    query_string: &str,
    content_length: usize,
    client_addr: &str,
    client_port: u16,
    server_addr: &str,
    server_port: u16,
) -> HashMap<String, String> {
    let mut env_vars = HashMap::new();
    env_vars.insert("GATEWAY_INTERFACE".to_string(), "CGI/1.1".to_string());
    env_vars.insert("SERVER_PROTOCOL".to_string(), "HTTP/1.1".to_string());
    env_vars.insert("REQUEST_METHOD".to_string(), method.to_string());
    env_vars.insert("SCRIPT_NAME".to_string(), path.to_string());
    env_vars.insert("QUERY_STRING".to_string(), query_string.to_string());
    env_vars.insert("CONTENT_LENGTH".to_string(), content_length.to_string());
    env_vars.insert(
        "CONTENT_TYPE".to_string(),
        "application/x-www-form-urlencoded".to_string(),
    );
    env_vars.insert("SERVER_NAME".to_string(), server_addr.to_string());
    env_vars.insert("SERVER_PORT".to_string(), server_port.to_string());
    env_vars.insert("REMOTE_ADDR".to_string(), client_addr.to_string());
    env_vars.insert("REMOTE_PORT".to_string(), client_port.to_string());
    env_vars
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

        if file.ends_with(".py") {
            html.push_str(&format!(
                "<span class='icon'>📄</span><a href='{}'>{}</a>\n",
                file, file_name
            ));
        } else {
            html.push_str(&format!("<span class='icon'>📄 {}</span>\n", file_name));
        }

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
    html.push_str("<div style='position:absolute;position: absolute;top:10px;right:10px;background-color:white;border:none;'><form id='myForm' action='/upload' method='POST' enctype='multipart/form-data'>
    <input type='hidden' id='currentUrl' name='current_url' value=''>
    <input type='file' name='file' /><br>
    <button type='submit'>📥 Upload </button>
    </form></div>");

    // JavaScript
    html.push_str("<script>\n");
    html.push_str("function deleteItem(button) {\n");
    html.push_str("    const path = button.getAttribute('data-path');\n");
    html.push_str("    if (!path) return;\n");
    html.push_str("    if (!confirm(`Are you sure you want to delete \"${path}\"?`)) return;\n");
    html.push_str("    button.disabled = true;\n");
    html.push_str("    fetch('/delete', {\n");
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
    html.push_str(" document.getElementById('myForm').addEventListener('submit', function() {
        document.getElementById('currentUrl').value = window.location.href;
    });");
    html.push_str("</script>\n");

    html.push_str("</body>\n");
    html.push_str("</html>\n");

    html
}

pub fn list_directory_contents(path: &str) -> io::Result<(Vec<String>, Vec<String>)> {
    let entries = fs::read_dir(path)?;

    let mut folders = Vec::new();
    let mut files = Vec::new();

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let path_str = if let Ok(stripped) = path.strip_prefix("./") {
            stripped.to_string_lossy().to_string()
        } else {
            path.to_string_lossy().to_string()
        };

        if path.is_file() {
            files.push("/".to_string() + &path_str);
        } else if path.is_dir() {
            folders.push("/".to_string() + &path_str);
        }
    }

    Ok((folders, files))
}

pub fn delete(chemin: &str) -> io::Result<()> {
    let chemin = format!(".{}", chemin);

    let chemin = Path::new(&chemin);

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
