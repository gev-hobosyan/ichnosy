use std::ffi::{c_char, c_void, CStr};
use std::fmt::{Debug};
use std::path::Path;
use std::ptr::NonNull;
use std::slice::from_raw_parts;
use std::sync::{mpsc};
use std::sync::mpsc::{Receiver, TryRecvError};
use dispatch2::{DispatchQueue, DispatchQueueAttr, DispatchRetained};
use objc2_core_foundation::{kCFTypeArrayCallBacks, CFArray, CFRetained, CFString, CFIndex};
use objc2_core_services::{kFSEventStreamEventIdSinceNow, FSEventStreamContext, FSEventStreamCreate, FSEventStreamRef, kFSEventStreamCreateFlagFileEvents, ConstFSEventStreamRef, FSEventStreamEventFlags, FSEventStreamEventId, FSEventStreamSetDispatchQueue, FSEventStreamStart, FSEventStreamStop, FSEventStreamRelease};
use crate::event::{FSEvent, FSEventType};
use crate::fs_error::FSError;
use crate::fs_event::FSEventFlag;
use crate::fs_state::FSState;

/// Responsible for watching the file system
#[derive(Debug)]
#[allow(unused)]
pub struct FSESystem {
    state: *mut FSState,
    context: FSEventStreamContext,
    paths_to_watch: Vec<String>,
    stream: FSEventStreamRef,
    dispatch_queue: DispatchRetained<DispatchQueue>,
    receivers: (Receiver<FSError>, Receiver<FSEvent>, Receiver<bool>),
}

impl FSESystem {
    /// Init a new FSESystem
    /// paths_to_watch - Currently accepts only one path
    /// receiver - Used to receive the stop command
    pub unsafe fn new(paths_to_watch: Vec<String>, receiver: Receiver<bool>, ignore_list: Vec<String>) -> Result<Self, FSError> {
        // Might be changed later
        if paths_to_watch.len() != 1 {
            return Err(FSError::DirsRequired)
        }

        // Check that all paths are directories
        for path in &paths_to_watch {
            if !Path::new(path).is_dir() {
                return Err(FSError::NoSuchDirectory);
            }
        }

        // Init the error and event channels
        let (error_tx, error_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();

        let state = FSState::new(error_tx, event_tx, ignore_list)?;

        // Unsafe
        // Convert into a mutable pointer to pass into the FSEventStream
        let state = Box::into_raw(Box::new(state));

        // Note: 0 is the only valid option for version
        // Apple documentation: https://developer.apple.com/documentation/coreservices/fseventstreamcontext?language=objc
        let mut context = FSEventStreamContext {
            version: 0,
            info: state as *mut c_void,
            retain: None,
            release: None,
            copyDescription: None,
        };

        // Convert the paths into a CFString
        let mut paths: Vec<CFRetained<CFString>> = paths_to_watch.iter().map(|entry| {
            CFString::from_str(&entry)
        }).collect();

        let paths_count = paths.len();

        // Unsafe
        // Convert the paths into a CFArray
        let paths_cf = unsafe {
            CFArray::new(
                None,
                paths.as_mut_ptr().cast(),
                paths_count as CFIndex,
                &kCFTypeArrayCallBacks
            ).unwrap()
        };

        // Init the stream
        let stream = unsafe {
            FSEventStreamCreate(
                None,
                Some(callback),
                &mut context,
                &paths_cf,
                // Start watching since now
                kFSEventStreamEventIdSinceNow,
                // 0 latency
                0f64,
                // Watch for file events
                kFSEventStreamCreateFlagFileEvents
            )
        };

        // Create a dispatch queue
        let dispatch_queue =
            DispatchQueue::new("org.argo.ichnosy-macfs", DispatchQueueAttr::SERIAL);

        Ok(Self {
            state,
            context,
            paths_to_watch,
            stream,
            dispatch_queue,
            receivers: (error_rx, event_rx, receiver),
        })
    }

    /// Init a loop to receive all the events
    pub unsafe fn watch<T, F>(&self, mut closure: F) -> Result<T, FSError>
    where F: FnMut(FSEvent) -> Result<T, FSError> {
        unsafe {
            let error_rx = &self.receivers.0;
            let event_rx = &self.receivers.1;
            let run_rx = &self.receivers.2;

            // Set the stream to a dispatch queue
            FSEventStreamSetDispatchQueue(self.stream, Some(&self.dispatch_queue));

            // Start the stream
            if !FSEventStreamStart(self.stream) {
                panic!("err")
            }

            loop {
                let msg = run_rx.try_recv();

                // Stop if the stop command is passed
                if let Ok(running) = msg {
                    if !running {
                        return Err(FSError::Stopped)
                    }
                }

                let msg = error_rx.try_recv();

                if let Ok(err) = msg {
                    return Err(err)
                }

                let msg = event_rx.try_recv();

                match msg {
                    Ok(event) => {
                        closure(event)?;
                    }
                    Err(err) => {
                        match err {
                            TryRecvError::Empty => {}
                            TryRecvError::Disconnected => {
                                return Err(FSError::ChannelDisconnected)
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Drop for FSESystem {
    /// Cleanup
    fn drop(&mut self) {
        unsafe {
            FSEventStreamStop(self.stream);
            FSEventStreamSetDispatchQueue(self.stream, None);
            FSEventStreamRelease(self.stream);

            drop(Box::from_raw(self.state));
        }
    }
}

// Unsafe
// An FFI function to pass as a callback for the stream
#[allow(unused)]
unsafe extern "C-unwind" fn callback(
    event: ConstFSEventStreamRef,
    info: *mut c_void,
    num_events: usize,
    event_paths: NonNull<c_void>,
    flags: NonNull<FSEventStreamEventFlags>,
    ids: NonNull<FSEventStreamEventId>
) {
    unsafe {
        if num_events == 0 {
            return;
        }

        // Get the channels
        let state = info as *mut FSState;

        let event_tx = (*state).event_channel.clone();
        let error_tx = (*state).error_channel.clone();
        let ignore_list = (*state).ignore_list.clone();

        // Compile the paths into a vec of &str
        let paths = unsafe { from_raw_parts(event_paths.as_ptr() as *const *const c_char, num_events) };
        let paths: Result<Vec<&str>, _> = paths.into_iter().map(|entry| {
            CStr::from_ptr(*entry).to_str()
        }).collect();

        let Ok(paths) = paths else {
            error_tx.send(FSError::AdditionalActionsRequired).unwrap();

            return;
        };

        let flags = unsafe { from_raw_parts(flags.as_ptr(), num_events) };
        let ids = unsafe { from_raw_parts(ids.as_ptr(), num_events) };

        paths
            .into_iter()
            .zip(flags)
            .zip(ids)
            .for_each(|((path, flag), id)| {
                let sliced = path.split("/");
                if !path.contains("~") && !should_ignore_path(path, &ignore_list) {
                    println!("Path: {path}");

                    // Get the flags from bits
                    let flags = FSEventFlag::from_bits(*flag);

                    // Convert into an event type
                    let event_type = FSEventType::try_from(flags.clone());

                    if let Err(err) = event_type{
                        error_tx.send(err).unwrap();

                        return;
                    }

                    // Send the event through the event channel
                    event_tx.send(FSEvent::new(event_type.unwrap(), path, flags, id.clone())).unwrap();
                }
            })
    }
}

/// Checks if the change should be ignored
fn should_ignore_path(path: &str, ignore_list: &[String]) -> bool{
    let path: Vec<&str> = path.split("/").collect();

    for entry in ignore_list {
        if path.contains(&entry.as_str()) {
            return true
        }
    }

    false
}