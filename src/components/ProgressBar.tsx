import * as Slider from "@radix-ui/react-slider";

export function ProgressBar() {
    return (
        <Slider.Root
            className="group relative flex items-center w-full h-5 cursor-pointer select-none touch-none"
            defaultValue={[0]}
            max={100}
            step={0.1}
        >
            <Slider.Track
                className="relative grow h-[3px] group-hover:h-[5px]
                           rounded-full bg-progress-track transition-all"
            >
                <Slider.Range className="absolute h-full rounded-full bg-progress-played" />
            </Slider.Track>
            <Slider.Thumb
                className="block w-3 h-3 rounded-full bg-white
                           opacity-0 group-hover:opacity-100
                           shadow-md transition-opacity
                           focus:outline-none"
            />
        </Slider.Root>
    );
}
