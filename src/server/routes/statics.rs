use std::{fs, sync::Arc};

use tokio::{io::AsyncWriteExt, net::TcpStream};

use crate::server::{
    http_constants::{
        STATUS_OK,
        requests::Request,
        response::{self, Response},
    },
    router::{HandlerError, HandlerFunc, HandlerReturnValue},
};

pub fn handleFile() -> HandlerFunc {
    Arc::new(
        |req: Request, mut stream: TcpStream| -> HandlerReturnValue {
            Box::pin(async move {
                let file_name: &str = req.header.path.split("/").last().unwrap();

                let public_folder_path = dotenv::var("PUBLIC_FOLDER_PATH");
                if public_folder_path.is_err() {
                    log::error!("public_path_not_found_env");
                    return Err(HandlerError::PublicPathNotFoundEnv);
                }
                let path = format!("{}/{}", public_folder_path.unwrap(), file_name);

                let file_wrapped = std::fs::read_to_string(&path);

                if file_wrapped.is_err() {
                    log::error!("Error opening file for reading: {:?}", file_wrapped.err());
                    return Err(HandlerError::StatucFileNotFound(path));
                }
                let file = file_wrapped.unwrap();

                let filetype = file_name.split(".").last().unwrap_or("unknown");
                log::debug!("File type: {}", filetype);
                let res = Response::new(STATUS_OK, filetype, file);

                let res_raw = res.build();

                let a = stream.write_all(&res_raw).await;
                if a.is_err() {
                    log::error!("write_all error: {:?}", a.err());
                }

                Ok(Response::new_empty(200))
            })
        },
    )
}
