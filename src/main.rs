mod config;
mod errors;
mod server;
mod utils;

use std::thread::spawn;

use crate::config::config::load_config;
use server::HttpServer;

fn main() {
    let configs = load_config("config/server.toml");

    println!("{:?}", configs);

    for server in configs {
        spawn(move || {
            let mut server = HttpServer::new(server);
            server.run();
        });
    }

    loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}
