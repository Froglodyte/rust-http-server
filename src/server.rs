use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::io::BufReader;
use crate::request::Request;
use crate::response::Response;
use crate::router::Router;
use crate::middleware::{Middleware, MiddlewareChain};

pub struct Server {
    router: Router,
    middlewares: Vec<Arc<dyn Middleware>>,
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}

impl Server {
    pub fn new() -> Self {
        Server {
            router: Router::new(),
            middlewares: Vec::new(),
        }
    }

    pub fn router(&mut self) -> &mut Router {
        &mut self.router
    }

    pub fn middleware<M>(&mut self, middleware: M)
    where
        M: Middleware,
    {
        self.middlewares.push(Arc::new(middleware));
    }

    pub async fn run(self, addr: &str) -> Result<(), std::io::Error> {
        let listener = TcpListener::bind(addr).await?;
        println!("Server running on http://{addr}");

        let state = Arc::new(self);
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::channel::<()>(1);

        loop {
            tokio::select! {
                accept_result = listener.accept() => {
                    match accept_result {
                        Ok((stream, client_addr)) => {
                            let state = Arc::clone(&state);
                            let shutdown_tx_clone = shutdown_tx.clone();
                            
                            tokio::spawn(async move {
                                let _guard = shutdown_tx_clone;
                                if let Err(e) = handle_connection(stream, state).await {
                                    eprintln!("Error handling connection from {client_addr}: {e}");
                                }
                            });
                        }
                        Err(e) => {
                            eprintln!("Error accepting connection: {e}");
                        }
                    }
                }
                _ = tokio::signal::ctrl_c() => {
                    println!("\nShutdown signal received. Gracefully shutting down...");
                    break;
                }
            }
        }

        // Drop the primary shutdown sender
        drop(shutdown_tx);

        // Wait for all clone senders in the spawned tasks to drop
        let _ = shutdown_rx.recv().await;
        println!("All connections drained. Server stopped.");

        Ok(())
    }
}

use tokio::io::AsyncWriteExt;
use tokio::time::timeout;
use std::time::Duration;
use crate::router::Handler;

async fn handle_connection(stream: tokio::net::TcpStream, state: Arc<Server>) -> Result<(), std::io::Error> {
    // Split the TcpStream into reader and writer parts
    let (reader, mut writer) = tokio::io::split(stream);
    let mut buf_reader = BufReader::new(reader);

    // HTTP Keep-Alive.
    loop {
        // Read and parse a Request (wrapped in a 5-second timeout)
        let parse_future = Request::parse(&mut buf_reader);
        let req_result = timeout(Duration::from_secs(5), parse_future).await;

        let req = match req_result {
            Ok(Ok(req)) => req,
            Ok(Err(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                // Client closed the connection
                break;
            }
            Ok(Err(e)) => {
                return Err(e);
            }
            Err(_) => {
                // Timeout elapsed
                break;
            }
        };

        // Determine keep_alive status from the request headers 
        let keep_alive = match req.header("Connection") {
            Some(value) => value.to_lowercase() != "close",
            None => true, // default to keep-alive in HTTP/1.1
        };

        // Match the request method and path to a route
        let matched = state.router.match_route(&req.method, &req.path);

        let mut res = match matched {
            Some((handler, params)) => {
                let mut req = req;
                req.params = params;

                let mut chain: Arc<dyn Handler> = handler.clone();
                for middleware in state.middlewares.iter().rev() {
                    chain = Arc::new(MiddlewareChain {
                        middleware: middleware.clone(),
                        next: chain.clone(),
                    });
                }
                chain.call(req).await
            }
            None => {
                Response::new(404, "Not Found").body("Not Found".into())
            }
        };

        // Set the Connection header
        if keep_alive {
            res.set_header("Connection", "keep-alive");
        } else {
            res.set_header("Connection", "close");
        }

        // Write the response bytes back to the client
        let bytes = res.to_bytes();
        writer.write_all(&bytes).await?;
        writer.flush().await?;

        if !keep_alive {
            break;
        }
    }

    Ok(())
}
