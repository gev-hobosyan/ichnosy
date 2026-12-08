use std::fmt::{self, Display, Formatter};
use std::io;

#[derive(Debug)]
pub enum Error {
    NoSuchDirectory,
    NoSuchFile,
    DirectoryRequired,
    RootRequired,
    NotFound,
    IOError(io::ErrorKind),
    UnexpectedError,
    InvalidPath
}

impl Display for Error {
    #[allow(unused)]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::IOError(value.kind())
    }
}