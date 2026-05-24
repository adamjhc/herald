#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub enum HttpMethod {
    GET,
    POST,
}

impl HttpMethod {
    pub fn parse(input: &str) -> Result<HttpMethod, ()> {
        return match input {
            "GET" => Ok(HttpMethod::GET),
            "POST" => Ok(HttpMethod::POST),
            _ => Err(()),
        };
    }
}
