use crate::fs_event::FSEventFlag::*;

/// A wrapper on top of the macOS FSEvent flags
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FSEventFlag {
    /// No event was passed
    None,
    /// An additional scan is required
    MustScanSubDirs,
    /// The user was dropped
    UserDropped,
    /// The kernel was dropped
    KernelDropped,
    /// Event ids are represented as a u64 variable, and are unlikely to exceed the limit
    IdsWrapped,
    /// Requires a kFSEventStreamCreateFlagFullHistory flag to be passed on init
    HistoryDone,
    /// Requires a kFSEventStreamCreateFlagWatchRoot flag to be passed on init
    RootChanged,
    /// Fired when a volume is mounted in the directory
    Mount,
    /// Fired when a volume is unmounted from the directory
    Unmount,
    /// Fired when an item is created in the directory
    ItemCreated,
    /// Fired when an item is deleted from the directory
    ItemRemoved,
    /// Fired when an item's inode metadata is changed
    InodeMetaMod,
    /// Fired when an item is renamed
    ItemRenamed,
    /// Fired when a file is edited
    /// Requires a kFSEventStreamCreateFlagFileEvents to be passed on init
    ItemModified,
    /// Fired when an item's Finder info is changed
    ItemFinderInfoMod,
    /// Fired when an item's owner is changed
    ItemChangeOwner,
    /// Fired when an item's extended attributes are changed
    ItemXattrMod,
    /// Indicates that the item is a file
    ItemIsFile,
    /// Indicates that the item is a directory
    ItemIsDir,
    /// Indicates that the item is a symlink
    ItemIsSymlink,
    /// Indicates that the action was triggered by the same process
    OwnEvent,
    /// Indicates that the item is a hardlink
    ItemIsHardLink,
    /// Indicates that the item is the last hardlink
    ItemIsLastHardLink,
    /// Indicates that an item is cloned
    ItemCloned
}

impl FSEventFlag {
    const ALL: [FSEventFlag; 24] = [
        // Additional actions required
        MustScanSubDirs,
        UserDropped,
        KernelDropped,
        IdsWrapped,

        // Item types
        ItemIsFile,
        ItemIsDir,
        ItemIsSymlink,
        ItemIsHardLink,
        ItemIsLastHardLink,

        // Metadata related changes
        ItemCreated,
        ItemRemoved,
        InodeMetaMod,
        ItemRenamed,

        // Item modified internally
        ItemModified,
        // Item Finder specific modifications
        ItemFinderInfoMod,
        ItemChangeOwner,
        ItemXattrMod,

        // Not important now
        HistoryDone,
        RootChanged,
        Mount,
        Unmount,
        OwnEvent,
        ItemCloned,
        None,
    ];

    /// Returns a vec containing all the events
    ///
    /// The order is as follows:
    /// [Additional actions required, ItemType, Action]
    /// The vec might include other flags, but the only that must be checked is ItemModified
    ///
    /// ```
    /// use ichnosy_macfs::fs_event::FSEventFlag;
    ///
    /// let flags: Vec<FSEventFlag> = FSEventFlag::from(value);
    /// ```
    pub(crate) fn from_bits(value: u32) -> Vec<Self> {
        Self::ALL.iter()
            .filter(|flag| {
                let flag: u32 = (**flag).into();
                
                (value & flag) != 0
            })
            .map(|flag| {
                flag.clone()
            })
            .collect()
    }
}

impl Into<u32> for FSEventFlag {
    /// Converts the flag into the macOS standard notation
    fn into(self) -> u32 {
        match self {
            MustScanSubDirs => 0x00000001,
            UserDropped => 0x00000002,
            KernelDropped => 0x00000004,
            IdsWrapped => 0x00000008,
            HistoryDone => 0x00000010,
            RootChanged => 0x00000020,
            Mount => 0x00000040,
            Unmount => 0x00000080,
            ItemCreated => 0x00000100,
            ItemRemoved => 0x00000200,
            InodeMetaMod => 0x00000400,
            ItemRenamed => 0x00000800,
            ItemModified => 0x00001000,
            ItemFinderInfoMod => 0x00002000,
            ItemChangeOwner => 0x00004000,
            ItemXattrMod => 0x00008000,
            ItemIsFile => 0x00010000,
            ItemIsDir => 0x00020000,
            ItemIsSymlink => 0x00040000,
            OwnEvent => 0x00080000,
            ItemIsHardLink => 0x00100000,
            ItemIsLastHardLink => 0x00200000,
            ItemCloned =>0x00400000 ,
            _ => 0x00000000
        }
    }
}