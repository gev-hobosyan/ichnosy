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
    // TODO: write a good error message
    #[allow(unused)]
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            FSError::NoSuchDirectory => {}
            FSError::DirsRequired => {}
            _ => {}
        }

        Ok(())
    }
}

impl From<Error> for FSError {
    fn from(value: Error) -> Self {
        Self::IoError(value.kind())
    }
}