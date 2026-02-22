import { useTranslation } from "react-i18next";
import * as CM from "@radix-ui/react-context-menu";
import { Check, ChevronRight } from "lucide-react";

import { usePlayerStore } from "../stores/playerStore";
import { useSettingsStore } from "../stores/settingsStore";

const menuContentClass = `min-w-[240px] py-2 px-1.5 rounded-lg
    bg-neutral-900/95 backdrop-blur-xl
    border border-white/[0.08]
    shadow-[0_8px_40px_rgba(0,0,0,0.55)]`;

const menuItemClass = `flex items-center py-2 px-4 text-[13px] text-white/85
    rounded outline-none cursor-default select-none
    data-[highlighted]:bg-white/10 data-[highlighted]:text-white
    transition-colors`;

function Shortcut({ children }: { children: React.ReactNode }) {
    return <span className="ml-auto pl-8 text-[11px] text-white/30">{children}</span>;
}

function MenuItem({
    children,
    shortcut,
    onClick,
}: {
    children: React.ReactNode;
    shortcut?: string;
    onClick?: () => void;
}) {
    return (
        <CM.Item className={menuItemClass} onSelect={onClick}>
            <span className="flex-1">{children}</span>
            {shortcut && <Shortcut>{shortcut}</Shortcut>}
        </CM.Item>
    );
}

function CheckItem({
    children,
    checked,
    onCheckedChange,
}: {
    children: React.ReactNode;
    checked: boolean;
    onCheckedChange?: () => void;
}) {
    return (
        <CM.CheckboxItem className={menuItemClass} checked={checked} onSelect={onCheckedChange}>
            <div className="w-4 mr-1 flex items-center justify-center shrink-0">
                <CM.ItemIndicator>
                    <Check size={11} strokeWidth={2.5} />
                </CM.ItemIndicator>
            </div>
            <span className="flex-1">{children}</span>
        </CM.CheckboxItem>
    );
}

function SubMenu({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <CM.Sub>
            <CM.SubTrigger className={`${menuItemClass} data-[state=open]:bg-white/10`}>
                <span className="flex-1">{label}</span>
                <ChevronRight size={11} className="ml-auto text-white/25" />
            </CM.SubTrigger>
            <CM.Portal>
                <CM.SubContent className={menuContentClass} sideOffset={6} alignOffset={-4}>
                    {children}
                </CM.SubContent>
            </CM.Portal>
        </CM.Sub>
    );
}

function Separator() {
    return <CM.Separator className="h-px my-1.5 mx-2.5 bg-white/[0.12]" />;
}

export function PlayerContextMenu({ children }: { children: React.ReactNode }) {
    const { t } = useTranslation();
    const speed = usePlayerStore((s) => s.speed);
    const setSpeed = usePlayerStore((s) => s.setSpeed);
    const openSettings = useSettingsStore((s) => s.openSettings);

    const speeds = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];

    return (
        <CM.Root>
            <CM.Trigger className="w-full h-full" asChild>
                {children}
            </CM.Trigger>
            <CM.Portal>
                <CM.Content className={menuContentClass}>
                    <MenuItem shortcut="Ctrl+O">{t("contextMenu.openFile")}</MenuItem>
                    <MenuItem shortcut="Ctrl+U">{t("contextMenu.openUrl")}</MenuItem>
                    <Separator />
                    <MenuItem shortcut={t("shortcut.space")}>{t("contextMenu.playPause")}</MenuItem>
                    <Separator />
                    <SubMenu label={t("contextMenu.subtitle")}>
                        <MenuItem>{t("contextMenu.loadSubtitle")}</MenuItem>
                        <Separator />
                        <CheckItem checked={true}>{t("contextMenu.noSubtitle")}</CheckItem>
                    </SubMenu>
                    <SubMenu label={t("contextMenu.audioTrack")}>
                        <CheckItem checked={true}>{t("contextMenu.defaultTrack")}</CheckItem>
                    </SubMenu>
                    <SubMenu label={t("contextMenu.speed")}>
                        {speeds.map((s) => (
                            <CheckItem
                                key={s}
                                checked={speed === s}
                                onCheckedChange={() => setSpeed(s)}
                            >
                                {s}x
                            </CheckItem>
                        ))}
                    </SubMenu>
                    <Separator />
                    <MenuItem shortcut="Enter">{t("contextMenu.fullscreen")}</MenuItem>
                    <MenuItem shortcut="Ctrl+T">{t("contextMenu.alwaysOnTop")}</MenuItem>
                    <Separator />
                    <MenuItem shortcut="Ctrl+," onClick={openSettings}>
                        {t("contextMenu.settings")}
                    </MenuItem>
                    <MenuItem>{t("contextMenu.about")}</MenuItem>
                </CM.Content>
            </CM.Portal>
        </CM.Root>
    );
}
