interface SettingRowProps {
    label: string;
    description?: string;
    children: React.ReactNode;
}

export function SettingRow({ label, description, children }: SettingRowProps) {
    return (
        <div className="flex items-center justify-between gap-4 py-3 px-1">
            <div className="flex-1 min-w-0">
                <div className="text-[13px] text-white/90">{label}</div>
                {description && (
                    <div className="text-[11px] text-white/40 mt-0.5">{description}</div>
                )}
            </div>
            <div className="shrink-0">{children}</div>
        </div>
    );
}
