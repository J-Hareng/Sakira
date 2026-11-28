use std::ptr::slice_from_raw_parts;

use log::Level::Error;
use thiserror::Error;

use crate::server::http_constants::STATUS_OK;

#[derive(Error, Debug)]
pub enum HeaderBuilderError {
    #[error("Missing method in request header")]
    MissingMethod,
    #[error("Missing HTTP version in request header")]
    MissingVersion,
}

pub struct Response {
    header: ResponseHeader,
    body: String,
}

pub struct ResponseHeader {
    status: u16,
    entrys: Vec<(String, String)>,
}

impl ResponseHeader {
    pub fn new_empty(status: u16) -> ResponseHeader {
        ResponseHeader {
            status,
            entrys: Vec::new(),
        }
    }

    pub fn new_empty_ok() -> ResponseHeader {
        ResponseHeader {
            status: STATUS_OK,
            entrys: Vec::new(),
        }
    }

    fn add_entry(&mut self, (key, value): (String, String)) {
        self.entrys.push((key, value));
    }

    pub fn set_defaults(&mut self, content_suffix: &str, content_length: usize) {
        self.add_entry((
            String::from("content_type"),
            get_content_type_from_extension(content_suffix),
        ));
        self.add_entry((
            String::from("content_length"),
            format!("{}", content_length),
        ));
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
}

fn get_content_type_from_extension(extension: &str) -> String {
    match extension {
        "html" => "text/html".to_string(),
        "css" => "text/css".to_string(),
        "js" => "application/javascript".to_string(),
        "json" => "application/json".to_string(),
        "png" => "image/png".to_string(),
        "jpg" => "image/jpeg".to_string(),
        "gif" => "image/gif".to_string(),
        "svg" => "image/svg+xml".to_string(),
        "txt" => "text/plain".to_string(),
        _ => "application/octet-stream".to_string(),
    }
}
