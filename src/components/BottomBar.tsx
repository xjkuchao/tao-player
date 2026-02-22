import {
    Play,
    Pause,
    SkipBack,
    SkipForward,
    Settings,
    ListVideo,
    Maximize2,
} from "lucide-react";
import { ProgressBar } from "./ProgressBar";
import { VolumeControl } from "./VolumeControl";
import { TimeDisplay } from "./TimeDisplay";
import { useUiStore } from "../stores/uiStore";
import { usePlayerStore } from "../stores/playerStore";

function IconButton({
    children,
    active,
    onClick,
}: {
    children: React.ReactNode;
    active?: boolean;
    onClick?: () => void;
}) {
    return (
        <button
            className={`flex items-center justify-center w-8 h-8
                        rounded-md transition-colors
                        ${active ? "text-accent" : "text-text-secondary"}
                        hover:text-text-primary hover:bg-bg-hover`}
            onClick={onClick}
        >
            {children}
        </button>
    );
}

export function BottomBar() {
    const playlistOpen = useUiStore((s) => s.playlistOpen);
    const togglePlaylist = useUiStore((s) => s.togglePlaylist);
    const playing = usePlayerStore((s) => s.playing);
    const togglePlay = usePlayerStore((s) => s.togglePlay);

    return (
        <div
            className="absolute bottom-0 left-0 right-0 px-4 pb-3 pt-8
                        bg-gradient-to-t from-black/70 to-transparent"
        >
            <ProgressBar />

            <div className="flex items-center gap-1 mt-1">
                <IconButton onClick={togglePlay}>
                    {playing ? (
                        <Pause size={18} fill="currentColor" />
                    ) : (
                        <Play size={18} fill="currentColor" />
                    )}
                </IconButton>
                <IconButton>
                    <SkipBack size={16} fill="currentColor" />
                </IconButton>
                <IconButton>
                    <SkipForward size={16} fill="currentColor" />
                </IconButton>

                <div className="mx-2">
                    <VolumeControl />
                </div>

                <TimeDisplay />

                <div className="flex-1" />

                <IconButton>
                    <Settings size={16} />
                </IconButton>
                <IconButton active={playlistOpen} onClick={togglePlaylist}>
                    <ListVideo size={16} />
                </IconButton>
                <IconButton>
                    <Maximize2 size={16} />
                </IconButton>
            </div>
        </div>
    );
}
