import {create} from "zustand";
import {File, find, type FSNode, reconstruct, type Root, update} from "./util/fs/fs_nodes.ts";
import getRecFile, {replaceEscapeChars} from "./util/getRecFile.ts";
import {type Edit, Event, Metadata} from "./types";

type State = {
    initial: Root,
    fs: Root,
    current_file: File | undefined,
    events: Event[],
    metadata: Metadata
}

type Actions = {
    setActiveFile: (path: string) => void,
    updateFile: (path: string, edits: Edit[], closure: (line: number) => void) => void
}

const file = await getRecFile()
const lines = file.split(/\r?\n/);

const metadata = new Metadata(replaceEscapeChars(lines[0]));

const root = reconstruct(metadata.files);
const initial = reconstruct(metadata.files);

const events: Event[] = lines.slice(1, lines.length)
    .filter(line => line)
    .map(line => (
        new Event(line)
    ))

export const useIchn = create<State & Actions>((set) => ({
    initial,
    fs: root,
    current_file: undefined,
    events,
    metadata,

    setActiveFile: (path) =>
        set(state => ({ current_file: find(state.fs as FSNode, path) as File })),
    updateFile: (path: string, edits: Edit[], closure) =>
        set(state => {
            update(state.fs, path, edits, closure)
            return {}
        })
}))