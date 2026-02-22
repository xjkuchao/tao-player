import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingInput, SettingRow, SettingSlider } from "../controls";

export function NetworkSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { network } = settings.advanced;

    const update = (patch: Partial<typeof network>) => {
        updateSettings({
            advanced: {
                ...settings.advanced,
                network: { ...network, ...patch },
            },
        });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.advanced.network.bufferSize")}>
                <SettingSlider
                    value={network.buffer_size_kb}
                    onValueChange={(v) => update({ buffer_size_kb: v })}
                    min={512}
                    max={32768}
                    step={512}
                    suffix="KB"
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.network.timeout")}>
                <SettingSlider
                    value={network.timeout_seconds}
                    onValueChange={(v) => update({ timeout_seconds: v })}
                    min={5}
                    max={120}
                    suffix="s"
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.network.proxy")}>
                <SettingInput
                    value={network.proxy}
                    onValueChange={(v) => update({ proxy: v })}
                    placeholder="socks5://127.0.0.1:1080"
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.network.userAgent")}>
                <SettingInput
                    value={network.user_agent}
                    onValueChange={(v) => update({ user_agent: v })}
                    placeholder="TaoPlayer/0.1"
                />
            </SettingRow>
        </div>
    );
}
