import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";

import { usePlayerStore } from "../stores/playerStore";

const appWindow = getCurrentWindow();

interface TopBarProps {
    title?: string;
}

export function TopBar({ title }: TopBarProps) {
    const playing = usePlayerStore((s) => s.playing);

    return (
        <div
            className="absolute top-0 left-0 right-0 flex items-center justify-between
                        h-10 z-30"
            data-tauri-drag-region
        >
            {playing && title ? (
                <span
                    className="pl-4 text-sm text-white/70 truncate pointer-events-none
                               drop-shadow-[0_1px_2px_rgba(0,0,0,0.8)]"
                    data-tauri-drag-region
                >
                    {title}
                </span>
            ) : (
                <div data-tauri-drag-region className="flex-1" />
            )}

            <div className="flex items-stretch h-full">
                <button
                    className="flex items-center justify-center w-11
                               text-white/50
                               hover:text-white hover:bg-white/10
                               transition-colors"
                    onClick={() => appWindow.minimize()}
                >
                    <Minus size={14} />
                </button>
                <button
                    className="flex items-center justify-center w-11
                               text-white/50
                               hover:text-white hover:bg-white/10
                               transition-colors"
                    onClick={() => appWindow.toggleMaximize()}
                >
                    <Square size={11} />
                </button>
                <button
                    className="flex items-center justify-center w-11
                               text-white/50
                               hover:text-white hover:bg-red-500/80
                               transition-colors"
                    onClick={() => appWindow.close()}
                >
                    <X size={14} />
                </button>
            </div>
        </div>
    );
}
