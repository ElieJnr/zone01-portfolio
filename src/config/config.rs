use serde_derive::Deserialize;
use std::fs;
use toml;

#[derive(Deserialize, Debug)]
struct Data {
    config: Vec<ServerConfig>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: Vec<u16>,
    pub name: String,
    pub path: Vec<Path>,
    pub err_path: ErrPath,
}

impl ServerConfig {
    pub fn get_adresses(&self) -> Vec<String> {
        let mut adresses = vec![];
        for port in &self.port {
            adresses.push(format!("{}:{}", self.host, port));
        }
        adresses
    }
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct Path {
    pub path: String,
    pub methods: Vec<String>,
    pub file: String,
}

pub fn load_config(file_path: &str) -> Vec<ServerConfig> {
    let content = fs::read_to_string(file_path).expect("Unable to read config file");

    let data: Data = toml::from_str(&content).expect("Could not read data");

    data.config
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct ErrPath {
    pub not_found: String,
    pub bad_request: String,
    pub forbidden: String,
    pub not_allowed: String,
    pub too_large: String,
    pub internal_server_error: String,
}
