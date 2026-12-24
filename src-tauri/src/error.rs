use serde::Serialize;
use specta::Type;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Invalid or duplicate tag name or color")]
    InvalidTag,
    #[error("Choose a unique playlist name between 1 and 100 characters")]
    PlaylistName,
    #[error("Playlist or song changed; refresh and try again")]
    StaleSelection,
    #[error("Invalid playlist or audio file")]
    InvalidFile,
    #[error("Database: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Storage: {0}")]
    Storage(#[from] std::io::Error),
    #[error("Database version {0} requires a newer version of Soulgem")]
    NewerSchema(usize),
    #[error("Volume must be between 0 and 100")]
    InvalidVolume,
    #[error("Database lock unavailable")]
    Unavailable,
    #[error("A library scan is already running")]
    ScanBusy,
    #[error("Choose an accessible folder with a valid Unicode path")]
    InvalidFolder,
    #[error("Online service: {0}")]
    Online(String),
}

#[derive(Serialize, Type)]
pub enum CommandError {
    InvalidTag,
    PlaylistName,
    StaleSelection,
    InvalidFile,
    PlayerUnavailable,
    InvalidVolume,
    StorageUnavailable,
    ScanBusy,
    InvalidFolder,
    Offline,
    Window,
}

impl From<AppError> for CommandError {
    fn from(error: AppError) -> Self {
        tracing::error!(%error, "Desktop command failed");
        match error {
            AppError::InvalidTag => Self::InvalidTag,
            AppError::PlaylistName => Self::PlaylistName,
            AppError::StaleSelection => Self::StaleSelection,
            AppError::InvalidFile => Self::InvalidFile,
            AppError::InvalidVolume => Self::InvalidVolume,
            AppError::ScanBusy => Self::ScanBusy,
            AppError::InvalidFolder => Self::InvalidFolder,
            AppError::Online(_) => Self::Offline,
            _ => Self::StorageUnavailable,
        }
    }
}
