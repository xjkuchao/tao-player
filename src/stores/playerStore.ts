import { create } from "zustand";

interface PlayerState {
    playing: boolean;
    volume: number;
    muted: boolean;
    currentTime: number;
    duration: number;
    speed: number;

    togglePlay: () => void;
    setVolume: (volume: number) => void;
    toggleMute: () => void;
    setCurrentTime: (time: number) => void;
    setDuration: (duration: number) => void;
    setSpeed: (speed: number) => void;
}

export const usePlayerStore = create<PlayerState>((set) => ({
    playing: false,
    volume: 80,
    muted: false,
    currentTime: 0,
    duration: 0,
    speed: 1.0,

    togglePlay: () => set((s) => ({ playing: !s.playing })),
    setVolume: (volume) => set({ volume, muted: volume === 0 }),
    toggleMute: () => set((s) => ({ muted: !s.muted })),
    setCurrentTime: (time) => set({ currentTime: time }),
    setDuration: (duration) => set({ duration }),
    setSpeed: (speed) => set({ speed }),
}));
