import { create } from "zustand";

interface UiState {
    playlistOpen: boolean;
    commandPaletteOpen: boolean;
    controlsVisible: boolean;

    togglePlaylist: () => void;
    setPlaylistOpen: (open: boolean) => void;
    setCommandPaletteOpen: (open: boolean) => void;
    toggleCommandPalette: () => void;
    setControlsVisible: (visible: boolean) => void;
}

export const useUiStore = create<UiState>((set) => ({
    playlistOpen: false,
    commandPaletteOpen: false,
    controlsVisible: true,

    togglePlaylist: () => set((s) => ({ playlistOpen: !s.playlistOpen })),
    setPlaylistOpen: (open) => set({ playlistOpen: open }),
    setCommandPaletteOpen: (open) => set({ commandPaletteOpen: open }),
    toggleCommandPalette: () =>
        set((s) => ({ commandPaletteOpen: !s.commandPaletteOpen })),
    setControlsVisible: (visible) => set({ controlsVisible: visible }),
}));
