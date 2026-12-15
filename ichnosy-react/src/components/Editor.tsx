import SidePanel from "./SidePanel.tsx";
import CodeEditor from "./CodeEditor.tsx";
import {useIchn} from "../store.ts";
import ToolBar from "./ToolBar.tsx";
import EventTimeline from "./EventTimeline.tsx";

export default function Editor() {
    const root = useIchn((state) => state.fs);

    return (
        <div className="w-screen bg-back-layer h-screen backdrop-blur-3xl rounded-main
            border border-white-transparent">
                <ToolBar />
                <div className="w-full relative h-[86%]">
                    <SidePanel root={root} />
                    <CodeEditor />
                </div>
                <div className="w-full h-[7%]">
                    <EventTimeline />
                </div>
        </div>
    )
}