use crate::server::http_constants::STATUS_OK;

pub struct Response {
    header: ResponseHeader,
    body: String,
}

pub struct ResponseHeader {
    status: u16,
    entrys: Vec<(String, String)>,
}

impl ResponseHeader {
    pub fn new(status: u16, entrys: Vec<(String, String)>) -> ResponseHeader {
        ResponseHeader { status, entrys }
    }

    pub fn new_default_ok() -> ResponseHeader {
        ResponseHeader {
            status: STATUS_OK,
            entrys: Vec::new(),
        }
    }
}
