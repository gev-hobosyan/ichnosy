use objc2_core_services::FSEventStreamEventId;
use crate::fs_event::FSEventFlag;

#[derive(Debug)]
pub struct FSEvent {
    event_type: FSEventType,
    path: String,
    flags: Vec<FSEventFlag>,
    id: FSEventStreamEventId
}

impl FSEvent {
    pub fn new(event_type: FSEventType, path: &str, flags: Vec<FSEventFlag>, id: FSEventStreamEventId) -> Self {
        Self {
            event_type,
            path: path.to_string(),
            flags,
            id,
        }
    }
}

#[derive(Debug)]
pub enum FSEventType {
    Test
}