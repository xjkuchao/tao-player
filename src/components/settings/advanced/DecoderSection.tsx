import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect, SettingSwitch } from "../controls";

export function DecoderSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { decoder } = settings.advanced;

    const update = (patch: Partial<typeof decoder>) => {
        updateSettings({
            advanced: {
                ...settings.advanced,
                decoder: { ...decoder, ...patch },
            },
        });
    };

    const autoOpt = { value: "auto", label: t("settings.video.aspectAuto") };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.advanced.decoder.videoDecoder")}>
                <SettingSelect
                    value={decoder.video_decoder}
                    onValueChange={(v) => update({ video_decoder: v })}
                    options={[autoOpt]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.decoder.audioDecoder")}>
                <SettingSelect
                    value={decoder.audio_decoder}
                    onValueChange={(v) => update({ audio_decoder: v })}
                    options={[autoOpt]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.decoder.hwStrategy")}>
                <SettingSelect
                    value={decoder.hw_strategy}
                    onValueChange={(v) => update({ hw_strategy: v })}
                    options={[
                        {
                            value: "prefer-hw",
                            label: t("settings.advanced.decoder.hwPrefer"),
                        },
                        {
                            value: "software",
                            label: t("settings.advanced.decoder.hwSoftware"),
                        },
                        {
                            value: "force-hw",
                            label: t("settings.advanced.decoder.hwForce"),
                        },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.decoder.allowFrameDrop")}>
                <SettingSwitch
                    checked={decoder.allow_frame_drop}
                    onCheckedChange={(v) => update({ allow_frame_drop: v })}
                />
            </SettingRow>
        </div>
    );
}
