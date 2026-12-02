use crate::fs_event::FSEventFlag::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FSEventFlag {
    None,
    MustScanSubDirs,
    UserDropped,
    KernelDropped,
    IdsWrapped,
    HistoryDone,
    RootChanged,
    Mount,
    Unmount,
    ItemCreated,
    ItemRemoved,
    InodeMetaMod,
    ItemRenamed,
    ItemModified,
    ItemFinderInfoMod,
    ItemChangeOwner,
    ItemXattrMod,
    ItemIsFile,
    ItemIsDir,
    ItemIsSymlink,
    OwnEvent,
    ItemIsHardLink,
    ItemIsLastHardLink,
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