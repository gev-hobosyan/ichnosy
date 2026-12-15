# Ichnosy File Format Specification

* **Version**: dev-0.1.0
* **File Extension**: .ichn
* **Encoding Type**: UTF-8

---

## Overview

Contains the following data about an Ichnosy recording:
- File version
- The tool used for recording
- The title of the recording
- Recording duration in milliseconds
- Initial snapshot of the files
- A list of events

---

## File structure

The first line holds the metadata, in the following format:

```
["version", "title", "tool/tool-version", duration, {files}]
```

Files snapshot is stored in key-value struct, where the key is the file path, and the value is the file contents in a string

### Example

```
["dev-0.1.0", "Example Recording", "ichnosy-cli/dev-0.1.0", 4000, {"src/README.md": "Example Recording"}]
```

Then each line is an event, in the following format

```
[timestamp, event_type, "file_path"]
```

Event type codes are:
- **File created**: 10
- **File edited**: 11
- **File cloned**: 12
- **File removed**: 13
- **File renamed**: 14
- **Dir created**: 20
- **Dir cloned**: 22
- **Dir removed**: 23
- **Dir renamed**: 24

In the case of a file_edited event, the array changes to:

```
[timestamp, event_type, "file_path", [edits]]
```

Each edit consists of 3 elements: edit type, line number, edit string, and don't create subarrays.

Edit types are:
- **Add a line**: 1
- **Remove a line**: 0

### Examples

```
[1000, 10, "src/App.tsx"]
[2000, 11, "src/App.tsx", [1, 0 "export default function App() {}\n"]]
```