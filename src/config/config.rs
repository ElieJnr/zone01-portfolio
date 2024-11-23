use serde_derive::Deserialize;
use std::fs;
use toml;

use crate::errors::ErrPath;

#[derive(Deserialize, Debug)]
pub struct Data {
    pub config: Vec<ServerConfig>,
}

impl Data { 
    pub fn new(config: Vec<ServerConfig>) -> Data {
        Data { config }
    }

    pub fn get_path(&self, ip: String) -> Option<ServerConfig> {
        let server: Vec<&str> = ip.split(":").collect();
        let host = server[0].to_string();

        for server in &self.config {
            if server.host == host {
                return Some(server.clone());
            }
        }
        None
    }
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: Vec<u16>,
    pub name: String,
    pub path: Vec<Path>,
    pub err_path: ErrPath,
}

// impl ServerConfig {
//     pub fn get_adresses(&self) -> Vec<String> {
//         let mut adresses = vec![];
//         for port in &self.port {
//             adresses.push(format!("{}:{}", self.host, port));
//         }
//         adresses
//     }
// }

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct Path {
    pub path: String,
    pub methods: Vec<String>,
    pub file: Vec<String>,
    pub folder: Vec<String>,
    pub default : String,
    pub listing : bool
}

pub fn load_config(file_path: &str) -> Vec<ServerConfig> {
    let content = fs::read_to_string(file_path).expect("Unable to read config file");

    let data: Data = toml::from_str(&content).expect("Could not read data");

    data.config
}
