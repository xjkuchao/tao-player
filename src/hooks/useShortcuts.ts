import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { usePlayerStore } from "../stores/playerStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useUiStore } from "../stores/uiStore";

type ActionHandler = () => void;

function buildActionMap(): Record<string, ActionHandler> {
    const playerState = usePlayerStore.getState();
    const settingsState = useSettingsStore.getState();
    const uiState = useUiStore.getState();

    return {
        play_pause: () => playerState.togglePlay(),
        seek_backward: () => playerState.setCurrentTime(Math.max(0, playerState.currentTime - 5)),
        seek_forward: () => playerState.setCurrentTime(playerState.currentTime + 5),
        volume_up: () => playerState.setVolume(Math.min(100, playerState.volume + 5)),
        volume_down: () => playerState.setVolume(Math.max(0, playerState.volume - 5)),
        previous: () => {},
        next: () => {},
        fullscreen: async () => {
            const win = getCurrentWindow();
            const isFullscreen = await win.isFullscreen();
            await win.setFullscreen(!isFullscreen);
        },
        open_file: () => {},
        open_url: () => {},
        always_on_top: async () => {
            const win = getCurrentWindow();
            const isOnTop = await win.isAlwaysOnTop();
            await win.setAlwaysOnTop(!isOnTop);
        },
        command_palette: () => uiState.toggleCommandPalette(),
        settings: () => settingsState.openSettings(),
    };
}

function normalizeKey(e: KeyboardEvent): string {
    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey) parts.push("Shift");

    let key = e.key;
    const keyMap: Record<string, string> = {
        " ": "Space",
        ArrowLeft: "ArrowLeft",
        ArrowRight: "ArrowRight",
        ArrowUp: "ArrowUp",
        ArrowDown: "ArrowDown",
        PageUp: "PageUp",
        PageDown: "PageDown",
        Enter: "Enter",
        Escape: "Escape",
    };

    if (keyMap[key] !== undefined) {
        key = keyMap[key];
    } else if (key.length === 1) {
        key = key.toUpperCase();
    }

    if (!["Control", "Alt", "Shift", "Meta"].includes(e.key)) {
        parts.push(key);
    }

    return parts.join("+");
}

const DEFAULT_BINDINGS: Record<string, string> = {
    play_pause: "Space",
    seek_backward: "ArrowLeft",
    seek_forward: "ArrowRight",
    volume_up: "ArrowUp",
    volume_down: "ArrowDown",
    previous: "PageUp",
    next: "PageDown",
    fullscreen: "Enter",
    open_file: "Ctrl+O",
    open_url: "Ctrl+U",
    always_on_top: "Ctrl+T",
    command_palette: "Ctrl+K",
    settings: "Ctrl+,",
};

export function useShortcuts() {
    useEffect(() => {
        const handler = (e: KeyboardEvent) => {
            const tag = (e.target as HTMLElement)?.tagName;
            if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
                return;
            }

            const settingsState = useSettingsStore.getState();
            if (settingsState.settingsOpen || settingsState.advancedOpen) {
                return;
            }

            const pressed = normalizeKey(e);
            const bindings = settingsState.settings?.shortcuts.bindings ?? DEFAULT_BINDINGS;

            const reverseMap: Record<string, string> = {};
            for (const [action, shortcut] of Object.entries(bindings)) {
                reverseMap[shortcut] = action;
            }
            for (const [action, shortcut] of Object.entries(DEFAULT_BINDINGS)) {
                if (!reverseMap[shortcut]) {
                    reverseMap[shortcut] = action;
                }
            }

            const action = reverseMap[pressed];
            if (action) {
                e.preventDefault();
                const actions = buildActionMap();
                actions[action]?.();
            }
        };

        window.addEventListener("keydown", handler);
        return () => window.removeEventListener("keydown", handler);
    }, []);
}
