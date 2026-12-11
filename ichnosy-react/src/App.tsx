import Editor from "./components/Editor.tsx";
import {useIchn} from "./store.ts";
import {useEffect} from "react";

function App() {
    const events = useIchn(state => state.events);
    const updateFile = useIchn(state => state.updateFile)

    useEffect(() => {
        // TODO: enable back
        // events.forEach(event => {
        //     setTimeout(() => {
        //         updateFile(event.path, event.edits)
        //     }, event.timestamp)
        // })

    }, []);

    return (
        <>
          <Editor />
        </>
    )
}

export default App
