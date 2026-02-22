import * as CM from "@radix-ui/react-context-menu";
import { ChevronRight, Check } from "lucide-react";
import { useTranslation } from "react-i18next";

function MenuLabel({ children }: { children: React.ReactNode }) {
    return <span className="flex-1">{children}</span>;
}

function Shortcut({ children }: { children: React.ReactNode }) {
    return (
        <span className="ml-auto pl-6 text-text-muted text-[11px]">
            {children}
        </span>
    );
}

function MenuItem({
    children,
    shortcut,
}: {
    children: React.ReactNode;
    shortcut?: string;
}) {
    return (
        <CM.Item
            className="flex items-center h-8 px-3 text-sm text-text-primary
                       rounded-md outline-none cursor-default
                       data-[highlighted]:bg-menu-hover data-[highlighted]:text-white
                       transition-colors"
        >
            <MenuLabel>{children}</MenuLabel>
            {shortcut && <Shortcut>{shortcut}</Shortcut>}
        </CM.Item>
    );
}

function CheckItem({
    children,
    checked,
}: {
    children: React.ReactNode;
    checked: boolean;
}) {
    return (
        <CM.CheckboxItem
            className="flex items-center h-8 px-3 text-sm text-text-primary
                       rounded-md outline-none cursor-default
                       data-[highlighted]:bg-menu-hover data-[highlighted]:text-white
                       transition-colors"
            checked={checked}
        >
            <div className="w-4 mr-1 flex items-center justify-center">
                <CM.ItemIndicator>
                    <Check size={12} />
                </CM.ItemIndicator>
            </div>
            <MenuLabel>{children}</MenuLabel>
        </CM.CheckboxItem>
    );
}

function SubMenu({
    label,
    children,
}: {
    label: string;
    children: React.ReactNode;
}) {
    return (
        <CM.Sub>
            <CM.SubTrigger
                className="flex items-center h-8 px-3 text-sm text-text-primary
                           rounded-md outline-none cursor-default
                           data-[highlighted]:bg-menu-hover data-[highlighted]:text-white
                           data-[state=open]:bg-menu-hover
                           transition-colors"
            >
                <MenuLabel>{label}</MenuLabel>
                <ChevronRight size={12} className="ml-auto text-text-muted" />
            </CM.SubTrigger>
            <CM.Portal>
                <CM.SubContent
                    className="min-w-[180px] p-1.5 rounded-lg
                               bg-menu-bg backdrop-blur-xl
                               border border-border
                               shadow-xl shadow-black/40
                               animate-in fade-in slide-in-from-left-1 duration-150"
                    sideOffset={4}
                >
                    {children}
                </CM.SubContent>
            </CM.Portal>
        </CM.Sub>
    );
}

function Separator() {
    return <CM.Separator className="h-px my-1 mx-2 bg-border" />;
}

export function PlayerContextMenu({ children }: { children: React.ReactNode }) {
    const { t } = useTranslation();

    return (
        <CM.Root>
            <CM.Trigger className="w-full h-full" asChild>
                {children}
            </CM.Trigger>
            <CM.Portal>
                <CM.Content
                    className="min-w-[220px] p-1.5 rounded-lg
                               bg-menu-bg backdrop-blur-xl
                               border border-border
                               shadow-xl shadow-black/40
                               animate-in fade-in zoom-in-95 duration-150"
                >
                    <MenuItem shortcut="Ctrl+O">
                        {t("contextMenu.openFile")}
                    </MenuItem>
                    <MenuItem shortcut="Ctrl+U">
                        {t("contextMenu.openUrl")}
                    </MenuItem>
                    <Separator />
                    <MenuItem shortcut={t("shortcut.space")}>
                        {t("contextMenu.playPause")}
                    </MenuItem>
                    <MenuItem shortcut="PgUp">
                        {t("contextMenu.previous")}
                    </MenuItem>
                    <MenuItem shortcut="PgDn">{t("contextMenu.next")}</MenuItem>
                    <Separator />
                    <SubMenu label={t("contextMenu.subtitle")}>
                        <MenuItem>{t("contextMenu.loadSubtitle")}</MenuItem>
                        <Separator />
                        <CheckItem checked={true}>
                            {t("contextMenu.noSubtitle")}
                        </CheckItem>
                    </SubMenu>
                    <SubMenu label={t("contextMenu.audioTrack")}>
                        <CheckItem checked={true}>
                            {t("contextMenu.defaultTrack")}
                        </CheckItem>
                    </SubMenu>
                    <SubMenu label={t("contextMenu.video")}>
                        <MenuItem>{t("contextMenu.screenshot")}</MenuItem>
                        <Separator />
                        <SubMenu label={t("contextMenu.aspectRatio")}>
                            <CheckItem checked={true}>
                                {t("contextMenu.aspectAuto")}
                            </CheckItem>
                            <CheckItem checked={false}>4:3</CheckItem>
                            <CheckItem checked={false}>16:9</CheckItem>
                            <CheckItem checked={false}>21:9</CheckItem>
                        </SubMenu>
                    </SubMenu>
                    <Separator />
                    <SubMenu label={t("contextMenu.speed")}>
                        <CheckItem checked={false}>0.5x</CheckItem>
                        <CheckItem checked={false}>0.75x</CheckItem>
                        <CheckItem checked={true}>1.0x</CheckItem>
                        <CheckItem checked={false}>1.25x</CheckItem>
                        <CheckItem checked={false}>1.5x</CheckItem>
                        <CheckItem checked={false}>2.0x</CheckItem>
                    </SubMenu>
                    <SubMenu label={t("contextMenu.loopMode")}>
                        <CheckItem checked={true}>
                            {t("contextMenu.loopSequential")}
                        </CheckItem>
                        <CheckItem checked={false}>
                            {t("contextMenu.loopSingle")}
                        </CheckItem>
                        <CheckItem checked={false}>
                            {t("contextMenu.loopList")}
                        </CheckItem>
                        <CheckItem checked={false}>
                            {t("contextMenu.loopShuffle")}
                        </CheckItem>
                    </SubMenu>
                    <Separator />
                    <MenuItem shortcut="Enter">
                        {t("contextMenu.fullscreen")}
                    </MenuItem>
                    <MenuItem shortcut="Ctrl+T">
                        {t("contextMenu.alwaysOnTop")}
                    </MenuItem>
                    <Separator />
                    <MenuItem shortcut="Ctrl+,">
                        {t("contextMenu.settings")}
                    </MenuItem>
                    <MenuItem>{t("contextMenu.about")}</MenuItem>
                </CM.Content>
            </CM.Portal>
        </CM.Root>
    );
}
