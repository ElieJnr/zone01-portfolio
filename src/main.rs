mod config;
mod errors;
mod server;
mod utils;

use crate::config::config::load_config;
use server::HttpServer;

fn main() {
    let config = load_config("config/server.conf");

    let mut server = HttpServer::new(config);
    server.run();
}
