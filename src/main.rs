use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("accepted new connection");
                let mut buffer = String::new();
                stream.read_to_string(& mut buffer).unwrap();
                let mut lines = buffer.split("\r\n");
                
                let request_line = lines.next().unwrap();
                let mut request = request_line.split_whitespace();
                let method = request.next().unwrap();
                let path = request.next().unwrap();
                dbg!("here");
                let response = if path == "/" { "HTTP/1.1 200 OK\r\n\r\n" } else { "HTTP/1.1 404 Not Found\r\n\r\n" };
                stream.write_all(response.as_bytes()).unwrap();
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
