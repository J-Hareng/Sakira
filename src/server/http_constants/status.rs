#[derive(Debug, Clone, Copy)]
pub struct HttpStatus {
    pub code: u16,
    pub reason: &'static str,
    pub raw: &'static [u8],
}

impl HttpStatus {
    const fn new(code: u16, reason: &'static str, raw: &'static [u8]) -> Self {
        HttpStatus { code, reason, raw }
    }
}

// Pre-computed headers as static byte arrays
pub const STATUS_OK: HttpStatus = HttpStatus::new(200, "OK", b"HTTP/1.1 200 OK\r\n");

pub const STATUS_BAD_REQUEST: HttpStatus =
    HttpStatus::new(400, "Bad Request", b"HTTP/1.1 400 Bad Request\r\n");

pub const STATUS_NOT_FOUND: HttpStatus =
    HttpStatus::new(404, "Not Found", b"HTTP/1.1 404 Not Found\r\n");

pub const STATUS_METHOD_NOT_ALLOWED: HttpStatus = HttpStatus::new(
    405,
    "Method Not Allowed",
    b"HTTP/1.1 405 Method Not Allowed\r\n",
);

pub const STATUS_INTERNAL_SERVER_ERROR: HttpStatus = HttpStatus::new(
    500,
    "Internal Server Error",
    b"HTTP/1.1 500 Internal Server Error\r\n",
);

pub const STATUS_SERVICE_UNAVAILABLE: HttpStatus = HttpStatus::new(
    503,
    "Service Unavailable",
    b"HTTP/1.1 503 Service Unavailable\r\n",
);
