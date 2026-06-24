use std::collections::HashMap;
use std::sync::Arc;
use std::future::Future;
use crate::request::{Request, Method};
use crate::response::Response;

use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait Handler: Send + Sync + 'static {
    fn call(&self, req: Request) -> BoxFuture<'static, Response>;
}

impl<F, Fut> Handler for F
where
    F: Fn(Request) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Response> + Send + 'static,
{
    fn call(&self, req: Request) -> BoxFuture<'static, Response> {
        Box::pin((self)(req))
    }
}

#[derive(Clone)]
struct Route {
    method: Method,
    _pattern: String,
    segments: Vec<String>,
    handler: Arc<dyn Handler>,
    has_wildcard: bool,
}

#[derive(Default, Clone)]
pub struct Router {
    routes: Vec<Route>,
}

impl Router {
    pub fn new() -> Self {
        Router { routes: Vec::new() }
    }

    pub fn add_route<H>(&mut self, method: Method, pattern: &str, handler: H)
    where
        H: Handler,
    {
        let segments: Vec<String> = pattern
            .split('/')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        let has_wildcard = segments.iter().any(|s| s.starts_with('*'));
        self.routes.push(Route {
            method,
            _pattern: pattern.to_string(),
            segments,
            handler: Arc::new(handler),
            has_wildcard,
        });
    }

    pub fn get<H>(&mut self, pattern: &str, handler: H)
    where
        H: Handler,
    {
        self.add_route(Method::GET, pattern, handler);
    }

    pub fn post<H>(&mut self, pattern: &str, handler: H)
    where
        H: Handler,
    {
        self.add_route(Method::POST, pattern, handler);
    }

    pub fn put<H>(&mut self, pattern: &str, handler: H)
    where
        H: Handler,
    {
        self.add_route(Method::PUT, pattern, handler);
    }

    pub fn delete<H>(&mut self, pattern: &str, handler: H)
    where
        H: Handler,
    {
        self.add_route(Method::DELETE, pattern, handler);
    }

    pub fn patch<H>(&mut self, pattern: &str, handler: H)
    where
        H: Handler,
    {
        self.add_route(Method::PATCH, pattern, handler);
    }

    pub fn options<H>(&mut self, pattern: &str, handler: H)
    where
        H: Handler,
    {
        self.add_route(Method::OPTIONS, pattern, handler);
    }

    pub fn match_route(&self, method: &Method, path: &str) -> Option<(Arc<dyn Handler>, HashMap<String, String>)> {
        let parts = path.split('/').filter(|s| !s.is_empty()).collect::<Vec<_>>();
        for route in &self.routes {
            if &route.method != method {
                continue;
            }

            if !route.has_wildcard && route.segments.len() != parts.len() {
                continue;
            }

            let mut params = None;
            let mut matched = true;
            let mut has_wildcard = false;
            let mut i = 0;
            while i < route.segments.len() {
                let route_segment = &route.segments[i];

                if let Some(param_name) = route_segment.strip_prefix('*') {
                    let value = parts[i..].join("/");
                    params.get_or_insert_with(HashMap::new)
                        .insert(param_name.to_string(), value);
                    has_wildcard = true;
                    i = route.segments.len();
                    break;
                }

                if i >= parts.len() {
                    matched = false;
                    break;
                }

                let request_segment = parts[i];

                if let Some(param_name) = route_segment.strip_prefix(':') {
                    params.get_or_insert_with(HashMap::new)
                        .insert(param_name.to_string(), request_segment.to_string());
                } else if route_segment != request_segment {
                    matched = false;
                    break;
                }
                i += 1;
            }

            if matched && i == route.segments.len() && (has_wildcard || parts.len() == i) {
                return Some((route.handler.clone(), params.unwrap_or_default()));
            }
        }

        None
    }
}
