import { useIchn } from "../store.ts";
import {useCallback, useEffect, useMemo, useRef, useState} from "react";
import { Virtuoso } from "react-virtuoso";
import getVisualLength from "../util/getVisualLength.ts";
import { type KeyboardEvent } from "react";
import TabList from "./TabList.tsx";
import clock from "../util/clock.ts";

export default function CodeEditor() {
    const file = useIchn(state => state.currentFile?.contents)
    const events = useIchn(state => state.events)
    const addDir = useIchn(state => state.addDir)
    const addFile = useIchn(state => state.addFile)
    const updateFile = useIchn(state => state.updateFile)
    const openFile = useIchn(state => state.openFile)

    const [cursorPosition, setCursorPosition] = useState([0, 0])

    const inputRef = useRef<HTMLTextAreaElement | null>(null)
    const probeRef = useRef<HTMLSpanElement>(null)
    const pendingMove = useRef<{dx: number, dy: number}>(null)

    const lines = useMemo(() => file ? file.split("\n") : [""], [file]);

    useEffect(() => {
        setCursorPosition([0, getVisualLength(lines[0])])
    }, [lines]);

    const moveCursorRight = useCallback(() => {
        setCursorPosition(prev => {
            if (prev[1] + 1 > getVisualLength(lines[prev[0]])) {
                if (prev[0] + 1 < lines.length) {
                    return [prev[0] + 1, 0]
                } else {
                    return prev
                }
            }

            return [prev[0], prev[1] + 1];
        })
    }, [lines])

    const moveCursorLeft = useCallback(() => {
        setCursorPosition(prev => {
            if (prev[1] - 1 >= 0) {
                return [prev[0], prev[1] - 1];
            }

            if (prev[0] != 0) {
                return [prev[0] - 1, getVisualLength(lines[prev[0] - 1])];
            }

            return prev

        })
    }, [lines])

    const moveCursorDown = useCallback(() => {
        setCursorPosition(prev => {
            if (prev[0] == lines.length - 1) {
                return prev;
            }

            let newPos;

            if (getVisualLength(lines[prev[0] + 1]) < prev[1]) {
                newPos = [prev[0] + 1, getVisualLength(lines[prev[0] + 1])];
            } else {
                newPos = [prev[0] + 1, prev[1]];
            }

            animateCursor(prev, newPos)

            return newPos;
        })
    }, [lines])

    const moveCursorUp = useCallback(() => {
        setCursorPosition(prev => {
            if (prev[0] == 0) {
                return prev;
            }

            let newPos;

            if (getVisualLength(lines[prev[0] - 1]) < prev[1]) {
                newPos = [prev[0] - 1, getVisualLength(lines[prev[0] - 1])];
            } else {
                newPos = [prev[0] - 1, prev[1]]
            }

            animateCursor(prev, newPos)

            return newPos;
        })
    }, [lines])

    const focusEditor = useCallback((e: React.MouseEvent) => {
        if (inputRef.current && probeRef.current) {
            inputRef.current.value = "";

            inputRef.current.focus();

            const charWidth = probeRef.current.getBoundingClientRect().width;
            const left = probeRef.current.getBoundingClientRect().left;

            const element: Element = e.currentTarget;
            const rect = element.getBoundingClientRect();
            const x = e.clientX - left - element.clientLeft;
            const y = e.clientY - rect.top - element.clientTop + element.scrollTop;
            const lineHeight = Number.parseInt(window.getComputedStyle(element).lineHeight)

            const line = Math.min(Math.floor(y / lineHeight), lines.length)

            const char = Math.max(Math.min(Math.floor(x / charWidth), getVisualLength(lines[line])), 0)

            setCursorPosition([line, char])
        }
    }, [inputRef, probeRef, lines])

    const moveCursor = useCallback((e: KeyboardEvent<HTMLTextAreaElement>) => {
        if (e.key == "ArrowUp") {
            moveCursorUp()
        } else if (e.key == "ArrowDown") {
            moveCursorDown()
        } else if (e.key == "ArrowLeft") {
            moveCursorLeft()
        } else if (e.key == "ArrowRight") {
            moveCursorRight()
        }
    }, [lines])

    const cursorElement = useCallback((el: HTMLSpanElement | null) => {
        const move = pendingMove.current;

        if (!move || !el) return;

        pendingMove.current = null;

        el.style.setProperty("--dx", `${move.dx}px`);
        el.style.setProperty("--dy", `${move.dy}px`);
        el.classList.add("animate-cursor");
        el.addEventListener("animationend", () => el.classList.remove("animate-cursor"), { once: true })
    }, [])

    const animateCursor = useCallback((oldPos: number[], newPos: number[]) => {
        if (!probeRef.current) return;

        const lineHeight = Number.parseInt(window.getComputedStyle(document.body).lineHeight);
        const charWidth = probeRef.current.getBoundingClientRect().width;

        const dy = (oldPos[0] - newPos[0]) * lineHeight
        const dx = (oldPos[1] - newPos[1]) * charWidth

        pendingMove.current = {dx, dy}
    }, [])

    useEffect(() => {
        let sorted = [...events].sort((a, b) => a.timestamp - b.timestamp)
        let next = 0

        return clock.subscribe((time) => {
            while (next < sorted.length && sorted[next].timestamp <= time) {
                const event = sorted[next++]

                if (event.event_type === "dir_created") {
                    addDir(event.path)
                } else if (event.event_type === "file_created") {
                    addFile(event.path)
                } else if(event.event_type === "file_edited") {
                    openFile(event.path)

                    updateFile(event.path, event.edits, (edit) => {
                        setCursorPosition([edit.lineNumber, getVisualLength(edit.line)])
                    })
                }
            }
        })
    }, [])

    return (
        <div className="absolute bottom-0 right-0 bg-dark h-full w-[83%] rounded-tl-secondary border-t border-x border-white-transparent shadow-editor">
            {file !== undefined ? (<>
                <TabList />
                <div className="w-full h-[92%] flex mt-2 overflow-scroll font-jetbrains">
                    <span ref={probeRef} className="font-jetbrains tracking-wider w-[1ch] h-[1em] absolute bg-transparent ml-[4%]"></span>

                    <div className="w-full">
                    <textarea
                        ref={inputRef}
                        className="absolute opacity-0 w-px h-px p-0 b-0 m-0 outline-none ring-0
                                resize-none overflow-hidden whitespace-pre pointer-events-none -z-1"
                        onKeyDown={moveCursor}
                        autoFocus/>
                        <Virtuoso
                            onClick={focusEditor}
                            className="h-full! cursor-text"
                            data={lines}
                            itemContent={(index, line) => (
                                <div className="flex items-center w-full">
                                    <p className="w-[4%] text-center text-gray-400" style={{ color: cursorPosition[0] === index ? "white" : "" }}>
                                        {index + 1}
                                    </p>
                                    <p className="whitespace-pre-wrap w-[96%] tracking-wider relative" style={{ background: cursorPosition[0] === index ? "rgba(255, 255, 255, 20%)" : "" }}>
                                        {line || "\n"}
                                        {cursorPosition[0] === index && (
                                            <span className="bg-white/95 w-[1.5px] h-4 absolute transition-[left] duration-150 animate-cursor"
                                                  style={{
                                                      top: "4px",
                                                      left: `calc(${cursorPosition[1]} * (1ch + 0.045em))`,
                                                  }} ref={cursorElement}
                                            />
                                        )}
                                    </p>
                                </div>
                            )} />
                    </div>
                </div>
            </>) : (<div className="w-full h-full bg-transparent flex items-center justify-center flex-col gap-10">
                <img src="/logo.svg" alt="logo" className="w-100"/>
                <h1 className="font-jetbrains text-6xl">Ichnosy</h1>
            </div>)}
        </div>
    )
}