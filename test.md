# Program Summary

The **sakira** repository contains a minimal, framework‑free HTTP server written in Rust, built on top of **Tokio** for asynchronous networking.

## Key components
- **Configuration** – Reads `HOST` and `PORT` from environment variables (via `dotenv`) and configures a logger (`env_logger`).
- **Server** – Binds a `TcpListener` to the configured address and listens for incoming connections. Each connection is handled in a separate Tokio task.
- **Request parsing** – Raw bytes from the TCP stream are read into a string. The request is split into header and body parts, parsed into a `RequestHeader` (method, path, headers) and a `Request` struct. Error handling is performed via `thiserror`.
- **Incomplete response logic** – The current implementation stops after constructing the `Request`; no HTTP response is sent back. The focus is educational, to show how to parse and handle raw HTTP requests without relying on high‑level frameworks.

## Dependencies
- `dotenv` – Load environment variables.
- `env_logger` & `log` – Simple logging configuration.
- `serde` & `serde_json` – (available, but unused in current code).
- `thiserror` – Error types for request parsing.
- `tokio` – Async runtime and networking primitives.

> Note: Some modules such as `file_server.rs` are incomplete and not yet integrated into the server logic.
