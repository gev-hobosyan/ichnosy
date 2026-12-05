use std::io;
use ichnosy_fs::error::Error;
use ichnosy_macfs::fs_error::FSError;

#[derive(Debug)]
pub enum IchnosyError {
    MacFSError(FSError),
    FSError(Error),
    IoError(io::ErrorKind)
}

impl From<FSError> for IchnosyError {
    fn from(value: FSError) -> Self {
        Self::MacFSError(value)
    }
}

impl From<Error> for IchnosyError {
    fn from(value: Error) -> Self {
        Self::FSError(value)
    }
}

impl From<io::Error> for IchnosyError {
    fn from(value: io::Error) -> Self {
        Self::IoError(value.kind())
    }
}