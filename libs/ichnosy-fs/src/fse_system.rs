use std::ffi::{c_char, c_void, CStr};
use std::ptr::NonNull;
use std::slice::from_raw_parts;
use dispatch2::{DispatchQueue, DispatchQueueAttr, DispatchRetained};
use objc2_core_foundation::{kCFTypeArrayCallBacks, CFArray, CFRetained, CFString, CFIndex};
use objc2_core_services::{kFSEventStreamEventIdSinceNow, FSEventStreamContext, FSEventStreamCreate, FSEventStreamRef, kFSEventStreamCreateFlagFileEvents, ConstFSEventStreamRef, FSEventStreamEventFlags, FSEventStreamEventId};

pub struct FSESystem<S> {
    state: S,
    context: FSEventStreamContext,
    paths_to_watch: Vec<String>,
    stream: FSEventStreamRef,
    dispatch_queue: DispatchRetained<DispatchQueue>
}

impl<S> FSESystem<S> {
    pub unsafe fn new(mut state: S, paths_to_watch: Vec<String>) -> Self {
        let state_ptr = &mut state as *mut S as *mut c_void;

        // Note: 0 is the only valid option for version
        // Apple documentation: https://developer.apple.com/documentation/coreservices/fseventstreamcontext?language=objc
        let mut context = FSEventStreamContext {
            version: 0,
            info: state_ptr,
            retain: None,
            release: None,
            copyDescription: None,
        };

        let mut paths: Vec<CFRetained<CFString>> = paths_to_watch.iter().map(|entry| {
            CFString::from_str(&entry)
        }).collect();

        let paths_count = paths.len();

        let paths_cf = unsafe {
            CFArray::new(
                None,
                paths.as_mut_ptr().cast(),
                paths_count as CFIndex,
                &kCFTypeArrayCallBacks
            ).unwrap()
        };

        let stream = unsafe {
            FSEventStreamCreate(
                None,
                Some(callback),
                &mut context,
                &paths_cf,
                kFSEventStreamEventIdSinceNow,
                0f64,
                kFSEventStreamCreateFlagFileEvents
            )
        };

        let dispatch_queue = 
            DispatchQueue::new("org.argo.ichnosy", DispatchQueueAttr::SERIAL);
        
        Self {
            state,
            context,
            paths_to_watch,
            stream,
            dispatch_queue,
        }
    }
}

unsafe extern "C-unwind" fn callback(
    event: ConstFSEventStreamRef,
    info: *mut c_void,
    num_events: usize,
    event_paths: NonNull<c_void>,
    flags: NonNull<FSEventStreamEventFlags>,
    ids: NonNull<FSEventStreamEventId>
) {
    if num_events == 0 {
        return;
    }
    
    let paths = unsafe { from_raw_parts(event_paths.as_ptr() as *const *const c_char, num_events) };
    let paths: Vec<&str> = paths.into_iter().map(|entry| {
        CStr::from_ptr(*entry).to_str().unwrap()
    }).collect();
    
    let flags = unsafe { from_raw_parts(flags.as_ptr(), num_events) };
    let ids = unsafe { from_raw_parts(ids.as_ptr(), num_events) };
    
    paths
        .into_iter()
        .zip(flags)
        .zip(ids)
        .for_each(|((path, flag), id)| {
            if !path.contains("target") && !path.contains("~") && !path.contains(".idea") {
                
            }
        })
}