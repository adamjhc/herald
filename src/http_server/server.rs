use std::{
    collections::HashMap,
    fmt::Display,
    io::{Error, Read, Write},
    net::{TcpListener, TcpStream},
    str::Lines,
    sync::Arc,
    thread,
};

use flate2::{Compression, write::GzEncoder};

use super::HttpMethod;
use super::Port;

pub enum HttpContentType {
    TextPlain,
    ApplicationOctetStream,
}

impl Display for HttpContentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpContentType::TextPlain => write!(f, "text/plain"),
            HttpContentType::ApplicationOctetStream => write!(f, "application/octet-stream"),
        }
    }
}

pub struct HttpContent {
    pub content: String,
    pub content_type: HttpContentType,
}

pub enum HttpResponse {
    Ok { content: Option<HttpContent> },
    Created,
    NotFound,
}

impl Display for HttpResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpResponse::Ok { content: _content } => write!(f, "200 OK"),
            HttpResponse::Created => write!(f, "201 Created"),
            HttpResponse::NotFound => write!(f, "404 Not Found"),
        }
    }
}

pub type RouteMap = HashMap<(HttpMethod, &'static str), RouteHandler>;

pub type RouteHandler = fn(&HashMap<String, String>, &str, &mut Lines) -> HttpResponse;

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

    loop {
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

        let response = if let Some(handler_function) =
            route_map.get(&(method, target)).or_else(|| {
                let Some(parts) = target.rsplit_once('/') else {
                    return None;
                };

                route_map.get(&(method, parts.0))
            }) {
            handler_function(&headers, target, &mut request)
        } else {
            HttpResponse::NotFound
        };

        let _ = stream.write(build_response(response, &headers).as_bytes());

        if let Some(connection) = headers.get("connection")
            && connection.contains("close")
        {
            break;
        }
    }
}

const DOUBLE_NEW_LINE: &'static str = "\r\n\r\n";
const NEW_LINE: &'static str = "\r\n";

fn build_response(response: HttpResponse, headers: &HashMap<String, String>) -> String {
    let mut out = format!("HTTP/1.1 {response}");

    if let Some(connection) = headers.get("connection")
        && connection == "close"
    {
        out.push_str(NEW_LINE);
        out.push_str("Connection: close");
    }

    match response {
        HttpResponse::Ok {
            content: Some(content),
        } => {
            out.push_str(NEW_LINE);
            out.push_str(&format!("Content-Type: {}", content.content_type));
            out.push_str(NEW_LINE);

            if let Some(header) = headers.get("accept-encoding")
                && header.contains("gzip")
            {
                // compress
                let compressed_content = gzip(&content.content.as_bytes());

                out.push_str(&format!("Content-Length: {}", compressed_content.len()));
                out.push_str(NEW_LINE);
                out.push_str("Content-Encoding: gzip");
                out.push_str(DOUBLE_NEW_LINE);
                unsafe {
                    out.push_str(&String::from_utf8_unchecked(compressed_content));
                }
            } else {
                out.push_str(&format!("Content-Length: {}", content.content.len()));
                out.push_str(DOUBLE_NEW_LINE);
                out.push_str(&content.content);
            }
        }
        _ => out.push_str(DOUBLE_NEW_LINE),
    }

    out
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}
