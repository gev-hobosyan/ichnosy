import {useIchn} from "../store.ts";

export default function CodeEditor() {
    const file = useIchn(state => state.current_file?.contents)

    if (!file) {
        return <></>
    }

    let lineCount = file.split("\n").map((_, index) => index + 1);

    return (
        <div className="absolute bottom-0 right-0 bg-dark h-full w-[83%] rounded-l-secondary
                    rounded-br-main border border-white-transparent shadow-layer">
            <div className="w-full h-[7%] px-8 py-2.5 flex">
                <div className="px-10 bg-[#151b1e] rounded-lg flex items-center justify-center">Test.tsx</div>
            </div>
            <div className="w-full h-[92%] flex mt-2">
                <div className="w-[4.5%] text-center">
                    {lineCount.map(lineNum => (<p key={lineNum} className="text-gray-400">
                        {lineNum}
                    </p>))}
                </div>
                <div className="w-[95.5%]">
                    <p className="whitespace-pre-wrap">
                        {file}
                    </p>
                </div>
            </div>
        </div>
    )
}