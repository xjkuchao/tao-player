use super::audio::{self, AudioChunk};
use super::clock::MediaClock;
use super::{DecodedFrame, MediaInfo, PipelineCommand, PipelineHandle};
use std::path::Path;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;
use tao::codec::codec_parameters::{AudioCodecParams, CodecParamsType, VideoCodecParams};
use tao::codec::{CodecParameters, CodecRegistry, Frame};
use tao::core::{MediaType, TaoError};
use tao::format::stream::StreamParams;
use tao::format::IoContext;

/// 打开媒体文件并启动解码管线
pub fn open(path: &Path) -> Result<PipelineHandle, String> {
    let path_str = path
        .to_str()
        .ok_or_else(|| "无效的文件路径".to_string())?
        .to_string();

    let (frame_tx, frame_rx) = mpsc::sync_channel::<DecodedFrame>(4);
    let (cmd_tx, cmd_rx) = mpsc::channel::<PipelineCommand>();

    let format_reg = tao::default_format_registry();
    let codec_reg = tao::default_codec_registry();

    let mut io = IoContext::open_read(&path_str).map_err(|e| format!("打开文件失败: {e}"))?;
    let mut demuxer = format_reg
        .open_input(&mut io, Some(&path_str))
        .map_err(|e| format!("探测格式失败: {e}"))?;

    let streams = demuxer.streams().to_vec();

    // 查找视频流
    let video_stream = streams.iter().find(|s| s.media_type == MediaType::Video);
    let video_index = video_stream.map(|s| s.index);
    let (width, height) = video_stream
        .and_then(|s| match &s.params {
            StreamParams::Video(v) => Some((v.width, v.height)),
            _ => None,
        })
        .unwrap_or((0, 0));

    let video_params = video_stream.map(|s| {
        let time_base = s.time_base;
        let params = CodecParameters {
            codec_id: s.codec_id,
            extra_data: s.extra_data.clone(),
            bit_rate: 0,
            params: match &s.params {
                StreamParams::Video(v) => CodecParamsType::Video(VideoCodecParams {
                    width: v.width,
                    height: v.height,
                    pixel_format: v.pixel_format,
                    frame_rate: v.frame_rate,
                    sample_aspect_ratio: v.sample_aspect_ratio,
                }),
                _ => CodecParamsType::None,
            },
        };
        (params, time_base)
    });

    // 查找音频流
    let audio_stream = streams.iter().find(|s| s.media_type == MediaType::Audio);
    let audio_index = audio_stream.map(|s| s.index);

    let audio_params = audio_stream.map(|s| {
        let time_base = s.time_base;
        let params = CodecParameters {
            codec_id: s.codec_id,
            extra_data: s.extra_data.clone(),
            bit_rate: 0,
            params: match &s.params {
                StreamParams::Audio(a) => CodecParamsType::Audio(AudioCodecParams {
                    sample_rate: a.sample_rate,
                    sample_format: a.sample_format,
                    channel_layout: a.channel_layout,
                    frame_size: a.frame_size,
                }),
                _ => CodecParamsType::None,
            },
        };
        (params, time_base)
    });

    let (audio_sample_rate, audio_channels) = audio_stream
        .and_then(|s| match &s.params {
            StreamParams::Audio(a) => Some((a.sample_rate, a.channel_layout.channels)),
            _ => None,
        })
        .unwrap_or((44100, 2));

    let duration = demuxer.duration().unwrap_or(0.0);
    let metadata = demuxer.metadata().to_vec();

    let info = MediaInfo {
        duration,
        width,
        height,
        has_video: video_stream.is_some(),
        has_audio: audio_stream.is_some(),
        metadata,
    };

    // 创建时钟
    let clock = Arc::new(MediaClock::new());

    // 创建音频输出
    let (audio_tx, audio_output) = if audio_stream.is_some() {
        match audio::create_output(clock.clone(), audio_sample_rate, audio_channels) {
            Ok((tx, output)) => (Some(tx), Some(output)),
            Err(e) => {
                tracing::warn!("创建音频输出失败, 仅播放视频: {e}");
                (None, None)
            }
        }
    } else {
        (None, None)
    };

    let clock_for_thread = clock.clone();

    let thread = std::thread::Builder::new()
        .name("decode-pipeline".into())
        .spawn(move || {
            decode_loop(
                &mut io,
                &mut demuxer,
                &codec_reg,
                video_params,
                video_index,
                audio_params,
                audio_index,
                frame_tx,
                audio_tx,
                cmd_rx,
                clock_for_thread,
            );
        })
        .map_err(|e| format!("创建解码线程失败: {e}"))?;

    Ok(PipelineHandle {
        frame_rx,
        info,
        clock,
        cmd_tx,
        _thread: thread,
        _audio: audio_output,
    })
}

