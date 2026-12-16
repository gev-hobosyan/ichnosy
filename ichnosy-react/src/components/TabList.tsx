import {useIchn} from "../store.ts";
import {parsePathToName} from "../util/util.ts";
import {X} from "lucide-react";

export default function TabList() {
    const tabs = useIchn(state => state.tabs)
    const openTab = useIchn(state => state.switchTab)
    const closeTab = useIchn(state => state.closeTab)
    const currentFilePath = useIchn(state => state.currentFile?.path)

    return (
        <div className="w-full h-[7%] px-8 py-2.5 flex items-center gap-2 overflow-x-scroll">
            {tabs.map((tab, index) => (
                <div onClick={() => openTab(index)} key={tab}
                     className={`${tab === currentFilePath ? "shadow-tab" : "border-none"} border-mint px-5 gap-1 h-full bg-[#151b1e] rounded-lg flex items-center justify-between cursor-pointer transition-colors duration-200 hover:bg-[#2e3b41] relative`}>
                    {parsePathToName(tab)}
                    <X className="w-3.5 h-3.5 translate-y-px hover:scale-110 transition-all duration-200" onClick={() => closeTab(index)}/>
                </div>
            ))}
        </div>
    )
}