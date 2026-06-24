use http_server::{Server, Request, Response};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Deserialize, Serialize, Debug)]
struct User {
    id: u32,
    username: String,
    role: String,
}

#[derive(Serialize)]
struct StatusResponse {
    status: String,
    framework: String,
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let mut server = Server::new();

    // Register global middlewares
    server.middleware(http_server::middleware::logger_middleware);
    server.middleware(http_server::middleware::cors_middleware);

    let router = server.router();

    // GET / - Serve an HTML file
    router.get("/", |_req: Request| async move {
        match Response::file("hello.html").await {
            Ok(res) => res,
            Err(_) => Response::new(500, "Internal Server Error").body("Failed to read hello.html".into()),
        }
    });

    // GET /sleep - Test async non-blocking execution
    router.get("/sleep", |_req: Request| async move {
        tokio::time::sleep(Duration::from_secs(3)).await;
        Response::html("<h1>Yawn...</h1><p>I was sleeping for 3 seconds, but did not block other requests!</p>")
    });

    // GET /hello/:name - Path Parameter Extraction
    router.get("/hello/:name", |req: Request| async move {
        let name = req.param("name").unwrap_or("World");
        let greeting = format!("<h1>Hello, {name}!</h1><p>Welcome to our custom async web framework.</p>");
        Response::html(greeting)
    });

    // POST /users - JSON parsing and serialization
    router.post("/users", |req: Request| async move {
        match req.json::<User>() {
            Ok(user) => {
                println!("Received user: {user:?}");
                match Response::json(&user) {
                    Ok(res) => res,
                    Err(_) => Response::new(500, "Internal Server Error").body("JSON serialization failed".into()),
                }
            }
            Err(e) => {
                Response::new(400, "Bad Request").body(format!("Invalid JSON: {e}").into())
            }
        }
    });

    // GET /status - Return JSON status
    router.get("/status", |_req: Request| async move {
        let status = StatusResponse {
            status: "healthy".to_string(),
            framework: "Feather Async/HTTP".to_string(),
        };
        match Response::json(&status) {
            Ok(res) => res,
            Err(_) => Response::new(500, "Internal Server Error").body("JSON error".into()),
        }
    });

    // GET /static/*filepath - Wildcard static file server (e.g. /static/hello.html)
    router.get("/static/*filepath", |req: Request| async move {
        let filepath = req.param("filepath").unwrap_or("");
        
        // Prevent directory traversal attacks
        if filepath.contains("..") || filepath.starts_with('/') {
            return Response::new(403, "Forbidden").body("Directory traversal forbidden".into());
        }
        
        match Response::file(filepath).await {
            Ok(res) => res,
            Err(_) => Response::new(404, "Not Found").body(format!("File '{filepath}' not found").into()),
        }
    });

    server.run("127.0.0.1:8080").await?;

    Ok(())
}