export function parsePathToName(path: string) {
    let _path = path;

    if (_path.endsWith("/")) {
        _path = path.slice(0, _path.length - 1);
    }

    const entries = _path.split("/")

    return entries[entries.length - 1]
}