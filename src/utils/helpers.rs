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
    html.push_str("<title>File Manager</title>\n");
    html.push_str("<style>\n");
    html.push_str(
        "
      body {
          font-family: 'Inter', sans-serif;
          background: #f9f9fb;
          color: #333;
          margin: 0;
          padding: 0;
          display: flex;
          justify-content: center;
          align-items: center;
          min-height: 100vh;
      }
      .container {
          width: 100%;
          max-width: 960px;
          background: #ffffff;
          padding: 30px;
          border-radius: 12px;
          box-shadow: 0 10px 25px rgba(0, 0, 0, 0.1);
          animation: fadeIn 0.5s ease-out;
      }
      @keyframes fadeIn {
          from {
              opacity: 0;
              transform: scale(0.9);
          }
          to {
              opacity: 1;
              transform: scale(1);
          }
      }
      h1 {
          font-size: 1.8rem;
          color: #222;
          margin-bottom: 20px;
          text-align: center;
      }
      .item {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 15px;
          margin: 10px 0;
          background: #f5f6fa;
          border: 1px solid #e0e0e0;
          border-radius: 8px;
          transition: transform 0.2s ease, box-shadow 0.2s ease;
      }
      .item:hover {
          transform: translateY(-3px);
          box-shadow: 0 5px 15px rgba(0, 0, 0, 0.1);
      }
      .item a {
          text-decoration: none;
          color: #0066cc;
          font-weight: 500;
          display: flex;
          align-items: center;
      }
      .item a:hover {
          color: #004999;
      }
      .icon {
          margin-right: 10px;
          font-size: 1.2rem;
      }
      .trash-icon {
          font-size: 1.2rem;
          color: #ff4757;
          cursor: pointer;
          transition: transform 0.2s ease, color 0.3s ease;
      }
      .trash-icon:hover {
          color: #e84141;
          transform: scale(1.1);
      }
      .upload-form {
          margin-top: 30px;
          padding: 15px;
          background: #f1f1f1;
          border: 1px dashed #d1d1d1;
          border-radius: 8px;
          text-align: center;
      }
      .upload-form input[type='file'] {
          display: none;
      }
      .upload-label {
          display: inline-block;
          padding: 10px 20px;
          background: #22a6b3;
          color: white;
          border-radius: 6px;
          cursor: pointer;
          font-size: 0.9rem;
          transition: background 0.3s ease;
      }
      .upload-label:hover {
          background: #1e90b3;
      }
      .upload-form button {
          margin-top: 10px;
          padding: 8px 16px;
          background: #20c997;
          color: white;
          border: none;
          border-radius: 6px;
          cursor: pointer;
          font-size: 0.9rem;
          transition: background 0.3s ease;
      }
      .upload-form button:hover {
          background: #18a77d;
      }
    ",
    );
    html.push_str("</style>\n");
    html.push_str("</head>\n");
    html.push_str("<body>\n");

    html.push_str("<div class='container'>\n");

    // Section: Files
    html.push_str("<h1>📂 Files</h1>\n");
    for ffile in &files {
        let file = if ffile.starts_with("//") {
            ffile.strip_prefix("//").unwrap_or(&ffile).to_string()
        } else {
            ffile.to_string()
        };

        let file_name = file.split('/').last().unwrap_or(&file);
        html.push_str("<div class='item'>\n");
        // if file
        if file.ends_with(".py") {
            html.push_str(&format!(
                "<span class='icon'>📄</span><a href='{}'>{}</a>\n",
                file, file_name
            ));
        } else {
            html.push_str(&format!("<span class='icon'>📄 {}</span>\n", file_name));
        }
        html.push_str(&format!(
            "<span class='trash-icon' data-path='{}' onclick='deleteItem(this)'>&#128465;</span>\n",
            file
        ));
        html.push_str("</div>\n");
    }

    // Section: Folders
    html.push_str("<h1>📁 Folders</h1>\n");
    for ffolder in &folders {
        let folder = if ffolder.starts_with("//") {
            ffolder.strip_prefix("//").unwrap_or(&ffolder).to_string()
        } else {
            ffolder.to_string()
        };

        let folder_name = folder.split('/').last().unwrap_or(&folder);
        html.push_str("<div class='item'>\n");
        html.push_str(&format!(
            "<a href='{}'><span class='icon'>📂</span>{}</a>\n",
            folder, folder_name
        ));
        html.push_str(&format!(
            "<span class='trash-icon' data-path='{}' onclick='deleteItem(this)'>&#128465;</span>\n",
            folder
        ));
        html.push_str("</div>\n");
    }

    // Upload Form
    html.push_str("<div class='upload-form'>\n");
    html.push_str("<label for='file-upload' class='upload-label'>📤 Choose a file</label>\n");
    html.push_str("<input id='file-upload' type='file' name='file' />\n");
    html.push_str("<button onclick='uploadFile()'>Upload</button>\n");
    html.push_str("</div>\n");

    // JavaScript
    html.push_str("<script>\n");
    html.push_str(
        "
      function deleteItem(icon) {
          const path = icon.getAttribute('data-path');
          if (!confirm(`Are you sure you want to delete ${path}?`)) return;

          fetch('/delete', {
              method: 'DELETE',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ path }),
          })
          .then(response => {
              if (response.ok) {
                  location.reload();
              } else {
                  alert('Failed to delete item.');
              }
          });
      }

 function uploadFile() {
    const fileInput = document.getElementById('file-upload');
    
    if (!fileInput.files.length) {
        displayError('Please select a file to upload.');
        return;
    }

    const file = fileInput.files[0];
    const fileName = file.name;

    if (!isValidFile(fileName)) {
        displayError('Only .txt files are allowed.');
        return;
    }

    readFileContent(file)
        .then(fileContent => {
            const payload = { name: fileName, content: fileContent };
            return sendFileToServer(payload);
        })
        .then(response => {
            if (response.ok) {
                alert('File uploaded successfully!');
                location.reload();
            } else {
                handleUploadError(response);
            }
        })
        .catch(err => displayError(`Error: ${err.message}`));
}

