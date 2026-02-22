import { useCallback, useEffect, useRef, useState } from "react";

import { usePlayerStore } from "../stores/playerStore";

const HIDE_DELAY_MS = 3000;

export function useAutoHide() {
    const playing = usePlayerStore((s) => s.playing);
    const [visible, setVisible] = useState(true);
    const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const hoveringRef = useRef(false);

    const clearTimer = useCallback(() => {
        if (timerRef.current) {
            clearTimeout(timerRef.current);
            timerRef.current = null;
        }
    }, []);

    const scheduleHide = useCallback(() => {
        clearTimer();
        timerRef.current = setTimeout(() => setVisible(false), HIDE_DELAY_MS);
    }, [clearTimer]);

    // 未播放时始终显示; 播放中延时隐藏
    useEffect(() => {
        if (!playing) {
            clearTimer();
            setVisible(true);
        } else if (!hoveringRef.current) {
            scheduleHide();
        }
    }, [playing, clearTimer, scheduleHide]);

    // 鼠标在窗口内移动时: 播放中短暂显示后再隐藏
    useEffect(() => {
        if (!playing) return;

        const handleMouseMove = () => {
            if (!hoveringRef.current) {
                setVisible(true);
                scheduleHide();
            }
        };

        window.addEventListener("mousemove", handleMouseMove);
        return () => window.removeEventListener("mousemove", handleMouseMove);
    }, [playing, scheduleHide]);

    // 鼠标进入控制栏区域: 锁定显示
    const onMouseEnter = useCallback(() => {
        hoveringRef.current = true;
        clearTimer();
        setVisible(true);
    }, [clearTimer]);

    // 鼠标离开控制栏区域: 播放中则延时隐藏
    const onMouseLeave = useCallback(() => {
        hoveringRef.current = false;
        if (playing) {
            scheduleHide();
        }
    }, [playing, scheduleHide]);

    useEffect(() => {
        return () => clearTimer();
    }, [clearTimer]);

    return { visible, onMouseEnter, onMouseLeave };
}
