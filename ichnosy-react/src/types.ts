export class Metadata {
    version: string
    title: string
    tool: string
    duration: number
    files: Record<string, string>

    constructor(metadataString: string) {
        console.log(metadataString)
        const metadata = JSON.parse(metadataString)

        this.version = metadata[0]
        this.title = metadata[1]
        this.tool = metadata[2]
        this.duration = metadata[3]
        this.files = metadata[4]["files"]
    }
}

export type EventType = "file_created" | "file_edited" | "file_cloned" | "file_removed" | "file_renamed"
    | "dir_created" | "dir_cloned" | "dir_removed" | "dir_renamed";

export type Edit = {
    type: "add" | "remove",
    lineNumber: number,
    line: string
}

function parseEventType(eventType: number): EventType | undefined {
    switch (eventType) {
        case 10:
            return "file_created"
        case 11:
            return "file_edited"
        case 12:
            return "file_cloned"
        case 13:
            return "file_removed"
        case 14:
            return "file_renamed"
        case 20:
            return "dir_created"
        case 22:
            return "dir_cloned"
        case 23:
            return "dir_removed"
        case 24:
            return "dir_renamed"
        default:
            return undefined
    }
}

export class Event {
    timestamp: number
    event_type: EventType
    path: string
    edits: Edit[]

    constructor(eventString: string) {
        console.log(eventString[45])

        const event = JSON.parse(eventString
            .replace(/\r/g, "\\r")
            .replace(/\n/g, "\\n")
            .replace(/\t/g, "\\t"))

        this.timestamp = event[0]
        this.event_type = parseEventType(event[1])!
        this.path = event[2]

        const _edits: any[] = event[3]
        const edits: Edit[] = []

        if (event[1] == "file_edited") {
            for (let i = 0; i < _edits.length; i += 3) {
                edits.push({
                    type: _edits[i] == 0 ? "remove" : "add",
                    lineNumber: _edits[i + 1],
                    line: _edits[i + 2]
                })
            }
        }

        this.edits = edits
    }
}