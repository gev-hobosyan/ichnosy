import {create} from "zustand";
import {add_dir, add_file, File, find, type FSNode, reconstruct, type Root, update} from "./util/fs/fs_nodes.ts";
import getRecFile, {replaceEscapeChars} from "./util/getRecFile.ts";
import {type Edit, Event, Metadata} from "./types";
import clock from "./util/clock.ts";

type State = {
    initial: Root,
    fs: Root,
    tabs: string[],
    currentFile: File | undefined,
    events: Event[],
    metadata: Metadata,
    fsRevision: number
}

type Actions = {
    setActiveFile: (path: string) => void,
    updateFile: (path: string, edits: Edit[], closure: (edit: Edit) => void) => void,
    openFile: (path: string) => void,
    switchTab: (id: number) => void,
    closeTab: (id: number) => void,
    addDir: (path: string, children?: Record<string, FSNode>) => void,
    addFile: (path: string, contents?: string) => void,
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

clock.duration = metadata.duration
clock.play()

export const useIchn = create<State & Actions>((set) => ({
    initial,
    fs: root,
    currentFile: undefined,
    // currentFile: find(root, "/hello/hello.txt") as File,
    tabs: [],
    events,
    metadata,
    fsRevision: 0,

    setActiveFile: (path) =>
        set(state => ({ currentFile: find(state.fs as FSNode, path) as File })),
    updateFile: (path: string, edits: Edit[], closure) =>
        set(state => {
            update(state.fs, path, edits, closure)
            return { fsRevision: state.fsRevision + 1 }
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

            const tab = state.tabs[id]
            const tabs = state.tabs.toSpliced(id, 1)

            if (currentFile?.path === tab) {
                currentFile = !tabs.length ? undefined : find(state.fs, tabs[tabs.length - 1]) as File;
            }

            return {
                currentFile: currentFile,
                tabs: tabs
            }
        }),
    addDir: (path: string, children = {}) =>
        set(state => {
            add_dir(state.fs, path, children)

            return { fsRevision: state.fsRevision + 1 }
        }),
    addFile: (path: string, contents = "") =>
        set(state => {
            add_file(state.fs, path, contents)

            return { fsRevision: state.fsRevision + 1 }
        })
}))