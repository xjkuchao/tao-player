import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import * as Dialog from "@radix-ui/react-dialog";
import { open as openFileDialog, save as saveFileDialog } from "@tauri-apps/plugin-dialog";
import { ChevronRight, Search, X } from "lucide-react";

import { useSettingsStore } from "../../stores/settingsStore";

import {
    CacheSection,
    DecoderSection,
    FilterSection,
    NetworkSection,
    PerformanceSection,
    RenderSection,
} from "./advanced";

type AdvancedCategory = "decoder" | "filter" | "render" | "network" | "cache" | "performance";

interface CategoryDef {
    id: AdvancedCategory;
    labelKey: string;
    component: React.FC;
    searchableKeys: string[];
}

const CATEGORIES: CategoryDef[] = [
    {
        id: "decoder",
        labelKey: "settings.advanced.categories.decoder",
        component: DecoderSection,
        searchableKeys: [
            "settings.advanced.decoder.videoDecoder",
            "settings.advanced.decoder.audioDecoder",
            "settings.advanced.decoder.hwStrategy",
            "settings.advanced.decoder.allowFrameDrop",
        ],
    },
    {
        id: "filter",
        labelKey: "settings.advanced.categories.filter",
        component: FilterSection,
        searchableKeys: [
            "settings.advanced.filter.deinterlace",
            "settings.advanced.filter.sharpen",
            "settings.advanced.filter.denoise",
        ],
    },
    {
        id: "render",
        labelKey: "settings.advanced.categories.render",
        component: RenderSection,
        searchableKeys: [
            "settings.advanced.render.backend",
            "settings.advanced.render.colorSpace",
            "settings.advanced.render.scaleAlgorithm",
        ],
    },
    {
        id: "network",
        labelKey: "settings.advanced.categories.network",
        component: NetworkSection,
        searchableKeys: [
            "settings.advanced.network.bufferSize",
            "settings.advanced.network.timeout",
            "settings.advanced.network.proxy",
            "settings.advanced.network.userAgent",
        ],
    },
    {
        id: "cache",
        labelKey: "settings.advanced.categories.cache",
        component: CacheSection,
        searchableKeys: [
            "settings.advanced.cache.memoryLimit",
            "settings.advanced.cache.diskCachePath",
            "settings.advanced.cache.diskCacheLimit",
        ],
    },
    {
        id: "performance",
        labelKey: "settings.advanced.categories.performance",
        component: PerformanceSection,
        searchableKeys: [
            "settings.advanced.performance.decodeThreads",
            "settings.advanced.performance.gpuSelection",
            "settings.advanced.performance.frameDropPolicy",
            "settings.advanced.performance.preloadFrames",
        ],
    },
];

