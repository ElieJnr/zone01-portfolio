use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
};

pub fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024];

    stream.read(&mut buffer).unwrap();

    let get = b"GET / HTTP/1.1\r\n";

    let (path, status) = get_path(buffer, get);

    serve_page(path, status, stream);
}

fn get_path(buffer: [u8; 1024], get: &[u8; 16]) -> (String, String) {
    let (path, status) = if buffer.starts_with(get) {
        (String::from("public/index.html"), String::from("200 OK"))
    } else {
        (
            String::from("public/404.html"),
            String::from("404 NOT FOUND"),
        )
    };
    (path, status)
}

fn serve_page(path: String, status: String, mut stream: TcpStream) {
    let contents = fs::read_to_string(path).unwrap();
    let response = format!(
        "HTTP/1.1 {} \r\nContent-Length: {}\r\n\r\n{}",
        status,
        contents.len(),
        contents
    );
    stream.write(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
