import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect, SettingSlider } from "../controls";

export function PerformanceSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { performance } = settings.advanced;

    const update = (patch: Partial<typeof performance>) => {
        updateSettings({
            advanced: {
                ...settings.advanced,
                performance: { ...performance, ...patch },
            },
        });
    };

    const autoOpt = { value: "auto", label: t("settings.video.aspectAuto") };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.advanced.performance.decodeThreads")}>
                <SettingSlider
                    value={performance.decode_threads}
                    onValueChange={(v) => update({ decode_threads: v })}
                    min={0}
                    max={32}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.performance.gpuSelection")}>
                <SettingSelect
                    value={performance.gpu_selection}
                    onValueChange={(v) => update({ gpu_selection: v })}
                    options={[autoOpt]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.performance.frameDropPolicy")}>
                <SettingSelect
                    value={performance.frame_drop_policy}
                    onValueChange={(v) => update({ frame_drop_policy: v })}
                    options={[
                        autoOpt,
                        { value: "never", label: "Never" },
                        { value: "always", label: "Always" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.performance.preloadFrames")}>
                <SettingSlider
                    value={performance.preload_frames}
                    onValueChange={(v) => update({ preload_frames: v })}
                    min={1}
                    max={32}
                />
            </SettingRow>
        </div>
    );
}
