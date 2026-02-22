use super::clock::MediaClock;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Stream, StreamConfig};
use std::sync::mpsc;
use std::sync::Arc;

/// 音频数据块, 从解码线程发送到音频回调
#[allow(dead_code)]
pub struct AudioChunk {
    pub samples: Vec<f32>,
    pub pts_us: i64,
    pub sample_rate: u32,
    pub channels: u32,
}

/// cpal 音频输出流句柄
pub struct AudioOutput {
    _stream: Stream,
}

/// 创建 cpal 音频输出, 返回数据接收端和流句柄
pub fn create_output(
    clock: Arc<MediaClock>,
    sample_rate: u32,
    channels: u32,
) -> Result<(mpsc::SyncSender<AudioChunk>, AudioOutput), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "未找到音频输出设备".to_string())?;

    let config = StreamConfig {
        channels: channels as u16,
        sample_rate: cpal::SampleRate(sample_rate),
        buffer_size: cpal::BufferSize::Default,
    };

    tracing::info!(
        "音频输出: {} ({}Hz, {}ch)",
        device.name().unwrap_or_default(),
        sample_rate,
        channels
    );

    let (tx, rx) = mpsc::sync_channel::<AudioChunk>(8);

    let mut buffer: Vec<f32> = Vec::new();
    let mut last_pts_us: Option<i64> = None;
    let out_channels = channels as i64;
    let out_rate = sample_rate as i64;

    let stream = device
        .build_output_stream(
            &config,
            move |output: &mut [f32], _info: &cpal::OutputCallbackInfo| {
                // 从 channel 接收数据, 填充内部缓冲区
                while buffer.len() < output.len() {
                    match rx.try_recv() {
                        Ok(chunk) => {
                            last_pts_us = Some(chunk.pts_us);
                            buffer.extend_from_slice(&chunk.samples);
                        }
                        Err(_) => break,
                    }
                }

                let volume = clock.effective_volume();
                let drain_len = output.len().min(buffer.len());

                for (out_sample, &buf_sample) in output[..drain_len]
                    .iter_mut()
                    .zip(buffer[..drain_len].iter())
                {
                    *out_sample = buf_sample * volume;
                }

                // 不够的部分填静音
                for sample in output[drain_len..].iter_mut() {
                    *sample = 0.0;
                }

                buffer.drain(..drain_len);

                // 更新时钟, 补偿缓冲延迟
                if let Some(pts) = last_pts_us {
                    let buffered_frames = buffer.len() as i64 / out_channels;
                    let hw_buf_frames = output.len() as i64 / out_channels;
                    let total_buffered_us =
                        (buffered_frames + hw_buf_frames) * 1_000_000 / out_rate;
                    clock.update_audio_pts(pts - total_buffered_us);
                }
            },
            |err| {
                tracing::error!("音频输出错误: {err}");
            },
            None,
        )
        .map_err(|e| format!("创建音频流失败: {e}"))?;

    stream.play().map_err(|e| format!("启动音频流失败: {e}"))?;

    Ok((tx, AudioOutput { _stream: stream }))
}

/// 将 tao AudioFrame 转换为 F32 交错采样
pub fn extract_f32_samples(frame: &tao::codec::frame::AudioFrame) -> Vec<f32> {
    use tao::core::SampleFormat as TaoFmt;

    let nb_samples = frame.nb_samples as usize;
    let channels = frame.channel_layout.channels as usize;
    let total = nb_samples * channels;

    match frame.sample_format {
        TaoFmt::F32 => {
            if let Some(data) = frame.data.first() {
                let count = total.min(data.len() / 4);
                data.chunks_exact(4)
                    .take(count)
                    .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                    .collect()
            } else {
                vec![0.0; total]
            }
        }
        TaoFmt::S16 => {
            if let Some(data) = frame.data.first() {
                let count = total.min(data.len() / 2);
                data.chunks_exact(2)
                    .take(count)
                    .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0)
                    .collect()
            } else {
                vec![0.0; total]
            }
        }
        TaoFmt::S32 => {
            if let Some(data) = frame.data.first() {
                let count = total.min(data.len() / 4);
                data.chunks_exact(4)
                    .take(count)
                    .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2_147_483_648.0)
                    .collect()
            } else {
                vec![0.0; total]
            }
        }
        _ => vec![0.0; total],
    }
}
