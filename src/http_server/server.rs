use std::{
    collections::HashMap,
    io::{Error, Read, Write},
    net::{TcpListener, TcpStream},
    str::Lines,
    sync::Arc,
    thread,
};

use super::HttpMethod;
use super::Port;

pub type RouteMap = HashMap<(HttpMethod, &'static str), RouteHandler>;

pub type RouteHandler = fn(&mut TcpStream, &HashMap<String, String>, &str, &mut Lines);

pub struct HttpServer {
    route_map: RouteMap,
}

impl HttpServer {
    pub fn new() -> Self {
        Self {
            route_map: HashMap::new(),
        }
    }

    pub fn route(mut self, method: HttpMethod, path: &'static str, handler: RouteHandler) -> Self {
        if self.route_map.contains_key(&(method, path)) {
            panic!(
                "The route {:?} {} has been subscribed to multiple times",
                method, path
            )
        }
        self.route_map.insert((method, path), handler);
        self
    }

    pub fn start(self, port: Port) {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", port.get())).unwrap();
        let route_map = Arc::new(self.route_map);

        for stream in listener.incoming() {
            let route_map = Arc::clone(&route_map);
            thread::spawn(move || handle_connection(&route_map, stream));
        }
    }
}

fn handle_connection(route_map: &RouteMap, stream: Result<TcpStream, Error>) {
    let Ok(mut stream) = stream else {
        println!("error: {}", stream.unwrap_err());
        return;
    };

    let mut buffer = [0; 1024];
    let _ = stream.read(&mut buffer);
    let request = String::from_utf8_lossy(&buffer);
    println!("request: {}", request);
    let mut request = request.lines();

    // request
    let request_line = request.next().unwrap();
    let mut request_parts = request_line.split_whitespace();
    let raw_method = request_parts.next().unwrap();
    let Ok(method) = HttpMethod::parse(raw_method) else {
        let _ = stream.write("HTTP/1.1 405 Method Not Allowed\r\n\r\n".as_bytes());
        println!("Method not recognised {}", raw_method);
        return;
    };

    let target = request_parts.next().unwrap();
    let _version = request_parts.next().unwrap();

    // headers
    let mut headers = HashMap::new();
    loop {
        let header = request.next().unwrap();
        if header.is_empty() {
            break;
        }

        let parts = header.split(":").collect::<Vec<&str>>();
        headers.insert(
            parts[0].to_lowercase().to_string(),
            parts[1].trim().to_string(),
        );
    }

    println!(
        "method: {:?}, target: {}, headers: {:?}",
        method, target, headers
    );

    let Some(handler_function) = route_map.get(&(method, target)) else {
        let _ = stream.write("HTTP/1.1 404 Not Found\r\n\r\n".as_bytes());
        return;
    };

    handler_function(&mut stream, &headers, target, &mut request);
}
