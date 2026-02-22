import { useTranslation } from "react-i18next";

import { type AppSettings, useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect, SettingSlider, SettingSwitch } from "../controls";

export function PlaybackSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { playback } = settings;

    const update = (patch: Partial<AppSettings["playback"]>) => {
        updateSettings({ playback: { ...playback, ...patch } });
    };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.playback.defaultVolume")}>
                <SettingSlider
                    value={playback.default_volume}
                    onValueChange={(v) => update({ default_volume: v })}
                    max={100}
                    suffix="%"
                />
            </SettingRow>
            <SettingRow label={t("settings.playback.autoPlay")}>
                <SettingSwitch
                    checked={playback.auto_play}
                    onCheckedChange={(v) => update({ auto_play: v })}
                />
            </SettingRow>
            <SettingRow label={t("settings.playback.resumePosition")}>
                <SettingSwitch
                    checked={playback.resume_position}
                    onCheckedChange={(v) => update({ resume_position: v })}
                />
            </SettingRow>
            <SettingRow label={t("settings.playback.loopMode")}>
                <SettingSelect
                    value={playback.loop_mode}
                    onValueChange={(v) => update({ loop_mode: v })}
                    options={[
                        {
                            value: "sequential",
                            label: t("settings.playback.loopSequential"),
                        },
                        {
                            value: "single",
                            label: t("settings.playback.loopSingle"),
                        },
                        {
                            value: "list",
                            label: t("settings.playback.loopList"),
                        },
                        {
                            value: "shuffle",
                            label: t("settings.playback.loopShuffle"),
                        },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.playback.defaultSpeed")}>
                <SettingSelect
                    value={String(playback.default_speed)}
                    onValueChange={(v) => update({ default_speed: parseFloat(v) })}
                    options={[
                        { value: "0.5", label: "0.5x" },
                        { value: "0.75", label: "0.75x" },
                        { value: "1", label: "1.0x" },
                        { value: "1.25", label: "1.25x" },
                        { value: "1.5", label: "1.5x" },
                        { value: "2", label: "2.0x" },
                    ]}
                />
            </SettingRow>
        </div>
    );
}
