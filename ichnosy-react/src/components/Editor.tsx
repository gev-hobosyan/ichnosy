import SidePanel from "./SidePanel.tsx";
import CodeEditor from "./CodeEditor.tsx";
import {useIchn} from "../store.ts";

export default function Editor() {
    const root = useIchn((state) => state.fs);

    return (
        <div className="w-300 bg-gray-900 h-150 mt-10 ml-10 flex">
            {
                root && (
                    <>
                        <div className="w-[25%] h-full">
                            <SidePanel root={root} />
                        </div>
                        <div className="w-[75%] h-full">
                            <CodeEditor />
                        </div>
                    </>
                )
            }
        </div>
    )
}