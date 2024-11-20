pub mod cgi;
pub mod handler;
pub mod http;
pub mod epoll;
// use crate::config::config::ServerConfig;
// use handler::handle_connection;
// use std::{net::TcpListener, thread::spawn};
// #[derive()]
// pub struct HttpServer {
//     config: ServerConfig,
// }
// impl HttpServer {
//     pub fn new(config: ServerConfig) -> Self {
//         HttpServer { config }
//     }
//     pub fn run(&mut self) {
//         let adresses: Vec<String> = self.config.get_adresses();
//         for adresse in adresses {
//             let server = self.config.clone();
//             spawn(move || {
//                 let listener = TcpListener::bind(&adresse).expect("adresse invalide");
//                 println!("Starting server on {}", adresse);
//                 for stream in listener.incoming() {
//                     let stream = stream.unwrap();
//                     handle_connection(stream, server.clone());
//                 }
//             });
//         }
//         loop {
//             std::thread::sleep(std::time::Duration::from_secs(60));
//         }
//     }
// }
