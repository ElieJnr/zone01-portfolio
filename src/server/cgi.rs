use std::process::Command;

pub fn run_cgi_script(script_path: &str, files: Vec<String>, folders: Vec<String>) -> String {
    // Combine files and folders into arguments
    let file_args = files.join(",");
    let folder_args = folders.join(",");
    

    match Command::new("python3")
        .arg(script_path)
        .arg(file_args)
        .arg(folder_args)
        .output()
    {
        Ok(output) => format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",
            output.stdout.len(),
            String::from_utf8_lossy(&output.stdout)
        ),
        Err(_) => {
            "HTTP/1.1 500 INTERNAL SERVER ERROR\r\n\r\nFailed to execute CGI script".to_string()
        }
    }
}

