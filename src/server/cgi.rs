use crate::utils::helpers::parse_chunked_body;
use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};

pub fn run_cgi_script(script_path: &str, env_vars: HashMap<String, String>, body: &str) -> String {
    let mut command = Command::new("python3");
    command.arg(script_path);

    for (key, value) in env_vars {
        command.env(key, value);
    }

    let output = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            let full_body = if body.contains("chunked") {
                eprintln!("Body is chunked. Parsing body...");
                let parsed_body = parse_chunked_body(body);
                eprintln!("Parsed body: {}", parsed_body);
                parsed_body
            } else {
                body.to_string()
            };

            if let Some(stdin) = child.stdin.as_mut() {
                stdin.write_all(full_body.as_bytes())?;
            }
            child.wait_with_output()
        });

    match output {
        Ok(output) => {
            if output.status.success() {
                let cgi_output = String::from_utf8_lossy(&output.stdout);
                let lines = cgi_output.split("\n");

                let mut headers = String::new();
                let mut body = String::new();
                let mut in_body = false;

                for line in lines {
                    if line.trim().is_empty() {
                        in_body = true;
                        continue;
                    }
                    if in_body {
                        body.push_str(line);
                        body.push('\n');
                    } else {
                        headers.push_str(line);
                        headers.push('\r');
                        headers.push('\n');
                    }
                }

                if !headers.contains("Status:") {
                    headers = format!("HTTP/1.1 200 OK\r\n{}", headers);
                }

                format!("{headers}\r\n{body}")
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
