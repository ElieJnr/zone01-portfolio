mod config;
mod errors;
mod server;
mod utils;

use crate::config::config::load_config;
use server::HttpServer;

fn main() {
    let configs = load_config("config/server.toml");

    println!("{:?}", configs);

    for server in configs {
        let mut server = HttpServer::new(server);
        server.run();
    }
}
