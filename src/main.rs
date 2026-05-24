mod http_server;

use std::{
    collections::HashMap,
    env::args,
    fs,
    io::{Read, Write},
    net::TcpStream,
    str::Lines,
};

use crate::http_server::{HttpMethod, HttpServer, Port};

fn main() {
    HttpServer::new()
        .route(HttpMethod::GET, "/", handle_root)
        .route(HttpMethod::GET, "/echo", handle_echo)
        .route(HttpMethod::GET, "/user-agent", handle_user_agent)
        .route(HttpMethod::GET, "/files", handle_files_get)
        .route(HttpMethod::POST, "/files", handle_files_post)
        .start(Port::new(4221));
}

fn handle_root(
    stream: &mut TcpStream,
    _headers: &HashMap<String, String>,
    _target: &str,
    _request: &mut Lines,
) {
    let _ = stream.write("HTTP/1.1 200 OK\r\n\r\n".as_bytes());
}

fn handle_echo(
    stream: &mut TcpStream,
    _headers: &HashMap<String, String>,
    target: &str,
    _request: &mut Lines,
) {
    let echo = target.chars().skip(6).collect::<String>();
    let _ = stream.write(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            echo.len(),
            echo
        )
        .as_bytes(),
    );
}

fn handle_user_agent(
    stream: &mut TcpStream,
    headers: &HashMap<String, String>,
    _target: &str,
    _request: &mut Lines,
) {
    let user_agent = headers.get("user-agent").unwrap();
    let _ = stream.write(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            user_agent.len(),
            user_agent
        )
        .as_bytes(),
    );
}

fn handle_files_get(
    stream: &mut TcpStream,
    _headers: &HashMap<String, String>,
    target: &str,
    _request: &mut Lines,
) {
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
}

fn handle_files_post(
    stream: &mut TcpStream,
    _headers: &HashMap<String, String>,
    target: &str,
    request: &mut Lines,
) {
    let args = args().collect::<Vec<String>>();
    let directory = &args[2];
    let file_name = target.chars().skip(7).collect::<String>();
    let file_path = format!("{}/{}", directory, file_name);
    println!("file_path: {}", file_path);

    println!("before body");
    let body = request.next().unwrap();
    println!("body: {}", body);
    let mut file = fs::File::create(file_path).unwrap();
    file.write_all(body.trim_end_matches('\0').as_bytes())
        .unwrap();
    let _ = stream.write("HTTP/1.1 201 Created\r\n\r\n".as_bytes());
}
