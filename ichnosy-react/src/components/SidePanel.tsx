import {Dir, type FSNode, Root, File} from "../util/fs/fs_nodes.ts";
import {Fragment, type ReactNode} from "react";

interface Props {
    root: Root
}

export default function SidePanel({ root }: Props) {
    return (
        <>
            <div className="bg-gray-800 w-full h-full pt-4">
                <p className="ml-5 font-bold">Root</p>
                {
                    Object.entries(root.children).map(([entry, node]) => (
                        renderFS(node, entry, 40)
                    ))
                }
            </div>
        </>
    )
}

function renderFS(node: FSNode, entry: string, spacing: number): ReactNode | undefined {
    if (node instanceof File) {
        return (
            <p key={entry} style={{marginLeft: spacing + "px"}}>{entry}</p>
        )
    } else if(node instanceof Root || node instanceof Dir) {
        return (
            <Fragment key={entry}>
                <p key={entry} className="text-gray-400" style={{marginLeft: spacing + "px"}}>{entry}</p>
                {
                    Object.entries(node.children).map(([entry, node]) => (
                        renderFS(node, entry, spacing + 20)
                    ))
                }
            </Fragment>
        )
    }
}