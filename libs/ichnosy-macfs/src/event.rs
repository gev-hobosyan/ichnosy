use std::fmt::{Display, Formatter};
use objc2_core_services::FSEventStreamEventId;
use crate::fs_error::FSError;
use crate::fs_event::FSEventFlag::{self, *};
use self::FSEventType::*;

/// Holds all the needed information about a file system event
#[derive(Debug)]
pub struct FSEvent {
    event_type: FSEventType,
    path: String,
    flags: Vec<FSEventFlag>,
    id: FSEventStreamEventId
}

impl FSEvent {
    /// Creates a new FSEvent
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

    /// Changes the file path of the event
    pub fn change_path(&mut self, path: String) {
        self.path = path;
    }
    
    pub fn id(&self) -> FSEventStreamEventId {
        self.id
    }
}

/// FSEventFlags compressed into a single FSEventType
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

    /// An FSEventType from an 8-bit number
    /// The first digit in a hexidecimal represents the item type
    /// 0x10 - File
    /// 0x20 - Dir
    ///
    /// The second digit is the action
    /// 0x01 - Created
    /// 0x02 - Edited (only for file)
    /// 0x03 - Cloned
    /// 0x04 - Removed
    /// 0x05 - Renamed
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

    /// Compiles a vec of FSEventFlags into FSEventType
    fn try_from(value: Vec<FSEventFlag>) -> Result<Self, Self::Error> {
        // Throw an error on specific flags
        if value.contains(&MustScanSubDirs) ||
            value.contains(&UserDropped) ||
            value.contains(&KernelDropped) ||
            value.contains(&IdsWrapped)
        {
            return Err(FSError::AdditionalActionsRequired)
        }

        // Start with a 0x00 event type
        let mut res = 0x00u8;

        // Get the item type from the vec
        let Some(item_type) = value.get(0) else {
            return Err(FSError::UnrecognisedEvent)
        };

        // Get the action from the vec
        let Some(action) = value.get(1) else {
            return Err(FSError::UnrecognisedEvent)
        };

        // Assign the item type
        res = res | match item_type {
            ItemIsFile => 0x10,
            ItemIsDir => 0x20,
            _ => 0x30
        };

        // Assign the action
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

        // Check for an ItemModified flag and change the action to Edited
        if item_type == &ItemIsFile && value.contains(&ItemModified) {
            res = res | 0x02;
        }

        // Convert into an enum value
        Self::try_from(res)
    }
}

impl Display for FSEventType {
    /// Covert into a 2-digit number to write the file
    /// 10 - File created
    /// 11 - File edited
    /// 12 - File cloned
    /// 13 - File removed
    /// 14 - File renamed
    /// 20 - Dir created
    /// 22 - Dir cloned
    /// 23 - Dir removed
    /// 24 - Dir renamed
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