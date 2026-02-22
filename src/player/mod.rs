pub mod audio;
pub mod clock;
pub mod pipeline;

use std::sync::mpsc;
use std::sync::Arc;

/// 从解码线程传递到 UI 的视频帧数据
#[derive(Debug, Clone)]
pub struct DecodedFrame {
    pub y_data: Arc<Vec<u8>>,
    pub u_data: Arc<Vec<u8>>,
    pub v_data: Arc<Vec<u8>>,
    pub y_linesize: usize,
    pub u_linesize: usize,
    pub v_linesize: usize,
    pub width: u32,
    pub height: u32,
    pub pts: f64,
}

/// 解码管线控制命令
#[derive(Debug)]
pub enum PipelineCommand {
    Pause,
    Resume,
    #[allow(dead_code)]
    Seek(f64),
    Stop,
}

/// 媒体文件信息
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MediaInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub has_video: bool,
    pub has_audio: bool,
    /// 容器元数据 (title, artist, album 等)
    pub metadata: Vec<(String, String)>,
}

/// 解码管线句柄
pub struct PipelineHandle {
    pub frame_rx: mpsc::Receiver<DecodedFrame>,
    pub info: MediaInfo,
    pub clock: Arc<clock::MediaClock>,
    cmd_tx: mpsc::Sender<PipelineCommand>,
    _thread: std::thread::JoinHandle<()>,
    _audio: Option<audio::AudioOutput>,
}

impl PipelineHandle {
    pub fn send_command(&self, cmd: PipelineCommand) {
        let _ = self.cmd_tx.send(cmd);
    }
}
