interface SettingInputProps {
    value: string;
    onValueChange: (v: string) => void;
    placeholder?: string;
    type?: "text" | "number";
}

export function SettingInput({
    value,
    onValueChange,
    placeholder,
    type = "text",
}: SettingInputProps) {
    return (
        <input
            type={type}
            value={value}
            onChange={(e) => onValueChange(e.target.value)}
            placeholder={placeholder}
            className="h-8 px-3 min-w-[140px] rounded-md text-[13px] text-white/85
                       bg-white/[0.06] border border-white/[0.08]
                       hover:bg-white/[0.1] focus:bg-white/[0.1]
                       focus:border-blue-500/50
                       placeholder:text-white/30
                       outline-none transition-colors"
        />
    );
}
