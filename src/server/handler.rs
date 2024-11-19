use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
};

pub fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&mut stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();
    let (path, status_line) = get_request(request_line);
    serve_page(path, status_line, stream);
}

fn get_request(request_line: String) -> (String, String) {
    let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "public/index.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "public/404.html")
    };
    (filename.to_string(), status_line.to_string())
}

fn serve_page(path: String, status_line: String, mut stream: TcpStream) {
    let contents = fs::read_to_string(path).unwrap();
    let length = contents.len();
    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
