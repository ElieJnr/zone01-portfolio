use config::config::{load_config, Data};
use server::epoll::run_servers;

mod config;
mod errors;
mod server;
mod utils;

fn main() {
    let configs = load_config("config/server.toml");

    if let Err(e) = run_servers(&Data::new(configs)) {
        eprintln!("lungwa kuna: {}", e);
    }
}
