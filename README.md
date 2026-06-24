# Feather HTTP Server

A lightweight, high-performance asynchronous HTTP/1.1 server built from scratch in Rust using the `tokio` runtime. This project was developed as a learning method to implement core web server features, including HTTP parsing, routing, middleware processing, and connection concurrency.

## Features

- **Asynchronous I/O**: Designed around Tokio's multi-threaded runtime, handling keep-alive connections concurrently without blocking the main worker threads.
- **Dynamic Routing**: Pattern-matching router supporting static paths, path parameters (e.g., `/hello/:name`), and wildcards (e.g., `/static/*filepath`).
- **Layered Middleware Chain**: Middleware execution pipeline (CORS, Logger) executing boxed future chains sequentially in registration order.
- **High-Performance Optimizations**:
  - **Fail-fast Routing**: Pre-calculates wildcard flags to skip segment checking for mismatched paths via cheap integer comparisons.
  - **Lazy Allocation**: Defers parameter mapping (`HashMap`) allocations until dynamic variables are matched.
  - **Zero Intermediate Allocations**: Serializes responses using direct buffer writing (`std::io::Write`) over pre-estimated capacities.
  - **URL decoding fast-paths**: Bypasses memory allocations for percent-decoding if no encoded characters are present.

## Benchmarks

The server was benchmarked on localhost using `wrk` targeting the lightweight `/status` JSON endpoint.

### Benchmark Setup
```bash
# Run the server with full release optimizations
cargo run --release

# Run wrk benchmark from another terminal
wrk -t12 -c400 -d10s http://127.0.0.1:8080/status
```

### Benchmark Results
```text
Running 10s test @ http://127.0.0.1:8080/status
  12 threads and 400 connections
  Thread Stats   Avg      Stdev     Max   +/- Stdev
    Latency     3.67ms    4.55ms 211.36ms   94.93%
    Req/Sec    10.01k     2.21k   27.91k    85.80%
  1,198,887 requests in 10.09s, 379.59MB read
Requests/sec: 118,792.88
Transfer/sec:     37.61MB
Non-2xx or 3xx responses: 0
```
- **Throughput**: **118,792.88 requests/second**
- **Average Latency**: **3.67ms**
- **Success Rate**: **100%** (0 failed requests)

## Getting Started

### Prerequisites
Make sure you have Rust and Cargo installed.

### Run the Server
```bash
cargo run
```
The server will start running on `http://127.0.0.1:8080`.

### Test Endpoints
- **Home HTML page**: `curl http://127.0.0.1:8080/`
- **JSON Status**: `curl http://127.0.0.1:8080/status`
- **Dynamic Parameter**: `curl http://127.0.0.1:8080/hello/Rust`
- **Wildcard Static File**: `curl http://127.0.0.1:8080/static/hello.html`

### Run Tests
```bash
cargo test
```
