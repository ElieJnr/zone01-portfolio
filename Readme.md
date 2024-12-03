# Rust HTTP Server with CGI

## Project Overview

This project is an implementation of an HTTP server in Rust with a focus on performance, reliability, and compatibility with the HTTP/1.1 protocol. The server includes support for CGI (Common Gateway Interface) for executing dynamic scripts based on file extensions. The project adheres to strict requirements, ensuring robustness, resource efficiency, and compatibility with modern web standards.

---

## Features

### Server Core
- **Multi-Port Listening**: Supports multiple servers on different ports.
- **Single-Process, Single-Thread Architecture**: Ensures minimal resource overhead.
- **Non-Blocking I/O**: All read and write operations pass through `epoll` or equivalent.
- **Timeout Handling**: Ensures all requests timeout gracefully if they take too long.
- **HTTP Methods**: Supports `GET`, `POST`, and `DELETE`.
- **Error Pages**: Custom error pages for codes [400, 403, 404, 405, 413, 500].
- **Session and Cookie Management**: Handles client sessions effectively.
- **File Uploads**: Accepts and processes file uploads from clients.
- **Chunked and Unchunked Requests**: Handles both data transfer modes.

### CGI Integration
- Executes a CGI script based on file extensions (e.g., `.php`, `.py`).
- Spawns a new process to handle the script.
- Properly manages `PATH_INFO` and relative paths for accurate execution.

### Configuration File
Supports the following configurations:
- Host and ports for each server.
- Custom error pages and client body size limits.
- Route settings, including:
  - Accepted HTTP methods.
  - HTTP redirections.
  - File/directory mapping for routes.
  - Directory listing toggle.
  - CGI execution based on file extensions.

---

## Requirements

### Mandatory
- **Robustness**: Server must never crash and remain available under stress (99.5% uptime).
- **Memory Safety**: No memory leaks allowed.
- **HTTP Compatibility**: Fully adheres to HTTP/1.1 standards.

### Technical Constraints
- Written in **Rust**.
- Only uses the `libc` crate for system-level calls like `epoll`.
- No use of `nix`, `tokio`, or similar libraries.
- Minimal and controlled use of `unsafe`.

---

## Testing

### Stress Testing
- Use `siege` for benchmarking and stress testing the server:  
  ```bash
  siege -b [IP]:[PORT]
