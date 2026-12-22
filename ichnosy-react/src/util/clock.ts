export type Listenener = (time: number) => void

class Clock {
    private listeners = new Set<Listenener>()
    private startedAt = 0
    private pausedAt = 0
    private playing = false
    private animationFrame = 0
    duration = 0

    now() {
        const time = this.playing ? performance.now() - this.startedAt : this.pausedAt

        return Math.min(time, this.duration)
    }

    play() {
        if (this.playing) return;

        if (this.pausedAt >= this.duration) {
            this.pausedAt = 0
        }

        this.startedAt = performance.now() - this.pausedAt
        this.playing = true
        this.loop()
    }

    pause() {
        if (!this.playing) return;

        this.pausedAt = this.now()
        this.playing = false

        cancelAnimationFrame(this.animationFrame)
        this.emit()
    }

    emit() {
        const time = this.now()
        this.listeners.forEach(listener => listener(time))
    }

    subscribe(listener: Listenener) {
        this.listeners.add(listener)

        return () => { this.listeners.delete(listener) }
    }

    private loop = () => {
        this.emit()

        if (this.now() >= this.duration) {
            this.pause()

            return
        }

        this.animationFrame = requestAnimationFrame(this.loop)
    }
}

const clock = new Clock()
export default clock