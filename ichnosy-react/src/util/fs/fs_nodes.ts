import type {Edit} from "../../types.ts";

export type FSNode = Root | Dir | File

export class Root {
    name: string
    path: string
    children: Record<string, FSNode>

    constructor(name: string, path: string, children: Record<string, FSNode>) {
        this.name = name
        this.path = path
        this.children = children
    }
}

export class Dir {
    children: Record<string, FSNode>

    constructor (children: Record<string, FSNode>) {
        this.children = children
    }
}

export class File {
    contents: string
    path: string

    constructor(contents: string, path: string) {
        this.contents = contents
        this.path = path
    }
}

export function reconstruct(files: Record<string, string>) {
    const root = new Root("test", "/", {});

    for (const [key, object] of Object.entries(files)) {
        add_file(root, key, object)
    }

    return root;
}

export function add_dir(node: FSNode, path: string, children: Record<string, FSNode>) {
    if (path == "") {
        return;
    }

    const [folder_path, dir_name] = separate_path(path);

    const folder = find(node, folder_path);

    if (folder) {
        if (folder instanceof Root) {
            folder.children[dir_name] = new Dir(children);
        } else if (folder instanceof Dir) {
            folder.children[dir_name] = new Dir(children);
        }
    } else {
        const _children: Record<string, FSNode> = {}
        _children[dir_name] = new Dir(children);

        add_dir(node, folder_path, _children)
    }
}

export function add_file(node: FSNode, path: string, contents: string) {
    if (path == "") {
        return;
    }

    const [folder_path, file_name] = separate_path(path);
    const folder = find(node, folder_path);

    if (folder) {
        if (folder instanceof Root) {
            (folder as Root).children[file_name] = new File(contents, path);
        } else if (folder instanceof Dir) {
            (folder as Dir).children[file_name] = new File(contents, path);
        }
    } else {
        const children: Record<string, FSNode> = {}
        children[file_name] = new File(contents, path);

        add_dir(node, folder_path, children)
    }
}

export function update(root: Root, path: string, changes: Edit[], closure?: (line: number) => void) {
    let file = find(root, path);

    if (file) {
        file = file as File
    } else {
        return;
    }

    const lines = file.contents.split("\n")

    for (const change of changes) {
        if (change.type == "add") {
            lines.splice(change.lineNumber - 1, 0, change.line.replace("\n", ""))
        } else {
            lines.splice(change.lineNumber - 1, 1)
        }

        if (closure) {
            closure(change.lineNumber)
        }
    }

    file.contents = lines.join("\n")

    return root;
}

export function find(node: FSNode, path: string) {
    if (!(node instanceof Root)) {
        return null;
    }

    const sliced = path.split("/");
    let current_index = 0;
    let current_node: FSNode = node;

    while (current_index < sliced.length) {
        let entry = sliced[current_index];
        current_index++;

        if (entry == "") {
            continue;
        }

        if (current_node instanceof File) {
            return null;
        }

        if (current_node instanceof Root || current_node instanceof Dir) {
            const next: FSNode = (current_node as Root).children[entry];
            if (!next) return null;
            current_node = next
        }
    }

    return current_node;
}

function separate_path(path: string) {
    if (path.startsWith("/")) {
        path = path.slice(1, path.length);
    }

    const sliced = path.split("/");
    const folder_path = sliced.slice(0, sliced.length - 1).join("/").trim();
    const file_name = sliced[sliced.length - 1];

    return [folder_path.trim(), file_name.trim()];
}