#[allow(clippy::too_many_arguments)]
fn decode_loop(
    io: &mut IoContext,
    demuxer: &mut Box<dyn tao::format::Demuxer>,
    codec_reg: &CodecRegistry,
    video_params: Option<(CodecParameters, tao::core::Rational)>,
    video_index: Option<usize>,
    audio_params: Option<(CodecParameters, tao::core::Rational)>,
    audio_index: Option<usize>,
    frame_tx: mpsc::SyncSender<DecodedFrame>,
    audio_tx: Option<mpsc::SyncSender<AudioChunk>>,
    cmd_rx: mpsc::Receiver<PipelineCommand>,
    clock: Arc<MediaClock>,
) {
    let video_time_base = video_params.as_ref().map(|(_, tb)| *tb);
    let mut video_decoder =
        video_params.and_then(
            |(params, _)| match codec_reg.create_decoder(params.codec_id) {
                Ok(mut d) => {
                    if let Err(e) = d.open(&params) {
                        tracing::error!("打开视频解码器失败: {e}");
                        return None;
                    }
                    Some(d)
                }
                Err(e) => {
                    tracing::error!("未找到视频解码器: {e}");
                    None
                }
            },
        );

    let mut audio_decoder =
        audio_params.and_then(
            |(params, _)| match codec_reg.create_decoder(params.codec_id) {
                Ok(mut d) => {
                    if let Err(e) = d.open(&params) {
                        tracing::error!("打开音频解码器失败: {e}");
                        return None;
                    }
                    Some(d)
                }
                Err(e) => {
                    tracing::error!("未找到音频解码器: {e}");
                    None
                }
            },
        );

    let mut paused = false;
    let mut audio_cum_samples: u64 = 0;

    loop {
        match cmd_rx.try_recv() {
            Ok(PipelineCommand::Stop) => break,
            Ok(PipelineCommand::Pause) => {
                paused = true;
                clock.set_paused(true);
            }
            Ok(PipelineCommand::Resume) => {
                paused = false;
                clock.set_paused(false);
            }
            Ok(PipelineCommand::Seek(_)) => {}
            Err(mpsc::TryRecvError::Disconnected) => break,
            Err(mpsc::TryRecvError::Empty) => {}
        }

        if paused {
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }

        match demuxer.read_packet(io) {
            Ok(packet) => {
                // 视频包
                if Some(packet.stream_index) == video_index {
                    if let Some(ref mut decoder) = video_decoder {
                        if decoder.send_packet(&packet).is_ok() {
                            while let Ok(frame) = decoder.receive_frame() {
                                if let Frame::Video(vf) = frame {
                                    let tb = video_time_base
                                        .unwrap_or(tao::core::Rational { num: 1, den: 1000 });
                                    let pts_secs = if tb.den > 0 {
                                        vf.pts as f64 * tb.num as f64 / tb.den as f64
                                    } else {
                                        0.0
                                    };

                                    // 音视频同步: 视频帧等到显示时间
                                    let audio_time = clock.current_time_secs();
                                    let diff = pts_secs - audio_time;
                                    if diff > 0.01 {
                                        let wait = Duration::from_secs_f64(diff.min(0.1));
                                        std::thread::sleep(wait);
                                    }

                                    let decoded = DecodedFrame {
                                        y_data: Arc::new(vf.data[0].clone()),
                                        u_data: Arc::new(
                                            vf.data.get(1).cloned().unwrap_or_default(),
                                        ),
                                        v_data: Arc::new(
                                            vf.data.get(2).cloned().unwrap_or_default(),
                                        ),
                                        y_linesize: vf.linesize[0],
                                        u_linesize: *vf.linesize.get(1).unwrap_or(&0),
                                        v_linesize: *vf.linesize.get(2).unwrap_or(&0),
                                        width: vf.width,
                                        height: vf.height,
                                        pts: pts_secs,
                                    };

                                    if frame_tx.send(decoded).is_err() {
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }

                // 音频包
                if Some(packet.stream_index) == audio_index {
                    if let Some(ref mut decoder) = audio_decoder {
                        if decoder.send_packet(&packet).is_ok() {
                            while let Ok(frame) = decoder.receive_frame() {
                                if let Frame::Audio(af) = frame {
                                    let samples = audio::extract_f32_samples(&af);

                                    let pts_us = (audio_cum_samples as f64 / af.sample_rate as f64
                                        * 1_000_000.0)
                                        as i64;

                                    audio_cum_samples += af.nb_samples as u64;

                                    if let Some(ref tx) = audio_tx {
                                        let chunk = AudioChunk {
                                            samples,
                                            pts_us,
                                            sample_rate: af.sample_rate,
                                            channels: af.channel_layout.channels,
                                        };
                                        if tx.send(chunk).is_err() {
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(TaoError::Eof) => break,
            Err(e) => {
                tracing::warn!("读取数据包错误: {e}");
                break;
            }
        }
    }

    tracing::info!("解码管线结束");
}
