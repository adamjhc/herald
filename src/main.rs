#[allow(unused_imports)]
use std::net::TcpListener;
use std::{
    collections::HashMap,
    env::args,
    io::{BufRead, BufReader, Read, Write},
    thread,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        thread::spawn(move || match stream {
            Ok(mut stream) => {
                let buf_reader = BufReader::new(&mut stream);
                let mut request = buf_reader.lines();
                let target = request
                    .next()
                    .unwrap()
                    .unwrap()
                    .split_whitespace()
                    .nth(1)
                    .unwrap()
                    .to_string();

                let mut headers = HashMap::new();
                loop {
                    let header = request.next().unwrap().unwrap();
                    if header.is_empty() {
                        break;
                    }

                    let parts = header.split(":").collect::<Vec<&str>>();
                    headers.insert(
                        parts[0].to_lowercase().to_string(),
                        parts[1].trim().to_string(),
                    );
                }
                println!("target: {}, headers: {:?}", target, headers);

                if target == "/" {
                    let _ = stream.write("HTTP/1.1 200 OK\r\n\r\n".as_bytes());
                } else if target.starts_with("/echo") {
                    let echo = target.chars().skip(6).collect::<String>();
                    let _ = stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}", echo.len(), echo).as_bytes());
                } else if target.starts_with("/user-agent") {
                    let user_agent = headers.get("user-agent").unwrap();
                    let _ = stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}", user_agent.len(), user_agent).as_bytes());
                } else if target.starts_with("/files") {
                    let args = args().collect::<Vec<String>>();
                    let directory = &args[2];
                    let file_name = target.chars().skip(7).collect::<String>();
                    let file_path = format!("{}/{}", directory, file_name);
                    println!("file_path: {}", file_path);
                    let file = std::fs::File::open(file_path);
                    if let Ok(mut file) = file {
                        let mut contents = Vec::new();
                        file.read_to_end(&mut contents).unwrap();
                        let _ = stream.write(format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n", contents.len()).as_bytes());
                        let _ = stream.write(&contents);
                    } else {
                        let _ = stream.write("HTTP/1.1 404 Not Found\r\n\r\n".as_bytes());
                    }
                } else {
                    let _ = stream.write("HTTP/1.1 404 Not Found\r\n\r\n".as_bytes());
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        });
    }
}
