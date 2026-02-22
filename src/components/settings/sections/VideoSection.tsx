import { useTranslation } from "react-i18next";

import { type AppSettings, useSettingsStore } from "../../../stores/settingsStore";
import { SettingInput, SettingRow, SettingSelect, SettingSwitch } from "../controls";

export function VideoSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { video } = settings;

    const update = (patch: Partial<AppSettings["video"]>) => {
        updateSettings({ video: { ...video, ...patch } });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.video.hwAccel")}>
                <SettingSwitch
                    checked={video.hw_accel}
                    onCheckedChange={(v) => update({ hw_accel: v })}
                />
            </SettingRow>
            <SettingRow label={t("settings.video.aspectRatio")}>
                <SettingSelect
                    value={video.aspect_ratio}
                    onValueChange={(v) => update({ aspect_ratio: v })}
                    options={[
                        {
                            value: "auto",
                            label: t("settings.video.aspectAuto"),
                        },
                        { value: "4:3", label: "4:3" },
                        { value: "16:9", label: "16:9" },
                        { value: "21:9", label: "21:9" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.video.screenshotPath")}>
                <SettingInput
                    value={video.screenshot_path}
                    onValueChange={(v) => update({ screenshot_path: v })}
                    placeholder="screenshots"
                />
            </SettingRow>
        </div>
    );
}
