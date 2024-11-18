use std::fs;

pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

pub fn load_config(file_path: &str) -> ServerConfig {
    // Lecture simple du fichier de configuration (à améliorer)
    let content = fs::read_to_string(file_path).expect("Unable to read config file");

    println!("content: {}", content);
    ServerConfig {
        host: "127.0.0.1".to_string(),
        port: 8080,
    }
}
