import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingInput, SettingRow } from "../controls";

const SHORTCUT_KEYS = [
    "play_pause",
    "seek_backward",
    "seek_forward",
    "volume_up",
    "volume_down",
    "previous",
    "next",
    "fullscreen",
    "open_file",
    "open_url",
    "always_on_top",
    "command_palette",
    "settings",
] as const;

export function ShortcutSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { shortcuts } = settings;

    const updateBinding = (key: string, value: string) => {
        updateSettings({
            shortcuts: {
                bindings: { ...shortcuts.bindings, [key]: value },
            },
        });
    };

    return (
        <div className="space-y-1">
            {SHORTCUT_KEYS.map((key) => (
                <SettingRow key={key} label={t(`settings.shortcuts.${key}`)}>
                    <SettingInput
                        value={shortcuts.bindings[key] ?? ""}
                        onValueChange={(v) => updateBinding(key, v)}
                        placeholder="..."
                    />
                </SettingRow>
            ))}
        </div>
    );
}
