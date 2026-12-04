use thiserror::Error;

#[derive(Error, Debug)]
pub enum FileReaderError {
    #[error("PathNotFound")]
    PublicPathNotFoundEnv,

    #[error("Cant serve static file, File does not exist: {0}")]
    StatucFileNotFound(String),

    #[error("file path contains a forbidden character: {0} path {1}")]
    ForbiddenCharacterInPath(String, String),
}

pub fn read_to_byte(relativ_path: &str) -> Result<Vec<u8>, FileReaderError> {
    let public_folder_path = dotenv::var("PUBLIC_FOLDER_PATH");
    if public_folder_path.is_err() {
        log::error!("public_path_not_found_env");
        return Err(FileReaderError::PublicPathNotFoundEnv);
    }

    if relativ_path.contains("..") {
        log::warn!("relativ_path_contains_dot_dot");
        return Err(FileReaderError::ForbiddenCharacterInPath(
            "..".to_string(),
            relativ_path.to_string(),
        ));
    }

    let path = format!("{}{}", public_folder_path.unwrap(), relativ_path);

    log::debug!("Reading from file: {}", path);
    let file_wrapped = std::fs::read(&path);

    if file_wrapped.is_err() {
        log::error!("Error opening file for reading: {:?}", file_wrapped.err());
        return Err(FileReaderError::StatucFileNotFound(path.to_string()));
    }

    Ok(file_wrapped.unwrap())
}
