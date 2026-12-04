use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ichnosy_macfs::fs_error::FSError;
use ichnosy_macfs::fse_system::FSESystem;
use crate::state::{Event, State};

pub struct Ichnosy {
    watcher: FSESystem,
    state: State,
    output: String,
    recording_start: Instant,
}

impl Ichnosy {
    pub fn new(paths_to_watch: Vec<String>, rx: Receiver<bool>) -> Result<Self, FSError> {
        let watcher = unsafe { FSESystem::new(paths_to_watch, rx) }?;
        let state = State::new();
        let recording_start = Instant::now() + Duration::from_secs(1);

        Ok(Self {
            watcher,
            state,
            output: "".to_string(),
            recording_start
        })
    }

    pub fn watch(&mut self) -> Result<(), FSError> {
        let events_handle = Arc::clone(&self.state.events);
        let start = self.recording_start;
        let duration = &mut self.state.metadata.duration;

        unsafe {
            self.watcher.watch(|event| {
                if let Ok(mut events) = events_handle.lock() {
                    events.push(Event::new(event, start.elapsed().as_millis() as u32));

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