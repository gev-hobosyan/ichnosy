mod fs_event;

use slice::from_raw_parts;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::{NonNull};
use std::slice;
use std::sync::Mutex;
use dispatch2::{DispatchQueue, DispatchQueueAttr};
use objc2_core_foundation::{kCFTypeArrayCallBacks, CFArray, CFRetained, CFString};
use objc2_core_services::{kFSEventStreamEventIdSinceNow, FSEventStreamCreate, ConstFSEventStreamRef, FSEventStreamEventFlags, FSEventStreamEventId, FSEventStreamContext, FSEventStreamSetDispatchQueue, FSEventStreamStart, FSEventStreamShow, kFSEventStreamCreateFlagFileEvents};
use crate::fs_event::FSEventFlag;

#[derive(Debug)]
struct State {
    string: Mutex<String>
}

unsafe extern "C-unwind" fn callback(
    event: ConstFSEventStreamRef,
    info: *mut c_void,
    num_events: usize,
    event_paths: NonNull<c_void>,
    flags: NonNull<FSEventStreamEventFlags>,
    id: NonNull<FSEventStreamEventId>
) {
    if num_events == 0 {
        return;
    }

    let mut string = (*(info as *mut State)).string.lock().unwrap();

    let paths = unsafe { from_raw_parts(event_paths.as_ptr() as *const *const c_char, num_events) };
    let paths: Vec<&str> = paths.into_iter().map(|path | {
        let c_str = CStr::from_ptr(*path);
        c_str.to_str().unwrap()
    }).collect();
    let flags = unsafe { from_raw_parts(flags.as_ptr(), num_events) };
    let ids = unsafe { from_raw_parts(id.as_ptr(), num_events) };

    paths
        .into_iter()
        .zip(flags)
        .zip(ids)
        .for_each(|((path, flag), id)| {
            if !path.contains("target") && !path.contains(".idea") && !path.contains("~") {
                string.push_str(&format!("{:?} {:?} {:?}\n", path, FSEventFlag::from_bits(*flag), id));
            }
        });
}

fn main() {
    unsafe {
        let header = "{\"v\":\"0.1\",\"meta\":{\"title\":\"Test\",\"tool\":\"ichnosy-fs/0.1\",\"duration\":60000},\
        \"files\":{\"libs/ichnosy-fs/src/lib.rs\":\"fn main() {}\"}}".to_string();

        let mut state = State {
            string: Mutex::new(header),
        };
        let ptr: *mut c_void = &mut state as *mut State as *mut c_void;

        let mut context = FSEventStreamContext {
            version: 0,
            info: ptr,
            retain: None,
            release: None,
            copyDescription: None,
        };

        let mut paths: Vec<CFRetained<CFString>> = vec![
            CFString::from_str("/Users/gevorghobosyan/ichnosy-tests")
        ];

        let arr = CFArray::new(
            None,
            paths.as_mut_ptr().cast(),
            1,
            &kCFTypeArrayCallBacks
        ).unwrap();

        let stream = FSEventStreamCreate(
            None,
            Some(callback),
            &mut context,
            &arr,
            kFSEventStreamEventIdSinceNow,
            0f64,
            kFSEventStreamCreateFlagFileEvents
        );

        let dispatch_queue =
            DispatchQueue::new("org.argo.test", DispatchQueueAttr::SERIAL);

        FSEventStreamSetDispatchQueue(stream, Some(&dispatch_queue));

        if !FSEventStreamStart(stream) {
            panic!("err")
        }

        FSEventStreamShow(stream);

        loop {
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_objc2() {
        main()
    }
}
