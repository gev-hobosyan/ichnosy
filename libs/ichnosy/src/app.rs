use std::fs;
use std::sync::mpsc::Receiver;
use std::sync::{Arc};
use std::time::{Duration, Instant};
use ichnosy_fs::diff::Diff;
use ichnosy_fs::node::{FSNode};
use ichnosy_macfs::event::FSEventType;
use ichnosy_macfs::fs_error::FSError;
use ichnosy_macfs::fse_system::FSESystem;
use crate::error::IchnosyError;
use crate::state::{AdditionalData, Event, Metadata, State};

/// The app instance
/// Holds all the information and manages the loop
pub struct Ichnosy {
    watcher: FSESystem,
    state: State,
    output: String,
    recording_start: Instant,
    root: FSNode
}

impl Ichnosy {
    /// Creates a new app instance
    pub fn new(
        paths_to_watch: Vec<String>,
        rx: Receiver<bool>,
        ignore_list: Vec<String>,
        version: &str,
        title: &str,
        tool: &str
    ) -> Result<Self, IchnosyError> {
        if paths_to_watch.len() != 1 {
            return Err(IchnosyError::from(FSError::ErrorWhileParsingPaths));
        }

        let root = FSNode::root(&paths_to_watch[0], ignore_list.clone())?;
        let watcher = unsafe { FSESystem::new(paths_to_watch, rx, ignore_list) }?;

        let state = State::new({
            let files = (&root).into();
            Metadata::new(version.to_string(), title.to_string(),
                                         tool.to_string(), 0, files)
        });
        let recording_start = Instant::now() + Duration::from_secs(1);

        Ok(Self {
            watcher,
            state,
            output: "".to_string(),
            recording_start,
            root,
        })
    }

    /// Watches the root, and creates an event on every change
    pub fn watch(&mut self) -> Result<(), IchnosyError> {
        let events_handle = Arc::clone(&self.state.events);
        let start = self.recording_start;
        let duration = &mut self.state.metadata.duration;
        let root = &mut self.root;

        unsafe {
            self.watcher.watch(|event| {
                if let Ok(mut events) = events_handle.lock() {
                    if event.event_type() == &FSEventType::FileEdited {
                        let file = match root.find_clone(event.path()) {
                            Ok(FSNode::File(file)) => file,
                            Ok(_) => return Err(FSError::UnexpectedError),
                            Err(_) => {
                                let Ok(FSNode::File(file)) = root.add_file(event.path()) else {
                                    return Err(FSError::UnexpectedError)
                                };

                                file.clone()
                            }
                        };

                        let new_content = fs::read_to_string(event.path())?;
                        let additional = AdditionalData::new(Diff::scan(&file, &new_content));
                        let Ok(_) = root.update(event.path()) else {
                            return Err(FSError::UnexpectedError)
                        };
                        let Ok(path) = root.root_path() else {
                            return Err(FSError::UnexpectedError)
                        };

                        let mut event = event;
                        let path = event.path().replace(&path, "");
                        event.change_path(path);

                        events.push(Event::new_with_data(event, start.elapsed().as_millis() as u32, additional));
                    }
                    else {
                        events.push(Event::new(event, start.elapsed().as_millis() as u32));
                    }

                    // maybe find a better way of changing duration
                    *duration = start.elapsed().as_millis() as u32 + 200;
                }

                Ok(())
            })
        }?;

        drop(events_handle);

        Ok(())
    }

    /// Compiles all the events into a string
    pub fn compile(&mut self){
        self.output = self.state.to_string();
    }

    /// Returns the output of the app
    pub fn output(&self) -> String {
        self.output.clone()
    }
}