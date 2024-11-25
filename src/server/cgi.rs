use std::collections::HashMap;
use std::process::{Command, Stdio};

pub fn run_cgi_script(script_path: &str) -> String {
    // Prepare environment variables for CGI
    let mut env_vars = HashMap::new();
    env_vars.insert("PATH_INFO", script_path.to_string());
    env_vars.insert("CONTENT_TYPE", "text/html".to_string()); // Adjust based on request
    env_vars.insert("CONTENT_LENGTH", "0".to_string());

    let mut command = Command::new("python3");
    command.arg(script_path);

    for (key, value) in env_vars {
        command.env(key, value);
    }

    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|child| {
            let output = child.wait_with_output()?;
            Ok(output)
        });

    match output {
        Ok(output) => {
            if output.status.success() {
                let response_body = String::from_utf8_lossy(&output.stdout);
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\n\r\n{}",
                    response_body.len(),
                    response_body
                )
            } else {
                let error_message = String::from_utf8_lossy(&output.stderr);
                eprintln!("CGI Script Error: {}", error_message);
                "HTTP/1.1 500 Internal Server Error\r\n\r\nInternal Server Error".to_string()
            }
        }
        Err(e) => {
            eprintln!("Failed to execute CGI script: {}", e);
            "HTTP/1.1 500 Internal Server Error\r\n\r\nInternal Server Error".to_string()
        }
    }
}
