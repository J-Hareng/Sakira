use std::io::SeekFrom::Start;

use thiserror::Error;

use crate::server::http_constants::status::{self, HttpStatus};

#[derive(Error, Debug)]
pub enum HeaderBuilderError {
    #[error("Missing method in request header")]
    MissingMethod,

    #[error("Missing HTTP version in request header")]
    MissingVersion,
}

pub struct Response {
    pub header: ResponseHeader,
    body: Option<Vec<u8>>,
}

impl Response {
    pub fn new_empty(status: HttpStatus) -> Response {
        Response {
            header: ResponseHeader::new_empty(status),
            body: None,
        }
    }
    pub fn set_body(&mut self, body: Vec<u8>) -> Option<usize> {
        if !self.body.is_none() {
            None
        } else {
            let len = body.len();
            self.body = Some(body);
            Some(len)
        }
    }

    pub fn update_status(&mut self, status: HttpStatus) {
        self.header.status = status;
    }

    pub fn update_body(&mut self, content_suffix: &str, content: Vec<u8>) {
        self.header
            .update_fields("Content-Length", &content.len().to_string());
        self.header.update_fields(
            "Content-Type",
            &get_content_type_from_extension(content_suffix),
        );
        self.body = Some(content);
    }

    pub fn new(status: HttpStatus, content_suffix: &str, content: Vec<u8>) -> Response {
        let mut header = ResponseHeader::new_empty(status);
        header.set_defaults(content_suffix, content.len());
        Response {
            header,
            body: Some(content),
        }
    }

    pub fn build(&self) -> Vec<u8> {
        let mut res_bytes = self.header.build();
        let body_wrapped = self.body.to_owned();

        if body_wrapped.is_none() {
            return res_bytes;
        }

        res_bytes.append(&mut body_wrapped.unwrap());
        res_bytes
    }
}
pub struct ResponseHeader {
    status: HttpStatus,
    entrys: Vec<(String, String)>,
}

impl ResponseHeader {
    pub fn new_empty(status: HttpStatus) -> ResponseHeader {
        ResponseHeader {
            status,
            entrys: Vec::new(),
        }
    }

    pub fn new_empty_ok() -> ResponseHeader {
        ResponseHeader {
            status: status::STATUS_OK,
            entrys: Vec::new(),
        }
    }

    fn add_entry(&mut self, (key, value): (String, String)) {
        self.entrys.push((key, value));
    }

    pub fn set_defaults(&mut self, content_suffix: &str, content_length: usize) {
        self.add_entry((
            String::from("Content-Type"),
            get_content_type_from_extension(content_suffix),
        ));
        self.add_entry((
            String::from("Content-Length"),
            format!("{}", content_length),
        ));
        self.add_entry((
            String::from("X-Content-Type-Options"),
            String::from("nosniff"),
        ));
        self.add_entry((String::from("Connection"), String::from("close")));
    }

    pub fn field_exists(&self, key: &str) -> bool {
        self.entrys.iter().any(|(k, _)| k == key)
    }

    pub fn update_fields(&mut self, key: &str, value: &str) {
        if !self.field_exists(key) {
            self.add_entry((key.to_string(), value.to_string()));
        }
        self.entrys.iter_mut().find(|(k, _)| k == key).unwrap().1 = value.to_string();
    }

    pub fn build(&self) -> Vec<u8> {
        let mut start = self.status.raw.to_vec();

        let mut buf = String::new();
        for (k, v) in &self.entrys {
            buf = format!("{}{}: {}\r\n", buf, k, v);
        }

        buf = format!("{}\r\n", buf);

        start.append(&mut buf.as_bytes().to_vec());
        start
    }
}

fn get_content_type_from_extension(extension: &str) -> String {
    log::debug!("got {}", extension);
    match extension {
        "html" => "text/html; charset=utf-8".to_string(),
        "css" => "text/css; charset=utf-8".to_string(),
        "js" => "application/javascript; charset=utf-8".to_string(),
        "json" => "application/json; charset=utf-8".to_string(),
        "png" => "image/png".to_string(),
        "ico" => "image/ico".to_string(),
        "jpg" => "image/jpeg".to_string(),
        "gif" => "image/gif".to_string(),
        "svg" => "image/svg+xml".to_string(),
        "txt" => "text/plain".to_string(),
        _ => {
            log::debug!("Unknown content type: {}", extension);
            "application/octet-stream".to_string()
        }
    }
}
