import { useTranslation } from "react-i18next";

import { type AppSettings, useSettingsStore } from "../../../stores/settingsStore";
import { SettingInput, SettingRow, SettingSelect, SettingSlider, SettingSwitch } from "../controls";

export function SubtitleSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { subtitle } = settings;

    const update = (patch: Partial<AppSettings["subtitle"]>) => {
        updateSettings({ subtitle: { ...subtitle, ...patch } });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.subtitle.autoLoad")}>
                <SettingSwitch
                    checked={subtitle.auto_load}
                    onCheckedChange={(v) => update({ auto_load: v })}
                />
            </SettingRow>
            <SettingRow label={t("settings.subtitle.encoding")}>
                <SettingSelect
                    value={subtitle.encoding}
                    onValueChange={(v) => update({ encoding: v })}
                    options={[
                        {
                            value: "auto",
                            label: t("settings.subtitle.encodingAuto"),
                        },
                        { value: "utf-8", label: "UTF-8" },
                        { value: "gbk", label: "GBK" },
                        { value: "big5", label: "Big5" },
                        { value: "shift_jis", label: "Shift_JIS" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.subtitle.font")}>
                <SettingInput
                    value={subtitle.font}
                    onValueChange={(v) => update({ font: v })}
                    placeholder="default"
                />
            </SettingRow>
            <SettingRow label={t("settings.subtitle.fontSize")}>
                <SettingSlider
                    value={subtitle.font_size}
                    onValueChange={(v) => update({ font_size: v })}
                    min={12}
                    max={72}
                    suffix="px"
                />
            </SettingRow>
            <SettingRow label={t("settings.subtitle.color")}>
                <SettingInput
                    value={subtitle.color}
                    onValueChange={(v) => update({ color: v })}
                    placeholder="#ffffff"
                />
            </SettingRow>
        </div>
    );
}
