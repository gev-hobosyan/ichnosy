export default function ToolBar() {
    return (
        <div className="w-full h-[7%] flex px-5 items-center justify-between">
            <div className="flex gap-5">
                <div className="flex items-center gap-1">
                    <div className="w-3 h-3 rounded-full bg-red-600"></div>
                    <div className="w-3 h-3 rounded-full bg-yellow-400"></div>
                    <div className="w-3 h-3 rounded-full bg-green-600"></div>
                </div>
                <div className="flex items-center gap-5">
                    <p className="font-bold text-lg">Title</p>
                    <p className="font-light text-sm text-gray-400">/src/test/<span>test.json</span></p>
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