export type Metadata = {
    version: string,
    title: string,
    tool: string,
    duration: number,
    files: Record<string, string>
}

export type EventType = "file_create" | "file_edited" | "file_cloned" | "file_removed" | "file_renamed"
    | "dir_created" | "dir_cloned" | "dir_removed" | "dir_renamed";

export type Edit = {
    type: "add" | "remove",
    lineNumber: number,
    line: string
}

export class Event {
    timestamp: number
    event_type: EventType
    path: string
    edits: Edit[]

    constructor(event_string: string) {
        const event = JSON.parse(event_string
            .replace(/\r/g, "\\r")
            .replace(/\n/g, "\\n")
            .replace(/\t/g, "\\t"))

        this.timestamp = event[0]
        this.event_type = event[1]
        this.path = event[2]

        const _edits: any[] = event[3]
        const edits: Edit[] = []

        if (event[1] == "file_edited") {
            for (let i = 0; i < _edits.length; i += 3) {
                edits.push({
                    type: _edits[i],
                    lineNumber: _edits[i + 1],
                    line: _edits[i + 2]
                })
            }
        }

        this.edits = edits
    }
}