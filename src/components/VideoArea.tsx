import { Play } from "lucide-react";
import { useTranslation } from "react-i18next";

export function VideoArea() {
    const { t } = useTranslation();

    return (
        <div className="flex items-center justify-center w-full h-full bg-bg-primary">
            <div className="flex flex-col items-center gap-4 opacity-[0.07] select-none pointer-events-none">
                <Play size={80} strokeWidth={1} />
                <span className="text-2xl font-light tracking-widest">
                    {t("app.name")}
                </span>
            </div>
        </div>
    );
}
