use std::sync::mpsc::{Sender};
use crate::event::FSEvent;
use crate::fs_error::FSError;

/// A state that holds the error and event channels
/// Used to receive and process the events and errors
#[derive(Debug)]
pub struct FSState {
    pub(crate) error_channel: Sender<FSError>,
    pub(crate) event_channel: Sender<FSEvent>,
    pub(crate) ignore_list: Vec<String>
}

impl FSState {
    pub fn new(error_tx: Sender<FSError>, event_tx: Sender<FSEvent>, ignore_list: Vec<String>) -> Result<Self, FSError>{
        Ok(Self {
            error_channel: error_tx,
            event_channel: event_tx,
            ignore_list
        })
    }
}