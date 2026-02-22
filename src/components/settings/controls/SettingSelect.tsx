import * as Select from "@radix-ui/react-select";
import { Check, ChevronDown } from "lucide-react";

interface SettingSelectProps {
    value: string;
    onValueChange: (v: string) => void;
    options: { value: string; label: string }[];
    placeholder?: string;
}

export function SettingSelect({ value, onValueChange, options, placeholder }: SettingSelectProps) {
    return (
        <Select.Root value={value} onValueChange={onValueChange}>
            <Select.Trigger
                className="inline-flex items-center justify-between gap-2 h-8 px-3
                           min-w-[140px] rounded-md text-[13px] text-white/85
                           bg-white/[0.06] border border-white/[0.08]
                           hover:bg-white/[0.1] transition-colors
                           outline-none data-[placeholder]:text-white/40"
            >
                <Select.Value placeholder={placeholder} />
                <Select.Icon>
                    <ChevronDown size={12} className="text-white/40" />
                </Select.Icon>
            </Select.Trigger>

            <Select.Portal>
                <Select.Content
                    className="overflow-hidden rounded-lg
                               bg-neutral-900/95 backdrop-blur-xl
                               border border-white/[0.08]
                               shadow-[0_8px_40px_rgba(0,0,0,0.55)]"
                    position="popper"
                    sideOffset={4}
                >
                    <Select.Viewport className="p-1">
                        {options.map((opt) => (
                            <Select.Item
                                key={opt.value}
                                value={opt.value}
                                className="flex items-center h-8 px-3 pr-8 text-[13px]
                                           text-white/85 rounded outline-none cursor-default
                                           select-none relative
                                           data-[highlighted]:bg-white/10
                                           data-[highlighted]:text-white
                                           transition-colors"
                            >
                                <Select.ItemText>{opt.label}</Select.ItemText>
                                <Select.ItemIndicator className="absolute right-2">
                                    <Check size={12} />
                                </Select.ItemIndicator>
                            </Select.Item>
                        ))}
                    </Select.Viewport>
                </Select.Content>
            </Select.Portal>
        </Select.Root>
    );
}
