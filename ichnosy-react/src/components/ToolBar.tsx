import {useIchn} from "../store.ts";

export default function ToolBar() {
    const title = useIchn(state => state.fs.name)
    const file_path = useIchn(state => state.current_file?.path)

    return (
        <div className="w-full h-[7%] flex px-5 items-center justify-between">
            <div className="flex gap-5">
                <div className="flex items-center gap-1">
                    <div className="w-3 h-3 rounded-full bg-red-600"></div>
                    <div className="w-3 h-3 rounded-full bg-yellow-400"></div>
                    <div className="w-3 h-3 rounded-full bg-green-600"></div>
                </div>
                <div className="flex items-center gap-5">
                    <p className="font-bold text-lg">{title}</p>
                    <p className="font-light text-sm text-gray-400">{
                        file_path
                    }</p>
                </div>
            </div>
            <div className="flex">
                <div className="glass h-7 w-90 rounded-2xl flex items-center justify-center">
                    <p className="text-xs">⌘K Search files</p>
                </div>
            </div>
        </div>
    )
}