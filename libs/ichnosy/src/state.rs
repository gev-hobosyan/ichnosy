use std::collections::HashMap;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex};
use ichnosy_fs::diff::{Diff, Difference};
use ichnosy_fs::node::FSNode;
use ichnosy_macfs::event::{FSEvent, FSEventType};

#[derive(Debug)]
pub(crate) struct State {
    pub(crate) metadata: Metadata,
    pub(crate) events: Arc<Mutex<Vec<Event>>>
}

#[derive(Debug)]
pub(crate) struct Metadata {
    version: String,
    title: String,
    tool: String,
    pub(crate) duration: u32,
    files: Mutex<HashMap<String, String>>
}

#[derive(Debug)]
pub(crate) struct Event {
    pub(crate) additional: Option<AdditionalData>,
    pub(crate) event: FSEvent,
    pub(crate) timestamp: u32
}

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
        let metadata = Metadata::new("beta-0.1".to_string(), "Test".to_string(),
                                     "ichnosy-test/beta-0.1".to_string(), 0, files);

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

        write!(f, "{{\"v\":\"{}\",\"title\":\"{}\",\"tool\":\"{}\",\"duration\":{},\"files\":{}}}\r\n",
                 self.version, self.title, self.tool, duration, files_str)
    }
}

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let event = &self.event;

        let mut res = format!("[{}, \"{}\", \"{}\"", self.timestamp, event.event_type(), event.path());

        if let FSEventType::FileEdited = self.event.event_type() {
            let additional = self.additional.clone().unwrap();
            let mut _res = ", [".to_string();

            let changes = additional.diff.changes;

            for change in changes {
                let change = match change {
                    Difference::Add(line, content) => {
                        format!("\"add\", {line}, \"{}\",", content.replace('"', r#"\""#).replace('\n', r#"\n"#))
                    }
                    Difference::Remove(line, content) => {
                        format!("\"remove\", {line}, \"{}\",", content.replace('"', r#"\""#).replace('\n', r#"\n"#))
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