import * as Slider from "@radix-ui/react-slider";

interface SettingSliderProps {
    value: number;
    onValueChange: (v: number) => void;
    min?: number;
    max?: number;
    step?: number;
    suffix?: string;
}

export function SettingSlider({
    value,
    onValueChange,
    min = 0,
    max = 100,
    step = 1,
    suffix = "",
}: SettingSliderProps) {
    return (
        <div className="flex items-center gap-3">
            <Slider.Root
                value={[value]}
                onValueChange={([v]) => onValueChange(v)}
                min={min}
                max={max}
                step={step}
                className="relative flex items-center select-none touch-none
                           w-[120px] h-5"
            >
                <Slider.Track className="relative grow h-1 rounded-full bg-white/[0.12]">
                    <Slider.Range className="absolute h-full rounded-full bg-blue-500" />
                </Slider.Track>
                <Slider.Thumb
                    className="block w-3.5 h-3.5 rounded-full bg-white shadow
                               hover:bg-white/90 transition-colors outline-none"
                />
            </Slider.Root>
            <span className="text-[11px] text-white/50 tabular-nums w-10 text-right">
                {value}
                {suffix}
            </span>
        </div>
    );
}
