use std::fmt::{Display, Formatter};
use std::io;
use std::io::Error;

#[derive(Debug)]
pub enum FSError {
    NoSuchDirectory,
    DirsRequired,
    ErrorWhileParsingPaths,
    ChannelDisconnected,
    AdditionalActionsRequired,
    UnrecognisedEvent,
    Stopped,
    UnexpectedError,
    IoError(io::ErrorKind)
}

impl Display for FSError {
    #[allow(unused)]
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            FSError::NoSuchDirectory => "Directory is not found",
            FSError::DirsRequired => "Directory is required",
            FSError::ErrorWhileParsingPaths => "An error has occurred while parsing paths",
            FSError::ChannelDisconnected => "Channel has been disconnected",
            FSError::AdditionalActionsRequired => "Additional actions are required",
            FSError::UnrecognisedEvent => "Unrecognized event has been passed",
            FSError::Stopped => "The app was stopped",
            FSError::UnexpectedError => "An unexpected error has occurred",
            FSError::IoError(_) => "IoError"
        })
    }
}

impl From<Error> for FSError {
    fn from(value: Error) -> Self {
        Self::IoError(value.kind())
    }
}