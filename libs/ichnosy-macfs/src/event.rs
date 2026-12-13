use std::fmt::{Display, Formatter};
use objc2_core_services::FSEventStreamEventId;
use crate::fs_error::FSError;
use crate::fs_event::FSEventFlag::{self, *};
use self::FSEventType::*;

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

    pub fn event_type(&self) -> &FSEventType {
        &self.event_type
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn flags(&self) -> &Vec<FSEventFlag> {
        &self.flags
    }

    pub fn change_path(&mut self, path: String) {
        self.path = path;
    }
    
    pub fn id(&self) -> FSEventStreamEventId {
        self.id
    }
}

#[derive(Debug, PartialEq)]
pub enum FSEventType {
    FileCreated,
    FileEdited,
    FileCloned,
    FileRemoved,
    FileRenamed,

    DirCreated,
    DirCloned,
    DirRemoved,
    DirRenamed
}

impl TryFrom<u8> for FSEventType {
    type Error = FSError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x11 => Ok(FileCreated),
            0x12 => Ok(FileEdited),
            0x13 => Ok(FileCloned),
            0x14 => Ok(FileRemoved),
            0x15 => Ok(FileRenamed),

            0x21 => Ok(DirCreated),
            0x23 => Ok(DirCloned),
            0x24 => Ok(DirRemoved),
            0x25 => Ok(DirRenamed),
            _ => Err(FSError::UnrecognisedEvent)
        }
    }
}

impl TryFrom<Vec<FSEventFlag>> for FSEventType {
    type Error = FSError;

    fn try_from(value: Vec<FSEventFlag>) -> Result<Self, Self::Error> {
        if value.contains(&MustScanSubDirs) ||
            value.contains(&UserDropped) ||
            value.contains(&KernelDropped) ||
            value.contains(&IdsWrapped)
        {
            return Err(FSError::AdditionalActionsRequired)
        }

        let mut res = 0x00u8;
        
        let Some(item_type) = value.get(0) else {
            print!("{:?}", value.get(0));
            return Err(FSError::UnrecognisedEvent)
        };
        
        let Some(action) = value.get(1) else {
            print!("{:?}", value.get(1));
            return Err(FSError::UnrecognisedEvent)
        };

        res = res | match item_type {
            ItemIsFile => 0x10,
            ItemIsDir => 0x20,
            _ => 0x30
        };

        res = res | match action {
            ItemCreated => {
                if value.contains(&ItemRenamed) || value.contains(&ItemRemoved) {
                    0x04
                } else {
                    0x01
                }
            }
            ItemModified => 0x02,
            ItemCloned => 0x03,
            ItemRemoved => 0x04,
            ItemRenamed => 0x05,
            _ => 0x00
        };

        if item_type == &ItemIsFile && action != &ItemCreated && value.contains(&ItemModified) {
            res = res | 0x02;
        }
        
        Self::try_from(res)
    }
}

impl Display for FSEventType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let event_type = match self {
            FileCreated => 10, // "file_created"
            FileEdited => 11, // "file_edited"
            FileCloned => 12, // "file_cloned"
            FileRemoved => 13, // "file_removed"
            FileRenamed => 14, // "file_renamed"
            DirCreated => 20, // "dir_created"
            DirCloned => 22, // "dir_cloned"
            DirRemoved => 23, // "dir_removed"
            DirRenamed => 24 // "dir_renamed"
        };

        write!(f, "{event_type}")
    }
}