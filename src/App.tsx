import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { CommandPalette } from "./components/CommandPalette";
import { PlayerContextMenu } from "./components/ContextMenu";
import { FloatingControls } from "./components/FloatingControls";
import { PlaylistDrawer } from "./components/PlaylistDrawer";
import { AdvancedSettings } from "./components/settings/AdvancedSettings";
import { BasicSettings } from "./components/settings/BasicSettings";
import { VideoArea } from "./components/VideoArea";
import { useShortcuts } from "./hooks/useShortcuts";
import { useUiStore } from "./stores/uiStore";

function App() {
    const playlistOpen = useUiStore((s) => s.playlistOpen);
    const setPlaylistOpen = useUiStore((s) => s.setPlaylistOpen);

    useEffect(() => {
        getCurrentWindow().show();
    }, []);

    useShortcuts();

    return (
        <PlayerContextMenu>
            <div className="relative w-full h-full bg-bg-primary">
                <VideoArea />

                <FloatingControls />

                <PlaylistDrawer open={playlistOpen} onClose={() => setPlaylistOpen(false)} />

                <CommandPalette />
                <BasicSettings />
                <AdvancedSettings />
            </div>
        </PlayerContextMenu>
    );
}

export default App;
