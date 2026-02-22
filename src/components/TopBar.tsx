import { Minus, Square, X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useTranslation } from "react-i18next";

const appWindow = getCurrentWindow();

export function TopBar() {
    const { t } = useTranslation();

    return (
        <div
            className="absolute top-0 left-0 right-0 flex items-center justify-between
                        px-4 h-12
                        bg-gradient-to-b from-black/60 to-transparent"
            data-tauri-drag-region
        >
            <span
                className="text-sm text-text-secondary truncate pointer-events-none"
                data-tauri-drag-region
            >
                {t("topBar.noFile")}
            </span>

            <div className="flex items-center gap-1">
                <button
                    className="flex items-center justify-center w-8 h-8
                               rounded-md text-text-secondary
                               hover:text-text-primary hover:bg-bg-hover
                               transition-colors"
                    onClick={() => appWindow.minimize()}
                >
                    <Minus size={14} />
                </button>
                <button
                    className="flex items-center justify-center w-8 h-8
                               rounded-md text-text-secondary
                               hover:text-text-primary hover:bg-bg-hover
                               transition-colors"
                    onClick={() => appWindow.toggleMaximize()}
                >
                    <Square size={12} />
                </button>
                <button
                    className="flex items-center justify-center w-8 h-8
                               rounded-md text-text-secondary
                               hover:text-text-primary hover:bg-red-500/80
                               transition-colors"
                    onClick={() => appWindow.close()}
                >
                    <X size={14} />
                </button>
            </div>
        </div>
    );
}
