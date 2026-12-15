use serde::Serialize;
use specta::Type;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Storage: {0}")]
    Storage(#[from] std::io::Error),
    #[error("Database version {0} requires a newer version of Tunebox")]
    NewerSchema(usize),
    #[error("Volume must be between 0 and 100")]
    InvalidVolume,
    #[error("Database lock unavailable")]
    Unavailable,
    #[error("A library scan is already running")]
    ScanBusy,
    #[error("Choose an accessible folder with a valid Unicode path")]
    InvalidFolder,
}

#[derive(Serialize, Type)]
pub enum CommandError {
    PlayerUnavailable,
    InvalidVolume,
    StorageUnavailable,
    ScanBusy,
    InvalidFolder,
}

impl From<AppError> for CommandError {
    fn from(error: AppError) -> Self {
        tracing::error!(%error, "Desktop command failed");
        match error {
            AppError::InvalidVolume => Self::InvalidVolume,
            AppError::ScanBusy => Self::ScanBusy,
            AppError::InvalidFolder => Self::InvalidFolder,
            _ => Self::StorageUnavailable,
        }
    }
}
