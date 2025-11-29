use std::fs;
use std::path::Path;
use tiny_http::{Response, Server};

fn main() {
    let server = Server::http("127.0.0.1:8000").unwrap();
    println!("Server running at http://127.0.0.1:8000");

    for request in server.incoming_requests() {
        let url = request.url();

        // Map URL to file path in web/ directory
        let path = if url == "/" {
            "web/index.html".to_string()
        } else if url.starts_with("/pkg/") { // To load wasm files
            format!(".{}", url)
        } else {
            format!("web{}", url) // Prepend web/ to all paths
        };

        // Read file
        match fs::read(&path) {
            Ok(content) => {
                let content_type = get_content_type(&path);
                let response = Response::from_data(content).with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes())
                        .unwrap(),
                );
                request.respond(response).ok();
            }
            Err(_) => {
                let response = Response::from_string("404 Not Found").with_status_code(404);
                request.respond(response).ok();
            }
        }
    }
}

fn get_content_type(path: &str) -> &'static str {
    let extension = Path::new(path)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    match extension {
        "html" => "text/html",
        "css" => "text/css",
        "js" => "application/javascript",
        _ => "text/plain",
    }
}
