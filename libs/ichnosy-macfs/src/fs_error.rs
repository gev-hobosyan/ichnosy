use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum FSError {
    NoSuchDirectory,
    DirsRequired
}

impl Display for FSError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut msg = String::new();

        match self {
            FSError::NoSuchDirectory => {}
            FSError::DirsRequired => {}
        }

        Ok(())
    }
}