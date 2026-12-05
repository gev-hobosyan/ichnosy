use std::fs;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ichnosy_fs::diff::Diff;
use ichnosy_fs::node::FSNode;
use ichnosy_macfs::event::FSEventType;
use ichnosy_macfs::fs_error::FSError;
use ichnosy_macfs::fse_system::FSESystem;
use crate::error::IchnosyError;
use crate::state::{AdditionalData, Event, State};

pub struct Ichnosy {
    watcher: FSESystem,
    state: State,
    output: String,
    recording_start: Instant,
    root: FSNode
}

impl Ichnosy {
    pub fn new(paths_to_watch: Vec<String>, rx: Receiver<bool>) -> Result<Self, IchnosyError> {
        if paths_to_watch.len() != 1 {
            return Err(IchnosyError::from(FSError::ErrorWhileParsingPaths));
        }

        let root = FSNode::root(&paths_to_watch[0])?;
        let watcher = unsafe { FSESystem::new(paths_to_watch, rx) }?;
        let state = State::new();
        let recording_start = Instant::now() + Duration::from_secs(1);

        Ok(Self {
            watcher,
            state,
            output: "".to_string(),
            recording_start,
            root,
        })
    }

    pub fn watch(&mut self) -> Result<(), IchnosyError> {
        let events_handle = Arc::clone(&self.state.events);
        let start = self.recording_start;
        let duration = &mut self.state.metadata.duration;
        let root = &mut self.root;

        unsafe {
            self.watcher.watch(|event| {
                if let Ok(mut events) = events_handle.lock() {
                    if event.event_type() == &FSEventType::FileEdited {
                        let Ok(FSNode::File(file)) = root.find(event.path()) else {
                            return Err(FSError::UnexpectedError)
                        };
                        let new_content = fs::read_to_string(event.path())?;
                        let additional = AdditionalData::new(Diff::scan(file, &new_content));
                        let Ok(_) = FSNode::update(root, event.path()) else {
                            return Err(FSError::UnexpectedError)
                        };
                        events.push(Event::new_with_data(event, start.elapsed().as_millis() as u32, additional));
                    }
                    else {
                        events.push(Event::new(event, start.elapsed().as_millis() as u32));
                    }

                    // TODO: maybe find a better way of changing duration
                    *duration = start.elapsed().as_millis() as u32 + 200;
                }

                Ok(())
            })
        }?;

        drop(events_handle);

        Ok(())
    }

    pub fn compile(&mut self) -> Result<(), FSError> {
        self.output = self.state.to_string();

        Ok(())
    }

    pub fn output(&self) -> Result<String, FSError> {
        Ok(self.output.clone())
    }
}