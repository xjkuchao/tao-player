import { AnimatePresence, motion } from "motion/react";

import { useAutoHide } from "../hooks/useAutoHide";

import { BottomBar } from "./BottomBar";
import { TopBar } from "./TopBar";

export function FloatingControls() {
    const { visible, onMouseEnter, onMouseLeave } = useAutoHide();

    return (
        <>
            {/* TopBar 始终渲染, 不随控制栏隐藏 */}
            <TopBar />

            {/* 控制栏随播放状态和鼠标悬停显示/隐藏 */}
            <AnimatePresence>
                {visible && (
                    <motion.div
                        className="pointer-events-auto"
                        initial={{ opacity: 0, y: 10 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: 10 }}
                        transition={{ duration: 0.25, ease: "easeOut" }}
                        onMouseEnter={onMouseEnter}
                        onMouseLeave={onMouseLeave}
                    >
                        <BottomBar />
                    </motion.div>
                )}
            </AnimatePresence>
        </>
    );
}
