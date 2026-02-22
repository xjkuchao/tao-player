import { Volume2, VolumeX } from "lucide-react";
import * as Slider from "@radix-ui/react-slider";
import { usePlayerStore } from "../stores/playerStore";

export function VolumeControl() {
    const volume = usePlayerStore((s) => s.volume);
    const muted = usePlayerStore((s) => s.muted);
    const setVolume = usePlayerStore((s) => s.setVolume);
    const toggleMute = usePlayerStore((s) => s.toggleMute);

    const displayVolume = muted ? 0 : volume;

    return (
        <div className="flex items-center gap-2">
            <button
                className="flex items-center justify-center w-7 h-7
                           text-text-secondary hover:text-text-primary
                           transition-colors"
                onClick={toggleMute}
            >
                {displayVolume === 0 ? (
                    <VolumeX size={16} />
                ) : (
                    <Volume2 size={16} />
                )}
            </button>
            <Slider.Root
                className="group relative flex items-center w-20 h-5
                           cursor-pointer select-none touch-none"
                value={[displayVolume]}
                max={100}
                step={1}
                onValueChange={([v]) => setVolume(v)}
            >
                <Slider.Track className="relative grow h-[3px] rounded-full bg-progress-track">
                    <Slider.Range className="absolute h-full rounded-full bg-volume" />
                </Slider.Track>
                <Slider.Thumb
                    className="block w-2.5 h-2.5 rounded-full bg-volume
                               shadow-sm transition-transform
                               hover:scale-125 focus:outline-none"
                />
            </Slider.Root>
        </div>
    );
}
