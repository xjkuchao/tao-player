import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";

interface GeneralSettings {
    language: string;
    theme: string;
    check_updates: boolean;
}

interface PlaybackSettings {
    default_volume: number;
    auto_play: boolean;
    resume_position: boolean;
    loop_mode: string;
    default_speed: number;
}

interface VideoSettings {
    hw_accel: boolean;
    aspect_ratio: string;
    screenshot_path: string;
}

interface AudioSettings {
    output_device: string;
    normalize: boolean;
    volume_boost: number;
}

interface SubtitleSettings {
    auto_load: boolean;
    encoding: string;
    font: string;
    font_size: number;
    color: string;
}

interface ShortcutSettings {
    bindings: Record<string, string>;
}

interface DecoderSettings {
    video_decoder: string;
    audio_decoder: string;
    hw_strategy: string;
    allow_frame_drop: boolean;
}

interface FilterSettings {
    deinterlace: string;
    sharpen: number;
    denoise: number;
}

interface RenderSettings {
    backend: string;
    color_space: string;
    scale_algorithm: string;
}

interface NetworkSettings {
    buffer_size_kb: number;
    timeout_seconds: number;
    proxy: string;
    user_agent: string;
}

interface CacheSettings {
    memory_limit_mb: number;
    disk_cache_path: string;
    disk_cache_limit_mb: number;
}

interface PerformanceSettings {
    decode_threads: number;
    gpu_selection: string;
    frame_drop_policy: string;
    preload_frames: number;
}

interface AdvancedSettings {
    decoder: DecoderSettings;
    filter: FilterSettings;
    render: RenderSettings;
    network: NetworkSettings;
    cache: CacheSettings;
    performance: PerformanceSettings;
}

export interface AppSettings {
    general: GeneralSettings;
    playback: PlaybackSettings;
    video: VideoSettings;
    audio: AudioSettings;
    subtitle: SubtitleSettings;
    shortcuts: ShortcutSettings;
    advanced: AdvancedSettings;
}

interface SettingsStoreState {
    settings: AppSettings | null;
    loaded: boolean;
    loading: boolean;
    dirty: boolean;
    settingsOpen: boolean;
    advancedOpen: boolean;

    openSettings: () => void;
    closeSettings: () => void;
    openAdvanced: () => void;
    closeAdvanced: () => void;
    loadSettings: () => Promise<void>;
    updateSettings: (patch: Partial<AppSettings>) => void;
    saveSettings: () => Promise<void>;
    resetSettings: () => Promise<void>;
    exportConfig: (path: string) => Promise<void>;
    importConfig: (path: string) => Promise<void>;
}

const defaultSettings: AppSettings = {
    general: { language: "zh-CN", theme: "dark", check_updates: true },
    playback: {
        default_volume: 80,
        auto_play: false,
        resume_position: true,
        loop_mode: "sequential",
        default_speed: 1.0,
    },
    video: {
        hw_accel: true,
        aspect_ratio: "auto",
        screenshot_path: "screenshots",
    },
    audio: { output_device: "default", normalize: false, volume_boost: 100 },
    subtitle: {
        auto_load: true,
        encoding: "auto",
        font: "default",
        font_size: 24,
        color: "#ffffff",
    },
    shortcuts: { bindings: {} },
    advanced: {
        decoder: {
            video_decoder: "auto",
            audio_decoder: "auto",
            hw_strategy: "prefer-hw",
            allow_frame_drop: true,
        },
        filter: { deinterlace: "auto", sharpen: 0, denoise: 0 },
        render: {
            backend: "auto",
            color_space: "auto",
            scale_algorithm: "auto",
        },
        network: {
            buffer_size_kb: 4096,
            timeout_seconds: 30,
            proxy: "",
            user_agent: "TaoPlayer/0.1",
        },
        cache: {
            memory_limit_mb: 256,
            disk_cache_path: "",
            disk_cache_limit_mb: 1024,
        },
        performance: {
            decode_threads: 0,
            gpu_selection: "auto",
            frame_drop_policy: "auto",
            preload_frames: 8,
        },
    },
};

function extractSettings(full: Record<string, unknown>): AppSettings {
    const s = full as unknown as AppSettings & Record<string, unknown>;
    return {
        general: s.general,
        playback: s.playback,
        video: s.video,
        audio: s.audio,
        subtitle: s.subtitle,
        shortcuts: s.shortcuts,
        advanced: s.advanced,
    };
}

export const useSettingsStore = create<SettingsStoreState>((set, get) => ({
    settings: null,
    loaded: false,
    loading: false,
    dirty: false,
    settingsOpen: false,
    advancedOpen: false,

    openSettings: () => set({ settingsOpen: true }),
    closeSettings: () => set({ settingsOpen: false }),
    openAdvanced: () => set({ advancedOpen: true }),
    closeAdvanced: () => set({ advancedOpen: false }),

    loadSettings: async () => {
        if (get().loading) return;
        set({ loading: true });
        try {
            const full = await invoke<Record<string, unknown>>("get_settings");
            set({
                settings: extractSettings(full),
                loaded: true,
                dirty: false,
            });
        } catch {
            set({ settings: { ...defaultSettings }, loaded: true });
        } finally {
            set({ loading: false });
        }
    },

    updateSettings: (patch) => {
        const current = get().settings;
        if (!current) return;
        set({
            settings: { ...current, ...patch },
            dirty: true,
        });
    },

    saveSettings: async () => {
        const s = get().settings;
        if (!s) return;
        try {
            await invoke("save_settings", { settings: s });
            set({ dirty: false });
        } catch (e) {
            console.error("保存设置失败:", e);
        }
    },

    resetSettings: async () => {
        try {
            const full = await invoke<Record<string, unknown>>("reset_settings");
            set({ settings: extractSettings(full), dirty: false });
        } catch (e) {
            console.error("重置设置失败:", e);
        }
    },

    exportConfig: async (path: string) => {
        try {
            await invoke("export_config", { path });
        } catch (e) {
            console.error("导出配置失败:", e);
        }
    },

    importConfig: async (path: string) => {
        try {
            const full = await invoke<Record<string, unknown>>("import_config", { path });
            set({ settings: extractSettings(full), dirty: false });
        } catch (e) {
            console.error("导入配置失败:", e);
        }
    },
}));
