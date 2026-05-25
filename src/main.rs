mod http_server;

use std::{
    collections::HashMap,
    env::args,
    fs,
    io::{Read, Write},
    str::Lines,
};

use crate::http_server::{
    HttpContent, HttpContentType, HttpMethod, HttpResponse, HttpServer, Port,
};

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
    _headers: &HashMap<String, String>,
    _target: &str,
    _request: &mut Lines,
) -> HttpResponse {
    HttpResponse::Ok { content: None }
}

fn handle_echo(
    _headers: &HashMap<String, String>,
    target: &str,
    _request: &mut Lines,
) -> HttpResponse {
    let echo = target.chars().skip(6).collect::<String>();
    HttpResponse::Ok {
        content: Some(HttpContent {
            content: echo,
            content_type: HttpContentType::TextPlain,
        }),
    }
}

fn handle_user_agent(
    headers: &HashMap<String, String>,
    _target: &str,
    _request: &mut Lines,
) -> HttpResponse {
    let user_agent = headers.get("user-agent").unwrap();
    HttpResponse::Ok {
        content: Some(HttpContent {
            content: user_agent.clone(),
            content_type: HttpContentType::TextPlain,
        }),
    }
}

fn handle_files_get(
    _headers: &HashMap<String, String>,
    target: &str,
    _request: &mut Lines,
) -> HttpResponse {
    let args = args().collect::<Vec<String>>();
    let directory = &args[2];
    let file_name = target.chars().skip(7).collect::<String>();
    let file_path = format!("{}/{}", directory, file_name);
    println!("file_path: {}", file_path);

    let file = std::fs::File::open(file_path);
    if let Ok(mut file) = file {
        let mut contents = Vec::new();
        file.read_to_end(&mut contents).unwrap();
        HttpResponse::Ok {
            content: Some(HttpContent {
                content: String::from_utf8_lossy(&contents).into_owned(),
                content_type: HttpContentType::ApplicationOctetStream,
            }),
        }
    } else {
        HttpResponse::NotFound
    }
}

fn handle_files_post(
    _headers: &HashMap<String, String>,
    target: &str,
    request: &mut Lines,
) -> HttpResponse {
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
    HttpResponse::Created
}
