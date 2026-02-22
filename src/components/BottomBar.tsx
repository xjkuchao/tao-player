import { ListVideo, Pause, Play, Settings, SkipBack, SkipForward } from "lucide-react";

import { usePlayerStore } from "../stores/playerStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useUiStore } from "../stores/uiStore";

import { ProgressBar } from "./ProgressBar";
import { TimeDisplay } from "./TimeDisplay";
import { VolumeControl } from "./VolumeControl";

function IconButton({
    children,
    active,
    size = "normal",
    onClick,
}: {
    children: React.ReactNode;
    active?: boolean;
    size?: "normal" | "large";
    onClick?: () => void;
}) {
    const sizeClass = size === "large" ? "w-10 h-10" : "w-8 h-8";
    return (
        <button
            className={`flex items-center justify-center ${sizeClass}
                        rounded-md transition-colors
                        ${active ? "text-accent" : "text-white/80"}
                        hover:text-white hover:bg-white/10`}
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
    const openSettings = useSettingsStore((s) => s.openSettings);

    return (
        <div
            className="absolute bottom-6 left-1/2 -translate-x-1/2 z-20
                        w-[min(90%,520px)]"
        >
            <div
                className="rounded-xl px-4 py-2.5
                           bg-black/50 backdrop-blur-xl backdrop-saturate-150
                           border border-white/[0.08]
                           shadow-[0_8px_32px_rgba(0,0,0,0.4)]"
            >
                {/* 上排: 控制按钮 */}
                <div className="flex items-center justify-center gap-1">
                    <VolumeControl />

                    <div className="flex-1" />

                    <IconButton>
                        <SkipBack size={16} fill="currentColor" />
                    </IconButton>
                    <IconButton size="large" onClick={togglePlay}>
                        {playing ? (
                            <Pause size={22} fill="currentColor" />
                        ) : (
                            <Play size={22} fill="currentColor" />
                        )}
                    </IconButton>
                    <IconButton>
                        <SkipForward size={16} fill="currentColor" />
                    </IconButton>

                    <div className="flex-1" />

                    <IconButton onClick={openSettings}>
                        <Settings size={15} />
                    </IconButton>
                    <IconButton active={playlistOpen} onClick={togglePlaylist}>
                        <ListVideo size={15} />
                    </IconButton>
                </div>

                {/* 下排: 进度条 + 时间 */}
                <div className="flex items-center gap-3 mt-1">
                    <TimeDisplay position="current" />
                    <ProgressBar />
                    <TimeDisplay position="duration" />
                </div>
            </div>
        </div>
    );
}
