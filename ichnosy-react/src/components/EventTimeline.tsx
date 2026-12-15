import {useIchn} from "../store.ts";
import {useLayoutEffect, useRef} from "react";
import { Event } from "../types.ts";
import {
    FileMinusCorner,
    FilePen,
    FilePenLine,
    FilePlusCorner,
    Files, FolderMinus,
    FolderPen,
    FolderPlus,
    Folders
} from "lucide-react";
import {renderToStaticMarkup} from "react-dom/server";

export default function EventTimeline() {
    const events = useIchn(state => state.events)
    const metadata = useIchn(state => state.metadata)
    const timelineRef = useRef<SVGSVGElement>(null)

    useLayoutEffect(() => {
        if (timelineRef.current) {
            const svg = timelineRef.current
            const width = svg.clientWidth
            const duration = metadata.duration

            const parser = new DOMParser()

            const barWidth = 4
            const step = 9
            const gap = step - barWidth
            const padding = 10

            const count = Math.floor((width - padding * 2 / gap) / step)
            const margin = (width - (count * step - gap)) / 2

            const markers: Map<number, Event> = new Map()
            events.forEach(event => {
                const raw = Math.floor((event.timestamp / duration) * count)
                const index = Math.min(count - 1, Math.max(0, raw))
                markers.set(index, event)
            })

            for (let i = 0; i < count; i++) {
                const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect")
                const event = markers.get(i)

                rect.setAttribute("width", `${barWidth}px`)
                rect.setAttribute("height", event ? "70%" : "40%")
                rect.setAttribute("x", `${margin + i * step}px`)
                rect.setAttribute("y", event ? "2%" : "17%")
                rect.setAttribute("rx", "2px")
                rect.classList.add("fill-muted")

                svg.appendChild(rect)

                if (event) {
                    const Icon = Icons[event.event_type] ?? FilePen

                    const svgString = renderToStaticMarkup(
                        <Icon width={12} height={12} className="-translate-x-1 stroke-muted"/>
                    )

                    const doc = parser.parseFromString(svgString, "image/svg+xml")
                    const element = doc.documentElement as unknown as SVGSVGElement

                    element.setAttribute("x", `${margin + i * step}px`)
                    element.setAttribute("y", "75%")

                    svg.appendChild(element)
                }
            }
        }
    }, [])

    return (
        <div className="w-full h-full bg-darker rounded-b-main border border-white-transparent shadow-timeline py-1.5">
            <svg className="w-full h-full" ref={timelineRef}>

            </svg>
        </div>
    )
}

const Icons = {
    "file_created": FilePlusCorner,
    "file_edited": FilePen,
    "file_cloned": Files,
    "file_removed": FileMinusCorner,
    "file_renamed": FilePenLine,
    "dir_created": FolderPlus,
    "dir_cloned": Folders,
    "dir_removed": FolderMinus,
    "dir_renamed": FolderPen,
}