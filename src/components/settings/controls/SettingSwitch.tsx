import * as Switch from "@radix-ui/react-switch";

interface SettingSwitchProps {
    checked: boolean;
    onCheckedChange: (v: boolean) => void;
    disabled?: boolean;
}

export function SettingSwitch({ checked, onCheckedChange, disabled }: SettingSwitchProps) {
    return (
        <Switch.Root
            checked={checked}
            onCheckedChange={onCheckedChange}
            disabled={disabled}
            className="w-9 h-5 rounded-full relative
                       bg-white/[0.12] data-[state=checked]:bg-blue-500
                       transition-colors outline-none
                       disabled:opacity-40 disabled:cursor-not-allowed"
        >
            <Switch.Thumb
                className="block w-3.5 h-3.5 rounded-full bg-white shadow
                           translate-x-[3px] data-[state=checked]:translate-x-[19px]
                           transition-transform"
            />
        </Switch.Root>
    );
}
