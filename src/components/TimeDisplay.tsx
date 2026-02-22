import { usePlayerStore } from "../stores/playerStore";

function formatTime(seconds: number): string {
    const h = Math.floor(seconds / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    const s = Math.floor(seconds % 60);
    if (h > 0) {
        return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
    }
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

interface TimeDisplayProps {
    position: "current" | "duration";
}

export function TimeDisplay({ position }: TimeDisplayProps) {
    const currentTime = usePlayerStore((s) => s.currentTime);
    const duration = usePlayerStore((s) => s.duration);

    const time = position === "current" ? currentTime : duration;

    return (
        <span className="text-[11px] font-mono text-white/50 tabular-nums whitespace-nowrap">
            {formatTime(time)}
        </span>
    );
}