function isValidFile(fileName) {
    return fileName.endsWith('.txt');
}

function readFileContent(file) {
    return new Promise((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = event => resolve(event.target.result);
        reader.onerror = () => reject(new Error('Failed to read file.'));
        reader.readAsText(file);
    });
}

function sendFileToServer(payload) {
    return fetch('/upload', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload)
    });
}

function handleUploadError(response) {
    if (response.status === 413) {
        displayError('File is too large to upload. Please choose a smaller file.');
    } else {
        response.text().then(text => displayError(`Failed to upload file: ${text}`));
    }
}

function displayError(message) {
    alert(message);
}


    ",
    );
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

pub fn parse_request_body(request: &str, chunk: bool) -> Option<String> {
    if chunk {
        return Some(parse_chunked_body(request));
    }

    return Some(request.to_string());
}

pub fn parse_chunked_body(chunked_body: &str) -> String {
    let mut body = String::new();
    let mut remaining_body = chunked_body;

    while !remaining_body.is_empty() {
        if let Some(pos) = remaining_body.find("\r\n") {
            let chunk_size_line = &remaining_body[..pos];

            // Parse chunk size
            let chunk_size = match usize::from_str_radix(chunk_size_line.trim(), 16) {
                Ok(size) => size,
                Err(_) => {
                    eprintln!("Invalid chunk size format: {}", chunk_size_line);
                    break;
                }
            };

            if chunk_size == 0 {
                eprintln!("Received 0 chunk size, ending body.");
                break;
            }

            remaining_body = &remaining_body[pos + 2..];
            if remaining_body.len() < chunk_size + 2 {
                eprintln!("Not enough data for chunk size");
                break;
            }
            let chunk_data = &remaining_body[..chunk_size];

            eprintln!("Chunk data: {}", chunk_data);
            body.push_str(chunk_data);

            remaining_body = &remaining_body[chunk_size + 2..];
        } else {
            eprintln!("Failed to find chunk size delimiter");
            break;
        }
    }

    body
}
