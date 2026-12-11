import {useIchn} from "../store.ts";
import {useMemo, useState} from "react";
import {Virtuoso} from "react-virtuoso";

export default function CodeEditor() {
    const file = useIchn(state => state.current_file?.contents)
    const [cursorPosition, serCursorPosition] = useState([10, 0])

    if (!file) {
        return <></>
    }

    const lines = useMemo(() => file.split("\n"), [file]);

    return (
        <div className="absolute bottom-0 right-0 bg-dark h-full w-[83%] rounded-l-secondary
                    rounded-br-main border border-white-transparent shadow-layer">
            <div className="w-full h-[7%] px-8 py-2.5 flex">
                <div className="px-10 bg-[#151b1e] rounded-lg flex items-center justify-center">Test.tsx</div>
            </div>
            <div className="w-full h-[92%] flex mt-2 overflow-scroll relative">
                <div className="w-full">
                    <Virtuoso
                        className="h-full!"
                        data={lines}
                        itemContent={(index, line) => (
                            <div className="flex items-center w-full">
                                <p className="w-[4%] text-center text-gray-400" style={{ color: cursorPosition[0] === index ? "white" : "" }}>
                                    {index + 1}
                                </p>
                                <p className="whitespace-pre-wrap w-[96%]" style={{ background: cursorPosition[0] === index ? "rgba(255, 255, 255, 20%)" : "" }}>
                                    {line || "\n"}
                                </p>
                            </div>
                        )} />
                </div>
            </div>
        </div>
    )
}