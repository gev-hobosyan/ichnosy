use std::collections::HashMap;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex};
use ichnosy_fs::diff::{Diff, Difference};
use ichnosy_fs::node::FSNode;
use ichnosy_macfs::event::{FSEvent, FSEventType};

/// The state of the app
/// Holds the metadata and the events
#[derive(Debug)]
pub(crate) struct State {
    pub(crate) metadata: Metadata,
    pub(crate) events: Arc<Mutex<Vec<Event>>>
}

/// Holds the following information:
/// The version of the app
/// The title of the recording
/// The tool used during recording
/// The duration in milliseconds
/// An initial snapshot of the files
#[derive(Debug)]
pub(crate) struct Metadata {
    version: String,
    title: String,
    tool: String,
    pub(crate) duration: u32,
    files: Mutex<HashMap<String, String>>
}

/// A wrapper on top of an FSEvent holding also the timestamp and additional data
#[derive(Debug)]
pub(crate) struct Event {
    pub(crate) additional: Option<AdditionalData>,
    pub(crate) event: FSEvent,
    pub(crate) timestamp: u32
}

/// Holds a list of differences in a file
#[derive(Debug, Clone)]
pub struct AdditionalData {
    diff: Diff
}

impl AdditionalData {
    pub fn new(diff: Diff) -> Self {
        Self { diff }
    }
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.metadata)?;
        let events = self.events.lock().unwrap();

        for event in events.iter() {
            write!(f, "{}", event)?;
        }

        Ok(())
    }
}

impl Metadata {
    pub(crate) fn new(version: String, title: String, tool: String, duration: u32, files: HashMap<String, String>) -> Self {
        Self {
            version,
            title,
            tool,
            duration: duration,
            files: Mutex::new(files)
        }
    }
}

impl Event {
    pub(crate) fn new(event: FSEvent, timestamp: u32) -> Self {
        Self {
            additional: None,
            event,
            timestamp,
        }
    }

    pub(crate) fn new_with_data(event: FSEvent, timestamp: u32, additional: AdditionalData) -> Self {
        Self {
            additional: Some(additional),
            event,
            timestamp
        }
    }
}

impl State {
    pub(crate) fn new(root: &FSNode) -> Self {
        let files = root.into();
        // TODO: add metadata to the parameters
        let metadata = Metadata::new("dev-0.1".to_string(), "Test".to_string(),
                                     "ichnosy-cli/dev-0.1".to_string(), 0, files);

        Self {
            metadata,
            events: Arc::new(Mutex::new(vec![])),
        }
    }
}

impl Display for Metadata {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let duration = self.duration;

        let Ok(files) = self.files.lock() else {
            return Err(fmt::Error::default())
        };

        let mut files_str = "{".to_string();

        for (filename, contents) in files.iter() {
            files_str.push_str(&format!("\"{}\":\"{}\",", filename, contents.replace('"', r#"\""#).replace('\n', r#"\n"#)));
        }

        if files.len() != 0 {
            files_str.pop();
        }

        files_str.push('}');

        write!(f, "[\"{}\",\"{}\",\"{}\",{},\"files\":{}]\r\n",
            self.version, self.title, self.tool, duration, files_str)
    }
}

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let event = &self.event;

        let mut res = format!("[{},{},\"{}\"", self.timestamp, event.event_type(), event.path());

        if let FSEventType::FileEdited = self.event.event_type() {
            let additional = self.additional.clone().unwrap();
            let mut _res = ",[".to_string();

            let changes = additional.diff.changes;

            for change in changes {
                let change = match change {
                    Difference::Add(line, content) => {
                        format!("1,{line},\"{}\",", content.replace('"', r#"\""#).replace('\n', r#"\n"#))
                    }
                    Difference::Remove(line, content) => {
                        format!("0,{line},\"{}\",", content.replace('"', r#"\""#).replace('\n', r#"\n"#))
                    }
                };

                _res += change.as_str();
            }

            _res.pop();
            _res += "]";

            res += &_res;
        }

        res += "]";

        write!(f, "{res}\r\n")
    }
}