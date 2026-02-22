import { useTranslation } from "react-i18next";

import { type AppSettings, useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect, SettingSlider, SettingSwitch } from "../controls";

export function AudioSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { audio } = settings;

    const update = (patch: Partial<AppSettings["audio"]>) => {
        updateSettings({ audio: { ...audio, ...patch } });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.audio.outputDevice")}>
                <SettingSelect
                    value={audio.output_device}
                    onValueChange={(v) => update({ output_device: v })}
                    options={[
                        {
                            value: "default",
                            label: t("settings.audio.deviceDefault"),
                        },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.audio.volumeBoost")}>
                <SettingSlider
                    value={audio.volume_boost}
                    onValueChange={(v) => update({ volume_boost: v })}
                    min={100}
                    max={300}
                    suffix="%"
                />
            </SettingRow>
            <SettingRow label={t("settings.audio.normalize")}>
                <SettingSwitch
                    checked={audio.normalize}
                    onCheckedChange={(v) => update({ normalize: v })}
                />
            </SettingRow>
        </div>
    );
}
