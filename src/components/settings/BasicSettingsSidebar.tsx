import { useTranslation } from "react-i18next";
import { Keyboard, Monitor, Play, Settings, Subtitles, Volume2 } from "lucide-react";

export type SettingsCategory =
    | "general"
    | "playback"
    | "video"
    | "audio"
    | "subtitle"
    | "shortcuts";

const CATEGORIES: {
    id: SettingsCategory;
    icon: React.ElementType;
    labelKey: string;
}[] = [
    { id: "general", icon: Settings, labelKey: "settings.categories.general" },
    { id: "playback", icon: Play, labelKey: "settings.categories.playback" },
    { id: "video", icon: Monitor, labelKey: "settings.categories.video" },
    { id: "audio", icon: Volume2, labelKey: "settings.categories.audio" },
    {
        id: "subtitle",
        icon: Subtitles,
        labelKey: "settings.categories.subtitle",
    },
    {
        id: "shortcuts",
        icon: Keyboard,
        labelKey: "settings.categories.shortcuts",
    },
];

interface BasicSettingsSidebarProps {
    active: SettingsCategory;
    onSelect: (cat: SettingsCategory) => void;
}

export function BasicSettingsSidebar({ active, onSelect }: BasicSettingsSidebarProps) {
    const { t } = useTranslation();

    return (
        <nav className="w-[160px] shrink-0 py-2 pr-2 border-r border-white/[0.06]">
            {CATEGORIES.map(({ id, icon: Icon, labelKey }) => (
                <button
                    key={id}
                    onClick={() => onSelect(id)}
                    className={`w-full flex items-center gap-2.5 px-3 py-2 rounded-md
                        text-[13px] transition-colors cursor-default
                        ${
                            active === id
                                ? "bg-white/10 text-white"
                                : "text-white/60 hover:text-white/80 hover:bg-white/[0.04]"
                        }`}
                >
                    <Icon size={15} />
                    <span>{t(labelKey)}</span>
                </button>
            ))}
        </nav>
    );
}
