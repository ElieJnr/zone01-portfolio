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
            if server.host == Some(host.clone()) {
                return Some(server.clone());
            }
        }
        None
    }
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: Option<String>,
    pub port: Option<Vec<u16>>,
    pub name: Option<String>,
    pub max_body_size: Option<usize>,
    pub path: Option<Vec<Path>>,
    pub err_path: Option<ErrPath>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct Path {
    pub path: Option<String>,
    pub methods: Option<Vec<String>>,
    pub root_directory: Option<String>,
    pub default: Option<String>,
    pub redirection: Option<String>,
    pub listing: Option<bool>,
}

impl Path {
    pub fn is_complete(&self) -> bool {
        self.path.is_some()
            && self.methods.is_some()
            && self.root_directory.is_some()
            && self.default.is_some()
            && self.redirection.is_some()
            && self.listing.is_some()
    }
}

impl ServerConfig {
    pub fn is_valid(&self) -> bool {
        self.host.is_some()
            && self.port.is_some()
            && self.name.is_some()
            && self.max_body_size.is_some()
            && self
                .path
                .as_ref()
                .map_or(false, |paths| paths.iter().all(|path| path.is_complete()))
            && self.err_path.is_some()
    }
}

pub fn filter_valid_configs(configs: Vec<ServerConfig>) -> Vec<ServerConfig> {
    configs
        .into_iter()
        .filter(|config| config.is_valid())
        .collect()
}

pub fn load_config(file_path: &str) -> Vec<ServerConfig> {
    let content = fs::read_to_string(file_path).expect("Unable to read config file");

    let data: Data = toml::from_str(&content).expect("Could not read data");

    filter_valid_configs(data.config)
}
