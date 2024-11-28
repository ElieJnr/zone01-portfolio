use std::collections::HashMap;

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
