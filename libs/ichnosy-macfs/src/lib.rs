//! A lib to watch for file changes in the macOS file system
//!
//! ```
//! // A channel to pass the command, that will stop the loop
//! let (tx, rx) = mpsc::channel();
//!
//! // Initialize the system
//! let fse_system: Result<FSESystem, FSError> = FSESystem::new(vec![
//!     "/path/to/watch".to_string()
//! ], rx);
//!
//! // The closure will be run on every event
//! // Be careful the watch function will return FSError::Stopped once the stop command is passed
//! fse_system.unwrap().watch(|event| {
//!     println!("Event: {:?}", event);
//!
//!     Ok(())
//! }).unwrap();
//! ```
#![doc()]

pub mod fs_event;
pub mod fse_system;
pub mod fs_error;
pub mod fs_state;
pub mod event;

#[cfg(test)]
mod tests {}
