import {useIchn} from "../store.ts";
import {Fragment, useLayoutEffect, useMemo, useRef, useState} from "react";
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
import clock from "../util/clock.ts";

export default function EventTimeline() {
    const barWidth = 4
    const step = 9
    const gap = step - barWidth
    const padding = 10

    const events = useIchn(state => state.events)
    const metadata = useIchn(state => state.metadata)

    const [width, setWidth] = useState(0)

    const timelineRef = useRef<SVGSVGElement>(null)
    const playheadRef = useRef<HTMLDivElement>(null)

    useLayoutEffect(() => {
        const svg = timelineRef.current

        if (!svg) return;

        setWidth(svg.clientWidth)

        const observer = new ResizeObserver(() => {
            setWidth(svg.clientWidth)
        })
        observer.observe(svg)

        return () => observer.disconnect()
    }, [timelineRef]);

    const { count, margin, markers } = useMemo(() => {
        const duration = metadata.duration

        const count = Math.floor((width - padding * 2 / gap) / step)
        const margin = (width - (count * step - gap)) / 2

        const markers: Map<number, Event> = new Map()

        events.forEach(event => {
            const raw = Math.floor((event.timestamp / duration) * count)
            const index = Math.min(count - 1, Math.max(0, raw))
            markers.set(index, event)
        })

        return { count, margin, markers }
    }, [metadata, events, width])

    useLayoutEffect(() => {
        const tick = (time: number) => {
            if (playheadRef.current) {
                const x = margin + ( time / metadata.duration ) * (count * step - gap);

                playheadRef.current.style.transform = `translateX(${x}px)`
            }
        }

        return clock.subscribe(tick)
    }, [playheadRef, metadata.duration, margin, step, count, gap]);

    return (
        <div className="w-full h-full bg-darker rounded-b-main border border-white-transparent shadow-timeline py-1.5 relative">
            <svg className="w-full h-full" ref={timelineRef}>
                {
                    Array.from({length: count}).map((_, id) => {
                        if (markers.get(id)) {
                            const event = markers.get(id)!
                            const Icon = Icons[event.event_type]

                            return (<Fragment key={id}>
                                <rect width={`${barWidth}px`} height="70%" x={`${margin + id * step}px`} y="2%" rx="2px" className="fill-muted"></rect>
                                <Icon x={`${margin + id * step}px`} y="75%" width={12} height={12} className="-translate-x-1 stroke-muted" />
                            </Fragment>)
                        }

                        return <rect key={id} width={`${barWidth}px`} height="40%" x={`${margin + id * step}px`} y="17%" rx="2px" className="fill-muted"></rect>
                    })
                }
            </svg>
            <div ref={playheadRef} className="absolute w-1 h-full bg-mint top-0 left-0 will-change-transform" />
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