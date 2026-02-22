import { useCallback, useEffect, useRef, useState } from "react";

const HIDE_DELAY_MS = 3000;

export function useAutoHide() {
    const [visible, setVisible] = useState(true);
    const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const lockedRef = useRef(false);

    const resetTimer = useCallback(() => {
        if (timerRef.current) clearTimeout(timerRef.current);
        setVisible(true);
        if (!lockedRef.current) {
            timerRef.current = setTimeout(
                () => setVisible(false),
                HIDE_DELAY_MS
            );
        }
    }, []);

    const onMouseEnter = useCallback(() => {
        lockedRef.current = true;
        if (timerRef.current) clearTimeout(timerRef.current);
        setVisible(true);
    }, []);

    const onMouseLeave = useCallback(() => {
        lockedRef.current = false;
        resetTimer();
    }, [resetTimer]);

    useEffect(() => {
        const handleMouseMove = () => resetTimer();
        window.addEventListener("mousemove", handleMouseMove);
        resetTimer();
        return () => {
            window.removeEventListener("mousemove", handleMouseMove);
            if (timerRef.current) clearTimeout(timerRef.current);
        };
    }, [resetTimer]);

    return { visible, onMouseEnter, onMouseLeave };
}
