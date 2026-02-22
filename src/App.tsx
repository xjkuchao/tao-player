import { VideoArea } from "./components/VideoArea";
import { FloatingControls } from "./components/FloatingControls";
import { PlaylistDrawer } from "./components/PlaylistDrawer";
import { PlayerContextMenu } from "./components/ContextMenu";
import { CommandPalette } from "./components/CommandPalette";
import { useUiStore } from "./stores/uiStore";

function App() {
    const playlistOpen = useUiStore((s) => s.playlistOpen);
    const setPlaylistOpen = useUiStore((s) => s.setPlaylistOpen);

    return (
        <PlayerContextMenu>
            <div className="relative w-full h-full bg-bg-primary">
                <VideoArea />

                <FloatingControls />

                <PlaylistDrawer
                    open={playlistOpen}
                    onClose={() => setPlaylistOpen(false)}
                />

                <CommandPalette />
            </div>
        </PlayerContextMenu>
    );
}

export default App;
