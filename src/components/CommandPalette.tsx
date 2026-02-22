import { useCallback, useEffect, useMemo, useState } from "react";
import * as Dialog from "@radix-ui/react-dialog";
import { AnimatePresence, motion } from "motion/react";
import {
    Search,
    FolderOpen,
    Play,
    Maximize2,
    Gauge,
    Captions,
    Pin,
    Repeat,
    ListVideo,
    Link,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { useUiStore } from "../stores/uiStore";

interface Command {
    id: string;
    icon: React.ReactNode;
    labelKey: string;
    shortcut?: string;
}

const COMMANDS: Command[] = [
    {
        id: "open-file",
        icon: <FolderOpen size={16} />,
        labelKey: "commandPalette.openFile",
        shortcut: "Ctrl+O",
    },
    {
        id: "open-url",
        icon: <Link size={16} />,
        labelKey: "commandPalette.openUrl",
        shortcut: "Ctrl+U",
    },
    {
        id: "play-pause",
        icon: <Play size={16} />,
        labelKey: "commandPalette.playPause",
    },
    {
        id: "fullscreen",
        icon: <Maximize2 size={16} />,
        labelKey: "commandPalette.fullscreen",
        shortcut: "Enter",
    },
    {
        id: "speed",
        icon: <Gauge size={16} />,
        labelKey: "commandPalette.speed",
    },
    {
        id: "subtitle",
        icon: <Captions size={16} />,
        labelKey: "commandPalette.subtitle",
    },
    {
        id: "always-on-top",
        icon: <Pin size={16} />,
        labelKey: "commandPalette.alwaysOnTop",
        shortcut: "Ctrl+T",
    },
    {
        id: "loop-mode",
        icon: <Repeat size={16} />,
        labelKey: "commandPalette.loopMode",
    },
    {
        id: "playlist",
        icon: <ListVideo size={16} />,
        labelKey: "commandPalette.playlist",
    },
];

export function CommandPalette() {
    const { t } = useTranslation();
    const open = useUiStore((s) => s.commandPaletteOpen);
    const setOpen = useUiStore((s) => s.setCommandPaletteOpen);
    const [query, setQuery] = useState("");
    const [selectedIndex, setSelectedIndex] = useState(0);

    const filtered = useMemo(() => {
        if (!query) return COMMANDS;
        const q = query.toLowerCase();
        return COMMANDS.filter((c) => t(c.labelKey).toLowerCase().includes(q));
    }, [query, t]);

    useEffect(() => {
        setSelectedIndex(0);
    }, [query]);

    const handleOpenChange = useCallback(
        (v: boolean) => {
            setOpen(v);
            if (!v) setQuery("");
        },
        [setOpen]
    );

    const handleKeyDown = useCallback(
        (e: React.KeyboardEvent) => {
            if (e.key === "ArrowDown") {
                e.preventDefault();
                setSelectedIndex((i) => Math.min(i + 1, filtered.length - 1));
            } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setSelectedIndex((i) => Math.max(i - 1, 0));
            }
        },
        [filtered.length]
    );

    useEffect(() => {
        const handler = (e: KeyboardEvent) => {
            if ((e.ctrlKey || e.metaKey) && e.key === "k") {
                e.preventDefault();
                handleOpenChange(!open);
            }
        };
        window.addEventListener("keydown", handler);
        return () => window.removeEventListener("keydown", handler);
    }, [open, handleOpenChange]);

    return (
        <Dialog.Root open={open} onOpenChange={handleOpenChange}>
            <AnimatePresence>
                {open && (
                    <Dialog.Portal forceMount>
                        <Dialog.Overlay asChild>
                            <motion.div
                                className="fixed inset-0 z-50 bg-overlay"
                                initial={{ opacity: 0 }}
                                animate={{ opacity: 1 }}
                                exit={{ opacity: 0 }}
                                transition={{ duration: 0.15 }}
                            />
                        </Dialog.Overlay>
                        <Dialog.Content asChild>
                            <motion.div
                                className="fixed left-1/2 top-[20%] z-50
                                           w-[480px] max-h-[400px]
                                           -translate-x-1/2
                                           rounded-xl overflow-hidden
                                           bg-menu-bg backdrop-blur-xl
                                           border border-border
                                           shadow-2xl shadow-black/50
                                           flex flex-col"
                                initial={{ opacity: 0, y: -10, scale: 0.98 }}
                                animate={{ opacity: 1, y: 0, scale: 1 }}
                                exit={{ opacity: 0, y: -10, scale: 0.98 }}
                                transition={{ duration: 0.15 }}
                                onKeyDown={handleKeyDown}
                            >
                                <div className="flex items-center gap-3 px-4 h-12 border-b border-border">
                                    <Search
                                        size={16}
                                        className="text-text-muted shrink-0"
                                    />
                                    <Dialog.Title className="sr-only">
                                        {t("commandPalette.title")}
                                    </Dialog.Title>
                                    <input
                                        className="flex-1 bg-transparent text-sm text-text-primary
                                                   placeholder:text-text-muted
                                                   outline-none"
                                        placeholder={t(
                                            "commandPalette.placeholder"
                                        )}
                                        value={query}
                                        onChange={(e) =>
                                            setQuery(e.target.value)
                                        }
                                        autoFocus
                                    />
                                    <kbd
                                        className="text-[10px] text-text-muted
                                                   px-1.5 py-0.5 rounded
                                                   bg-bg-hover border border-border"
                                    >
                                        ESC
                                    </kbd>
                                </div>

                                <div className="flex-1 overflow-y-auto p-1.5">
                                    {filtered.length === 0 ? (
                                        <div className="flex items-center justify-center h-16 text-sm text-text-muted">
                                            {t("commandPalette.noResults")}
                                        </div>
                                    ) : (
                                        filtered.map((cmd, i) => (
                                            <div
                                                key={cmd.id}
                                                className={`flex items-center gap-3 h-9 px-3
                                                            rounded-md cursor-default text-sm
                                                            transition-colors
                                                            ${i === selectedIndex ? "bg-menu-hover text-white" : "text-text-primary hover:bg-bg-hover"}`}
                                                onMouseEnter={() =>
                                                    setSelectedIndex(i)
                                                }
                                            >
                                                <span className="text-text-secondary shrink-0">
                                                    {cmd.icon}
                                                </span>
                                                <span className="flex-1">
                                                    {t(cmd.labelKey)}
                                                </span>
                                                {cmd.shortcut && (
                                                    <span className="text-[11px] text-text-muted">
                                                        {cmd.shortcut}
                                                    </span>
                                                )}
                                            </div>
                                        ))
                                    )}
                                </div>
                            </motion.div>
                        </Dialog.Content>
                    </Dialog.Portal>
                )}
            </AnimatePresence>
        </Dialog.Root>
    );
}
