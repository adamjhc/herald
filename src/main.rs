use std::io::{BufRead, BufReader, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let buf_reader = BufReader::new(&mut stream);
                let request = buf_reader.lines().next().unwrap().unwrap();
                let target = request.split_whitespace().nth(1).unwrap().to_string();

                if target == "/" {
                    let _ = stream.write("HTTP/1.1 200 OK\r\n\r\n".as_bytes());
                } else if target.starts_with("/echo/") {
                    let echo = target.chars().skip(6).collect::<String>();
                    let _ = stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}", echo.len(), echo).as_bytes());
                } else {
                    let _ = stream.write("HTTP/1.1 404 Not Found\r\n\r\n".as_bytes());
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
