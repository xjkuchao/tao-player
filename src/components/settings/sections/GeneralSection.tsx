import { useTranslation } from "react-i18next";

import { type AppSettings, useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect, SettingSwitch } from "../controls";

export function GeneralSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { general } = settings;

    const update = (patch: Partial<AppSettings["general"]>) => {
        updateSettings({ general: { ...general, ...patch } });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.general.language")}>
                <SettingSelect
                    value={general.language}
                    onValueChange={(v) => update({ language: v })}
                    options={[
                        { value: "zh-CN", label: "简体中文" },
                        { value: "en-US", label: "English" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.general.theme")}>
                <SettingSelect
                    value={general.theme}
                    onValueChange={(v) => update({ theme: v })}
                    options={[
                        {
                            value: "dark",
                            label: t("settings.general.themeDark"),
                        },
                        {
                            value: "light",
                            label: t("settings.general.themeLight"),
                        },
                        {
                            value: "system",
                            label: t("settings.general.themeSystem"),
                        },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.general.checkUpdates")}>
                <SettingSwitch
                    checked={general.check_updates}
                    onCheckedChange={(v) => update({ check_updates: v })}
                />
            </SettingRow>
        </div>
    );
}
