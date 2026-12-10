import {useIchn} from "../store.ts";

export default function CodeEditor() {
    const file = useIchn(state => state.current_file?.contents)

    if (!file) {
        return <></>
    }

    let lineCount = file.split("\n").map((_, index) => index + 1);

    return (
        <div className="w-full h-full">
            <div className="w-full h-6">
                <p className="text-gray-200 ml-10">test.json <span className="text-center">x</span></p>
            </div>
            <div className="flex">
                <div className="w-7 text-center mt-0.5">
                    {lineCount.map(lineNum => (<p key={lineNum} className="text-gray-400">
                        {lineNum}
                    </p>))}
                </div>
                <div className="w-full">
                    <p className="whitespace-pre-wrap">
                        {file}
                    </p>
                </div>
            </div>
        </div>
    )
}