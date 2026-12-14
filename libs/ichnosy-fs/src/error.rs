use std::fmt::{self, Display, Formatter};
use std::io;

#[derive(Debug)]
pub enum Error {
    NoSuchDirectory,
    NoSuchFile,
    DirectoryRequired,
    RootRequired,
    NotFound,
    IoError(io::ErrorKind),
    UnexpectedError,
    InvalidPath
}

impl Display for Error {
    #[allow(unused)]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Error::NoSuchDirectory => "Directory is not found",
            Error::IoError(_) => "IoError",
            Error::NoSuchFile => "File is not found",
            Error::DirectoryRequired => "Directory is required",
            Error::RootRequired => "Root is required",
            Error::NotFound => "Item is not found",
            Error::UnexpectedError => "An unexpected error has occurred",
            Error::InvalidPath => "Path is not valid",
        })
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::IoError(value.kind())
    }
}