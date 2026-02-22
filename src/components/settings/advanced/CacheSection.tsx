import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingInput, SettingRow, SettingSlider } from "../controls";

export function CacheSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { cache } = settings.advanced;

    const update = (patch: Partial<typeof cache>) => {
        updateSettings({
            advanced: {
                ...settings.advanced,
                cache: { ...cache, ...patch },
            },
        });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.advanced.cache.memoryLimit")}>
                <SettingSlider
                    value={cache.memory_limit_mb}
                    onValueChange={(v) => update({ memory_limit_mb: v })}
                    min={64}
                    max={2048}
                    step={64}
                    suffix="MB"
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.cache.diskCachePath")}>
                <SettingInput
                    value={cache.disk_cache_path}
                    onValueChange={(v) => update({ disk_cache_path: v })}
                    placeholder=""
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.cache.diskCacheLimit")}>
                <SettingSlider
                    value={cache.disk_cache_limit_mb}
                    onValueChange={(v) => update({ disk_cache_limit_mb: v })}
                    min={0}
                    max={8192}
                    step={256}
                    suffix="MB"
                />
            </SettingRow>
        </div>
    );
}
