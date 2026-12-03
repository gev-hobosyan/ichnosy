use std::io::stdout;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use crossterm::execute;
use crossterm::style::Print;
use ichnosy_macfs::fs_error::FSError;
use ichnosy_macfs::fse_system::FSESystem;
use crate::state::{Event, State};

pub struct Ichnosy {
    watcher: FSESystem,
    state: State,
    output: Mutex<String>
}

impl Drop for Ichnosy {
    fn drop(&mut self) {
        let state = &self.state;
        let mut output = self.output.lock().unwrap();

        *output = state.to_string();

        execute!(
            stdout(),
            Print(output.to_string())
        ).unwrap();
    }
}

impl Ichnosy {
    pub fn new(paths_to_watch: Vec<String>, rx: Receiver<bool>) -> Result<Self, FSError> {
        let watcher = unsafe { FSESystem::new(paths_to_watch, rx) }?;
        let state = State::new();

        Ok(Self {
            watcher,
            state,
            output: Mutex::new("".to_string())
        })
    }

    pub fn watch(&self) -> Result<(), FSError> {
        let mut events_handle = Arc::clone(&self.state.events);

        unsafe {
            self.watcher.watch(|event| {
                if let Ok(mut events) = events_handle.lock() {
                    events.push(Event::new(event, 100));
                }

                Ok(())
            })
        }?;

        Ok(())
    }
}