export function AdvancedSettings() {
    const { t } = useTranslation();
    const open = useSettingsStore((s) => s.advancedOpen);
    const close = useSettingsStore((s) => s.closeAdvanced);
    const loadSettings = useSettingsStore((s) => s.loadSettings);
    const saveSettings = useSettingsStore((s) => s.saveSettings);
    const resetSettings = useSettingsStore((s) => s.resetSettings);
    const exportConfig = useSettingsStore((s) => s.exportConfig);
    const importConfig = useSettingsStore((s) => s.importConfig);
    const dirty = useSettingsStore((s) => s.dirty);

    const [active, setActive] = useState<AdvancedCategory>("decoder");
    const [search, setSearch] = useState("");

    useEffect(() => {
        if (open) loadSettings();
    }, [open, loadSettings]);

    const filteredCategories = useMemo(() => {
        if (!search.trim()) return CATEGORIES;
        const q = search.toLowerCase();
        return CATEGORIES.filter((cat) => {
            const label = t(cat.labelKey).toLowerCase();
            if (label.includes(q)) return true;
            return cat.searchableKeys.some((k) => t(k).toLowerCase().includes(q));
        });
    }, [search, t]);

    useEffect(() => {
        if (filteredCategories.length > 0 && !filteredCategories.find((c) => c.id === active)) {
            setActive(filteredCategories[0].id);
        }
    }, [filteredCategories, active]);

    const activeDef = CATEGORIES.find((c) => c.id === active);
    const ActiveSection = activeDef?.component;

    const handleSave = async () => {
        await saveSettings();
        close();
    };

    const handleImport = async () => {
        try {
            const path = await openFileDialog({
                filters: [{ name: "TOML", extensions: ["toml"] }],
            });
            if (path) await importConfig(path as string);
        } catch {
            // 用户取消
        }
    };

    const handleExport = async () => {
        try {
            const path = await saveFileDialog({
                defaultPath: "tao-player-config.toml",
                filters: [{ name: "TOML", extensions: ["toml"] }],
            });
            if (path) await exportConfig(path);
        } catch {
            // 用户取消
        }
    };

    return (
        <Dialog.Root open={open} onOpenChange={(v) => !v && close()}>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm" />
                <Dialog.Content
                    className="fixed z-[60] top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2
                               w-[900px] h-[600px] flex flex-col
                               rounded-xl bg-neutral-900/95 backdrop-blur-xl
                               border border-white/[0.08]
                               shadow-[0_16px_64px_rgba(0,0,0,0.6)]
                               outline-none"
                >
                    {/* 标题栏 + 搜索 */}
                    <div className="flex items-center gap-3 px-5 py-3 border-b border-white/[0.06]">
                        <Dialog.Title className="text-[14px] font-medium text-white/90 shrink-0">
                            {t("settings.advanced.title")}
                        </Dialog.Title>
                        <div
                            className="flex-1 flex items-center gap-2 h-7 px-3 rounded-md
                                        bg-white/[0.06] border border-white/[0.08]"
                        >
                            <Search size={13} className="text-white/30 shrink-0" />
                            <input
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder={t("settings.searchPlaceholder")}
                                className="flex-1 bg-transparent text-[13px] text-white/85
                                           placeholder:text-white/30 outline-none"
                            />
                        </div>
                        <Dialog.Close asChild>
                            <button className="p-1 rounded hover:bg-white/10 text-white/40 hover:text-white transition-colors">
                                <X size={16} />
                            </button>
                        </Dialog.Close>
                    </div>

                    {/* 主体 */}
                    <div className="flex flex-1 min-h-0">
                        {/* 左侧树形导航 */}
                        <nav className="w-[180px] shrink-0 py-2 pr-2 border-r border-white/[0.06] overflow-y-auto">
                            {filteredCategories.map((cat) => (
                                <button
                                    key={cat.id}
                                    onClick={() => setActive(cat.id)}
                                    className={`w-full flex items-center gap-2 px-3 py-2 rounded-md
                                        text-[13px] transition-colors cursor-default
                                        ${
                                            active === cat.id
                                                ? "bg-white/10 text-white"
                                                : "text-white/60 hover:text-white/80 hover:bg-white/[0.04]"
                                        }`}
                                >
                                    <ChevronRight
                                        size={12}
                                        className={`transition-transform ${
                                            active === cat.id ? "rotate-90" : ""
                                        }`}
                                    />
                                    <span>{t(cat.labelKey)}</span>
                                </button>
                            ))}
                        </nav>

                        {/* 右侧设置内容 */}
                        <div className="flex-1 overflow-y-auto px-5 py-3">
                            {ActiveSection && <ActiveSection />}
                        </div>
                    </div>

                    {/* 底部工具栏 */}
                    <div className="flex items-center justify-between px-5 py-3 border-t border-white/[0.06]">
                        <div className="flex gap-2">
                            <button
                                onClick={handleImport}
                                className="h-7 px-3 rounded-md text-[12px] text-white/50
                                           hover:bg-white/[0.06] transition-colors"
                            >
                                {t("settings.import")}
                            </button>
                            <button
                                onClick={handleExport}
                                className="h-7 px-3 rounded-md text-[12px] text-white/50
                                           hover:bg-white/[0.06] transition-colors"
                            >
                                {t("settings.export")}
                            </button>
                        </div>
                        <div className="flex gap-2">
                            <button
                                onClick={resetSettings}
                                className="h-7 px-3 rounded-md text-[12px] text-white/50
                                           hover:bg-white/[0.06] transition-colors"
                            >
                                {t("settings.reset")}
                            </button>
                            <button
                                onClick={handleSave}
                                disabled={!dirty}
                                className="h-7 px-4 rounded-md text-[12px] text-white
                                           bg-blue-600 hover:bg-blue-500
                                           disabled:opacity-40 disabled:cursor-not-allowed
                                           transition-colors"
                            >
                                {t("settings.confirm")}
                            </button>
                        </div>
                    </div>
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}
