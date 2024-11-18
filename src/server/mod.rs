pub mod http;
pub mod handler;
pub mod cgi;

use crate::config::config::ServerConfig;

pub struct HttpServer {
    config: ServerConfig,
}

impl HttpServer {
    pub fn new(config: ServerConfig) -> Self {
        HttpServer { config }
    }

    pub fn run(&mut self) {
        println!("Starting server on {}:{}", self.config.host, self.config.port);
        // Logique du serveur à ajouter
    }
}
