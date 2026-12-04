use std::{fs, sync::Arc};

use crate::{
    filereder,
    server::http_constants::{self, status::STATUS_OK},
};
use serde::de::Unexpected::Str;
use tokio::{io::AsyncWriteExt, net::TcpStream};

use crate::server::{
    http_constants::{
        requests::Request,
        response::{self, Response},
    },
    router::{HandlerFunc, HandlerReturnValue},
};

pub fn serve_file() -> HandlerFunc {
    Arc::new(
        |req: Request, mut stream: TcpStream| -> HandlerReturnValue {
            Box::pin(async move {
                let path = match req.header.path.as_str() {
                    "/" => "/index.html",
                    _ => &req.header.path,
                };

                let file_name: &str = path.split("/").last().unwrap();
                let filetype = file_name.split(".").last().unwrap_or("unknown");

                let file = filereder::read_to_byte(path);

                let mut res = Response::new_empty(STATUS_OK);

                if file.is_err() {
                    res.update_status(http_constants::status::STATUS_INTERNAL_SERVER_ERROR);
                    res.update_body(".txt", "File not found".as_bytes().to_owned());
                } else {
                    res.update_status(http_constants::status::STATUS_OK);
                    let size = res.set_body(file.unwrap_or_default()).unwrap();
                    res.header.set_defaults(filetype, size);
                }

                let res_byte_arr = res.build();
                let a = stream.write_all(&res_byte_arr).await;
                if a.is_err() {
                    log::error!("write_all error: {:?}", a.err());
                }

                Ok(Response::new_empty(STATUS_OK))
            })
        },
    )
}
