import { AnimatePresence, motion } from "motion/react";
import { useAutoHide } from "../hooks/useAutoHide";
import { TopBar } from "./TopBar";
import { BottomBar } from "./BottomBar";

export function FloatingControls() {
    const { visible, onMouseEnter, onMouseLeave } = useAutoHide();

    return (
        <AnimatePresence>
            {visible && (
                <motion.div
                    className="absolute inset-0 z-20 pointer-events-none"
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    exit={{ opacity: 0 }}
                    transition={{ duration: 0.3 }}
                >
                    <div
                        className="pointer-events-auto"
                        onMouseEnter={onMouseEnter}
                        onMouseLeave={onMouseLeave}
                    >
                        <TopBar />
                    </div>
                    <div
                        className="pointer-events-auto"
                        onMouseEnter={onMouseEnter}
                        onMouseLeave={onMouseLeave}
                    >
                        <BottomBar />
                    </div>
                </motion.div>
            )}
        </AnimatePresence>
    );
}
