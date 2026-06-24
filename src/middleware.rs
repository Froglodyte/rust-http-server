use std::future::Future;
use std::sync::Arc;
use crate::request::Request;
use crate::response::Response;
use crate::router::{Handler, BoxFuture};

pub trait Middleware: Send + Sync + 'static {
    fn handle(&self, req: Request, next: Next) -> BoxFuture<'static, Response>;
}

impl<F, Fut> Middleware for F
where
    F: Fn(Request, Next) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Response> + Send + 'static,
{
    fn handle(&self, req: Request, next: Next) -> BoxFuture<'static, Response> {
        Box::pin((self)(req, next))
    }
}

pub struct Next {
    pub(crate) handler: Arc<dyn Handler>,
}

impl Next {
    pub async fn run(self, req: Request) -> Response {
        self.handler.call(req).await
    }
}

pub struct MiddlewareChain {
    pub(crate) middleware: Arc<dyn Middleware>,
    pub(crate) next: Arc<dyn Handler>,
}

impl Handler for MiddlewareChain {
    fn call(&self, req: Request) -> BoxFuture<'static, Response> {
        let middleware = self.middleware.clone();
        let next = Next {
            handler: self.next.clone(),
        };
        middleware.handle(req, next)
    }
}

// Builtin middlewares

// Logs the req method, path, response status, and duration.
pub async fn logger_middleware(req: Request, next: Next) -> Response {
    let start = std::time::Instant::now();
    let method = req.method.clone();
    let path = req.path.clone();
    
    let res = next.run(req).await;
    
    println!(
        "[{}] {} {} -> {} OK ({}ms)",
        chrono_now_formatted(),
        method.as_str(),
        path,
        res.status_code,
        start.elapsed().as_millis()
    );
    res
}

// Helper for formatted time
fn chrono_now_formatted() -> String {
    // Standard system time
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => {
            let secs = d.as_secs();
            // A simple timestamp is chill for a basic logger
            format!("{secs}")
        }
        Err(_) => "0".to_string(),
    }
}

// Adds basic CORS headers.
pub async fn cors_middleware(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    res.set_header("Access-Control-Allow-Origin", "*");
    res.set_header("Access-Control-Allow-Methods", "GET, POST, PUT, DELETE, PATCH, OPTIONS");
    res.set_header("Access-Control-Allow-Headers", "Content-Type, Authorization");
    res
}
