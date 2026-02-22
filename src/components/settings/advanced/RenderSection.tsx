import { useTranslation } from "react-i18next";

import { useSettingsStore } from "../../../stores/settingsStore";
import { SettingRow, SettingSelect } from "../controls";

export function RenderSection() {
    const { t } = useTranslation();
    const settings = useSettingsStore((s) => s.settings);
    const updateSettings = useSettingsStore((s) => s.updateSettings);
    if (!settings) return null;

    const { render } = settings.advanced;

    const update = (patch: Partial<typeof render>) => {
        updateSettings({
            advanced: {
                ...settings.advanced,
                render: { ...render, ...patch },
            },
        });
    };

    const autoOpt = { value: "auto", label: t("settings.video.aspectAuto") };

    return (
        <div className="space-y-1">
            <SettingRow label={t("settings.advanced.render.backend")}>
                <SettingSelect
                    value={render.backend}
                    onValueChange={(v) => update({ backend: v })}
                    options={[
                        autoOpt,
                        { value: "d3d11", label: "Direct3D 11" },
                        { value: "vulkan", label: "Vulkan" },
                        { value: "opengl", label: "OpenGL" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.render.colorSpace")}>
                <SettingSelect
                    value={render.color_space}
                    onValueChange={(v) => update({ color_space: v })}
                    options={[
                        autoOpt,
                        { value: "bt709", label: "BT.709" },
                        { value: "bt2020", label: "BT.2020" },
                    ]}
                />
            </SettingRow>
            <SettingRow label={t("settings.advanced.render.scaleAlgorithm")}>
                <SettingSelect
                    value={render.scale_algorithm}
                    onValueChange={(v) => update({ scale_algorithm: v })}
                    options={[
                        autoOpt,
                        { value: "bilinear", label: "Bilinear" },
                        { value: "bicubic", label: "Bicubic" },
                        { value: "lanczos", label: "Lanczos" },
                        { value: "spline", label: "Spline" },
                    ]}
                />
            </SettingRow>
        </div>
    );
}
