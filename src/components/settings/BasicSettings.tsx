import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import * as Dialog from "@radix-ui/react-dialog";
import { X } from "lucide-react";

import { useSettingsStore } from "../../stores/settingsStore";

import { BasicSettingsSidebar, type SettingsCategory } from "./BasicSettingsSidebar";
import {
    AudioSection,
    GeneralSection,
    PlaybackSection,
    ShortcutSection,
    SubtitleSection,
    VideoSection,
} from "./sections";

const SECTION_MAP: Record<SettingsCategory, React.FC> = {
    general: GeneralSection,
    playback: PlaybackSection,
    video: VideoSection,
    audio: AudioSection,
    subtitle: SubtitleSection,
    shortcuts: ShortcutSection,
};

export function BasicSettings() {
    const { t } = useTranslation();
    const open = useSettingsStore((s) => s.settingsOpen);
    const close = useSettingsStore((s) => s.closeSettings);
    const loadSettings = useSettingsStore((s) => s.loadSettings);
    const saveSettings = useSettingsStore((s) => s.saveSettings);
    const dirty = useSettingsStore((s) => s.dirty);
    const openAdvanced = useSettingsStore((s) => s.openAdvanced);

    const [category, setCategory] = useState<SettingsCategory>("general");

    useEffect(() => {
        if (open) {
            loadSettings();
        }
    }, [open, loadSettings]);

    const handleSave = async () => {
        await saveSettings();
        close();
    };

    const ActiveSection = SECTION_MAP[category];

    return (
        <Dialog.Root open={open} onOpenChange={(v) => !v && close()}>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-40 bg-black/60 backdrop-blur-sm" />
                <Dialog.Content
                    className="fixed z-50 top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2
                               w-[680px] h-[480px] flex flex-col
                               rounded-xl bg-neutral-900/95 backdrop-blur-xl
                               border border-white/[0.08]
                               shadow-[0_16px_64px_rgba(0,0,0,0.6)]
                               outline-none"
                >
                    {/* 标题栏 */}
                    <div className="flex items-center justify-between px-5 py-3 border-b border-white/[0.06]">
                        <Dialog.Title className="text-[14px] font-medium text-white/90">
                            {t("settings.title")}
                        </Dialog.Title>
                        <Dialog.Close asChild>
                            <button className="p-1 rounded hover:bg-white/10 text-white/40 hover:text-white transition-colors">
                                <X size={16} />
                            </button>
                        </Dialog.Close>
                    </div>

                    {/* 主体 */}
                    <div className="flex flex-1 min-h-0">
                        <BasicSettingsSidebar active={category} onSelect={setCategory} />
                        <div className="flex-1 overflow-y-auto px-5 py-3">
                            <ActiveSection />
                        </div>
                    </div>

                    {/* 底部栏 */}
                    <div className="flex items-center justify-between px-5 py-3 border-t border-white/[0.06]">
                        <button
                            onClick={openAdvanced}
                            className="text-[12px] text-white/40 hover:text-white/70 transition-colors"
                        >
                            {t("settings.advancedSettings")}
                        </button>
                        <div className="flex gap-2">
                            <button
                                onClick={close}
                                className="h-7 px-4 rounded-md text-[12px] text-white/60
                                           hover:bg-white/[0.06] transition-colors"
                            >
                                {t("settings.cancel")}
                            </button>
                            <button
                                onClick={handleSave}
                                disabled={!dirty}
                                className="h-7 px-4 rounded-md text-[12px] text-white
                                           bg-blue-600 hover:bg-blue-500
                                           disabled:opacity-40 disabled:cursor-not-allowed
                                           transition-colors"
                            >
                                {t("settings.save")}
                            </button>
                        </div>
                    </div>
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}
