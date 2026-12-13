import {Dir, type FSNode, Root, File} from "../util/fs/fs_nodes.ts";
import {type ReactNode, useCallback} from "react";
import {Folder, File as FileIcon} from "lucide-react";
import {useIchn} from "../store.ts";

interface Props {
    root: Root
}

export default function SidePanel({ root }: Props) {
    const setActiveFile = useIchn(state => state.setActiveFile)

    const renderFS = useCallback((node: FSNode, entry: string, spacing: number): ReactNode | undefined  => {
        if (node instanceof File) {
            return (
                <li onClick={() => setActiveFile(node.path)} key={entry} className="flex items-center gap-1 hover:bg-gray/30 rounded-2xl px-1 mt-1 ml-1 transition-colors duration-150 cursor-pointer">
                    <FileIcon className="w-4 h-4 stroke-white fill-gray"/> {entry}
                </li>
            )
        } else if(node instanceof Root || node instanceof Dir) {
            return (
                <li key={entry}>
                    <details>
                        <summary>
                            <div className="flex items-center gap-1 hover:bg-gray/30 rounded-2xl px-1 mt-1.5 transition-colors duration-150">
                                <Folder className="w-4 h-4 stroke-gray fill-gray" />{entry}
                            </div>
                        </summary>
                        <ul>
                            {
                                Object.entries(node.children).map(([entry, node]) => (
                                    renderFS(node, entry, spacing + 20)
                                ))
                            }
                        </ul>
                    </details>
                </li>
            )
        }
    }, [])

    return (
        <>
            <div className="w-[17%] h-full px-2 overflow-x-scroll py-2 text-[16px]">
                <ul className="file-tree m-0 p-0 z-10">
                    <li>
                        <details>
                            <summary>
                                <div className="flex items-center gap-1 bg-mint/12 px-2 rounded-lg">
                                    <Folder className="w-4 h-4 stroke-mint fill-mint" /> src
                                </div>
                            </summary>
                            <ul className="ml-2">
                                {
                                    Object.entries(root.children).map(([entry, node]) => (
                                        renderFS(node, entry, 40)
                                    ))
                                }
                            </ul>
                        </details>
                    </li>
                </ul>
            </div>
        </>
    )
}