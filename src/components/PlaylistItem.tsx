interface PlaylistItemProps {
    index: number;
    name: string;
    duration: string;
    active?: boolean;
}

export function PlaylistItem({
    index,
    name,
    duration,
    active,
}: PlaylistItemProps) {
    return (
        <div
            className={`flex items-center gap-3 px-3 py-2 cursor-pointer
                        rounded-md transition-colors
                        hover:bg-bg-hover
                        ${active ? "border-l-2 border-accent bg-bg-hover" : "border-l-2 border-transparent"}`}
        >
            <span className="text-xs text-text-muted w-5 text-right shrink-0 tabular-nums">
                {index}
            </span>
            <span className="text-sm text-text-primary truncate flex-1">
                {name}
            </span>
            <span className="text-xs text-text-muted shrink-0 tabular-nums">
                {duration}
            </span>
        </div>
    );
}
