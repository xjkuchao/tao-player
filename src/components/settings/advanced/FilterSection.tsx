import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect, SettingSlider } from "../controls";

export function FilterSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { filter } = settings.advanced;

    const update = (patch: Partial<typeof filter>) => {
        updateSettings({
            advanced: {
                ...settings.advanced,
                filter: { ...filter, ...patch },
            },
        });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.advanced.filter.deinterlace")}>
                <SettingSelect
                    value={filter.deinterlace}
                    onValueChange={(v) => update({ deinterlace: v })}
                    options={[
                        {
                            value: "auto",
                            label: t("settings.video.aspectAuto"),
                        },
                        { value: "off", label: "Off" },
                        { value: "bob", label: "Bob" },
                        { value: "yadif", label: "Yadif" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.filter.sharpen")}>
                <SettingSlider
                    value={filter.sharpen}
                    onValueChange={(v) => update({ sharpen: v })}
                    min={0}
                    max={100}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.filter.denoise")}>
                <SettingSlider
                    value={filter.denoise}
                    onValueChange={(v) => update({ denoise: v })}
                    min={0}
                    max={100}
                />
            </SettingRow>
        </div>
    );
}
