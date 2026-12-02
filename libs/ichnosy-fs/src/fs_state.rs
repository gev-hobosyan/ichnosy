use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use crate::event::FSEvent;
use crate::fs_error::FSError;

#[derive(Debug)]
pub struct FSState {
    pub(crate) error_channel: Sender<FSError>,
    pub(crate) event_channel: Sender<FSEvent>,
}

impl FSState {
    pub fn new(error_tx: Sender<FSError>, event_tx: Sender<FSEvent>) -> Result<Self, FSError>{
        Ok(Self {
            error_channel: error_tx,
            event_channel: event_tx,
        })
    }
}