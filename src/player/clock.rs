use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// 音频主时钟, 线程安全
/// 以音频回调为时间参考, 视频帧对齐此时钟
pub struct MediaClock {
    state: Mutex<AudioState>,
    paused: AtomicBool,
    volume: AtomicU32,
    muted: AtomicBool,
    start_time: Instant,
}

struct AudioState {
    pts_us: i64,
    update_time: Option<Instant>,
}

impl MediaClock {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(AudioState {
                pts_us: 0,
                update_time: None,
            }),
            paused: AtomicBool::new(false),
            volume: AtomicU32::new(f32::to_bits(1.0)),
            muted: AtomicBool::new(false),
            start_time: Instant::now(),
        }
    }

    /// 音频回调线程调用: 更新时钟 PTS (微秒)
    pub fn update_audio_pts(&self, pts_us: i64) {
        if let Ok(mut state) = self.state.lock() {
            state.pts_us = pts_us;
            state.update_time = Some(Instant::now());
        }
    }

    /// 获取当前播放时间 (微秒)
    pub fn current_time_us(&self) -> i64 {
        if self.paused.load(Ordering::Relaxed) {
            return self.state.lock().map(|s| s.pts_us).unwrap_or(0);
        }
        if let Ok(state) = self.state.lock() {
            if let Some(update_time) = state.update_time {
                let elapsed = Instant::now().duration_since(update_time);
                state.pts_us + elapsed.as_micros() as i64
            } else {
                self.start_time.elapsed().as_micros() as i64
            }
        } else {
            0
        }
    }

    /// 获取当前播放时间 (秒)
    pub fn current_time_secs(&self) -> f64 {
        self.current_time_us() as f64 / 1_000_000.0
    }

    pub fn set_paused(&self, paused: bool) {
        if !paused {
            // 恢复播放时刷新 update_time, 防止暂停时长被计入
            if let Ok(mut state) = self.state.lock() {
                state.update_time = Some(Instant::now());
            }
        }
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn set_volume(&self, vol: f32) {
        self.volume
            .store(f32::to_bits(vol.clamp(0.0, 2.0)), Ordering::Relaxed);
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }

    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }

    pub fn is_muted(&self) -> bool {
        self.muted.load(Ordering::Relaxed)
    }

    /// 获取有效音量 (考虑静音)
    pub fn effective_volume(&self) -> f32 {
        if self.is_muted() {
            0.0
        } else {
            self.volume()
        }
    }
}
