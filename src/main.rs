use std::{
    fs,
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

use http_server::ThreadPool;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6160").unwrap();
    println!("listening on 127.0.0.1:6160");
    let pool = ThreadPool::new(4);

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        pool.execute(|| {handle_connection(stream);});
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next();
    
    let request_line = match request_line {
        Some(Ok(line)) => line,
        _ => return
    };

    let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "hello.html")
    } else if request_line == "GET /sleep HTTP/1.1" {
        thread::sleep(Duration::from_secs(3));
        ("HTTP/1.1 200 OK", "hello.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "404.html")
    };

    let contents = match fs::read_to_string(filename) {
        Ok(c) => c,
        Err(_) => {
            if filename == "404.html" {
                 String::from("<!DOCTYPE html><html><body><h1>404 Not Found</h1></body></html>")
            } else {
                 String::from("<!DOCTYPE html><html><body><h1>Internal Server Error</h1></body></html>")
            }
        }
    };

    let length = contents.len();
    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes()).unwrap();
}
