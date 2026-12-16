import {create} from "zustand";
import {File, find, type FSNode, reconstruct, type Root, update} from "./util/fs/fs_nodes.ts";
import getRecFile, {replaceEscapeChars} from "./util/getRecFile.ts";
import {type Edit, Event, Metadata} from "./types";

type State = {
    initial: Root,
    fs: Root,
    tabs: string[],
    currentFile: File | undefined,
    events: Event[],
    metadata: Metadata
}

type Actions = {
    setActiveFile: (path: string) => void,
    updateFile: (path: string, edits: Edit[], closure: (line: number) => void) => void,
    openFile: (path: string) => void,
    switchTab: (id: number) => void,
    closeTab: (id: number) => void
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
    currentFile: find(root, "/hello/hello.txt") as File,
    tabs: ["/hello/hello.txt"],
    events,
    metadata,

    setActiveFile: (path) =>
        set(state => ({ currentFile: find(state.fs as FSNode, path) as File })),
    updateFile: (path: string, edits: Edit[], closure) =>
        set(state => {
            update(state.fs, path, edits, closure)
            return {}
        }),
    openFile: (path: string) =>
        set(state => {
            let tabs = state.tabs;

            if (!state.tabs.includes(path)) {
                tabs = [...tabs, path.startsWith("/") ? path : "/" + path]
            }

            return {
                tabs,
                currentFile: find(state.fs, path) as File
            }
        }),
    switchTab: (id: number) =>
        set(state => {
            if (!state.tabs[id]) return {};

            return {
                currentFile: find(state.fs, state.tabs[id]) as File
            }
        }),
    closeTab: (id: number) =>
        set(state => {
            let currentFile = state.currentFile;

            if (currentFile?.path === state.tabs[id]) {
                currentFile = !state.tabs.length ? undefined : find(state.fs, state.tabs[state.tabs.length - 1]) as File;

                console.log(currentFile)
            }

            return {
                currentFile: currentFile,
                tabs: state.tabs.toSpliced(id, 1)
            }
        })
}))