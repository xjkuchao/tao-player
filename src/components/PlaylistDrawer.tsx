import { useTranslation } from "react-i18next";
import { Plus, X } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";

import { PlaylistItem } from "./PlaylistItem";

interface PlaylistDrawerProps {
    open: boolean;
    onClose: () => void;
}

const MOCK_PLAYLIST = [
    { name: "Big Buck Bunny.mp4", duration: "00:09:56" },
    { name: "Sintel.mkv", duration: "00:14:48" },
    { name: "Tears of Steel.mp4", duration: "00:12:14" },
    { name: "Elephant's Dream.avi", duration: "00:10:54" },
];

export function PlaylistDrawer({ open, onClose }: PlaylistDrawerProps) {
    const { t } = useTranslation();

    return (
        <AnimatePresence>
            {open && (
                <motion.div
                    className="absolute top-0 right-0 bottom-0 z-30
                               w-80 flex flex-col
                               bg-bg-surface backdrop-blur-xl
                               border-l border-border"
                    initial={{ x: "100%" }}
                    animate={{ x: 0 }}
                    exit={{ x: "100%" }}
                    transition={{ type: "spring", damping: 25, stiffness: 300 }}
                >
                    <div className="flex items-center justify-between px-4 h-12 shrink-0">
                        <span className="text-sm font-medium text-text-primary">
                            {t("playlist.title")}
                        </span>
                        <button
                            className="flex items-center justify-center w-7 h-7
                                       rounded-md text-text-secondary
                                       hover:text-text-primary hover:bg-bg-hover
                                       transition-colors"
                            onClick={onClose}
                        >
                            <X size={14} />
                        </button>
                    </div>

                    <div className="flex-1 overflow-y-auto px-2 py-1">
                        {MOCK_PLAYLIST.map((item, i) => (
                            <PlaylistItem
                                key={i}
                                index={i + 1}
                                name={item.name}
                                duration={item.duration}
                                active={i === 0}
                            />
                        ))}
                    </div>

                    <div className="shrink-0 px-4 py-3 border-t border-border">
                        <button
                            className="flex items-center justify-center gap-2 w-full
                                       py-2 rounded-lg text-sm
                                       text-text-secondary
                                       hover:text-text-primary hover:bg-bg-hover
                                       transition-colors"
                        >
                            <Plus size={14} />
                            {t("playlist.addFile")}
                        </button>
                    </div>
                </motion.div>
            )}
        </AnimatePresence>
    );
}
