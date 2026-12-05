//! Native audio capture and playback engine for the T4.1 push-to-talk spike.
//!
//! Uses `cpal` 0.18 (AAudio on Android 8+ / API 26+, CoreAudio RemoteIO on iOS)
//! so capture and playback stay in Rust without temporary media files.
//!
//! Caveat on iOS: `cpal` 0.18 queries `AVAudioSession::sharedInstance()` but does not
//! automatically switch the session category to `PlayAndRecord` and call `setActive(true)`.
//! Real iOS recording therefore requires activating `AVAudioSession` first (see `app/README.md`).

use std::sync::mpsc::{self, Sender};
use std::thread;

enum AudioCommand {
    StartRecording {
        reply: Sender<anyhow::Result<()>>,
    },
    StopRecording {
        reply: Sender<anyhow::Result<Vec<u8>>>,
    },
    PlayPcm16Mono {
        pcm_bytes: Vec<u8>,
        reply: Sender<anyhow::Result<()>>,
    },
}

/// Thread-safe handle to a dedicated background audio worker thread.
///
/// Running `cpal::Stream` exclusively inside a dedicated worker thread avoids forcing
/// platform-specific audio stream handles to be `Send` across async Tokio tasks.
#[derive(Clone)]
pub struct AudioEngine {
    tx: Sender<AudioCommand>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    /// Spawn the background audio worker thread and return a handle to it.
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || backend::run_worker(rx));
        Self { tx }
    }

    /// Start capturing audio from the default microphone.
    pub fn start_recording(&self) -> anyhow::Result<()> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(AudioCommand::StartRecording { reply: reply_tx })
            .map_err(|_| anyhow::anyhow!("Audio worker thread stopped unexpectedly"))?;
        reply_rx
            .recv()
            .map_err(|_| anyhow::anyhow!("Audio worker dropped start reply"))?
    }

    /// Stop capturing and return normalized 16 kHz mono 16-bit little-endian PCM bytes.
    pub fn stop_recording(&self) -> anyhow::Result<Vec<u8>> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(AudioCommand::StopRecording { reply: reply_tx })
            .map_err(|_| anyhow::anyhow!("Audio worker thread stopped unexpectedly"))?;
        reply_rx
            .recv()
            .map_err(|_| anyhow::anyhow!("Audio worker dropped stop reply"))?
    }

    /// Play 16 kHz mono 16-bit little-endian PCM audio until finished.
    pub fn play_pcm16_mono(&self, pcm_bytes: Vec<u8>) -> anyhow::Result<()> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(AudioCommand::PlayPcm16Mono {
                pcm_bytes,
                reply: reply_tx,
            })
            .map_err(|_| anyhow::anyhow!("Audio worker thread stopped unexpectedly"))?;
        reply_rx
            .recv()
            .map_err(|_| anyhow::anyhow!("Audio worker dropped play reply"))?
    }
}

#[cfg(not(feature = "audio-cpal"))]
mod backend {
    use std::sync::mpsc::Receiver;

    use super::AudioCommand;

    const STUB_ERR: &str = "Chưa bật backend âm thanh `audio-cpal` \
        (hãy chạy bằng `dx serve --android`, `dx serve --ios`, hoặc bật feature `audio-cpal`).";

    pub(super) fn run_worker(rx: Receiver<AudioCommand>) {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                AudioCommand::StartRecording { reply } => {
                    let _ = reply.send(Err(anyhow::anyhow!(STUB_ERR)));
                }
                AudioCommand::StopRecording { reply } => {
                    let _ = reply.send(Err(anyhow::anyhow!(STUB_ERR)));
                }
                AudioCommand::PlayPcm16Mono { pcm_bytes, reply } => {
                    drop(pcm_bytes);
                    let _ = reply.send(Err(anyhow::anyhow!(STUB_ERR)));
                }
            }
        }
    }
}

#[cfg(feature = "audio-cpal")]
mod backend {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc::Receiver;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{SampleFormat, Stream, StreamConfig};

    use super::AudioCommand;
    use crate::pcm;

    const MAX_CAPTURE_SECONDS: usize = 30;

    struct ActiveRecording {
        _stream: Stream,
        samples: Arc<Mutex<Vec<f32>>>,
        sample_rate: u32,
        channels: usize,
    }

    pub(super) fn run_worker(rx: Receiver<AudioCommand>) {
        let mut active: Option<ActiveRecording> = None;

        while let Ok(cmd) = rx.recv() {
            match cmd {
                AudioCommand::StartRecording { reply } => {
                    if active.is_some() {
                        let _ = reply.send(Err(anyhow::anyhow!("Đang ghi âm rồi.")));
                        continue;
                    }
                    match begin_capture() {
                        Ok(capture) => {
                            active = Some(capture);
                            let _ = reply.send(Ok(()));
                        }
                        Err(err) => {
                            let _ = reply.send(Err(err));
                        }
                    }
                }
                AudioCommand::StopRecording { reply } => {
                    let result = match active.take() {
                        None => Err(anyhow::anyhow!("Chưa bắt đầu ghi âm.")),
                        Some(recording) => finish_capture(recording),
                    };
                    let _ = reply.send(result);
                }
                AudioCommand::PlayPcm16Mono { pcm_bytes, reply } => {
                    let _ = reply.send(play_blocking(&pcm_bytes));
                }
            }
        }
    }

    fn begin_capture() -> anyhow::Result<ActiveRecording> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow::anyhow!("Không tìm thấy micro mặc định trên thiết bị"))?;
        let supported = device
            .default_input_config()
            .map_err(|err| anyhow::anyhow!("Không lấy được cấu hình micro mặc định: {err}"))?;

        let sample_rate = supported.sample_rate();
        let channels = usize::from(supported.channels()).max(1);
        let max_samples = (sample_rate as usize)
            .saturating_mul(channels)
            .saturating_mul(MAX_CAPTURE_SECONDS);
        let config: StreamConfig = supported.config();
        let samples = Arc::new(Mutex::new(Vec::with_capacity(
            (sample_rate as usize).saturating_mul(channels) * 3,
        )));

        let err_fn = |err| {
            eprintln!("cpal input stream error: {err}");
        };

        let stream = match supported.sample_format() {
            SampleFormat::F32 => {
                let buf = Arc::clone(&samples);
                device.build_input_stream(
                    config,
                    move |data: &[f32], _| push_captured(&buf, max_samples, data.iter().copied()),
                    err_fn,
                    None,
                )
            }
            SampleFormat::I16 => {
                let buf = Arc::clone(&samples);
                device.build_input_stream(
                    config,
                    move |data: &[i16], _| {
                        push_captured(&buf, max_samples, data.iter().copied().map(pcm::i16_to_f32))
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::U16 => {
                let buf = Arc::clone(&samples);
                device.build_input_stream(
                    config,
                    move |data: &[u16], _| {
                        push_captured(
                            &buf,
                            max_samples,
                            data.iter()
                                .copied()
                                .map(|s| (f32::from(s) - 32_768.0) / 32_768.0),
                        )
                    },
                    err_fn,
                    None,
                )
            }
            other => {
                anyhow::bail!("Định dạng mẫu micro không được hỗ trợ: {other:?}");
            }
        }
        .map_err(|err| anyhow::anyhow!("Không mở được luồng ghi âm micro: {err}"))?;

        stream
            .play()
            .map_err(|err| anyhow::anyhow!("Không bắt đầu được luồng ghi âm: {err}"))?;

        Ok(ActiveRecording {
            _stream: stream,
            samples,
            sample_rate,
            channels,
        })
    }

    fn push_captured(
        buf: &Arc<Mutex<Vec<f32>>>,
        max_samples: usize,
        incoming: impl Iterator<Item = f32>,
    ) {
        if let Ok(mut guard) = buf.lock() {
            let remaining = max_samples.saturating_sub(guard.len());
            if remaining > 0 {
                guard.extend(incoming.take(remaining));
            }
        }
    }

    fn finish_capture(recording: ActiveRecording) -> anyhow::Result<Vec<u8>> {
        let ActiveRecording {
            _stream,
            samples,
            sample_rate,
            channels,
        } = recording;
        drop(_stream);

        let captured = samples
            .lock()
            .map_err(|_| anyhow::anyhow!("Bộ đệm ghi âm bị khóa bất thường"))?;
        if captured.is_empty() {
            anyhow::bail!("Không thu được dữ liệu âm thanh nào từ micro.");
        }

        Ok(pcm::encode_pcm16_le(&captured, sample_rate, channels))
    }

    fn play_blocking(pcm_bytes: &[u8]) -> anyhow::Result<()> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| anyhow::anyhow!("Không tìm thấy loa mặc định trên thiết bị"))?;
        let supported = device
            .default_output_config()
            .map_err(|err| anyhow::anyhow!("Không lấy được cấu hình loa mặc định: {err}"))?;

        let dst_rate = supported.sample_rate();
        let dst_channels = usize::from(supported.channels()).max(1);
        let decoded = Arc::new(pcm::decode_pcm16_le_to_interleaved_f32(
            pcm_bytes,
            dst_rate,
            dst_channels,
        ));
        if decoded.is_empty() {
            return Ok(());
        }

        let duration_ms = pcm::pcm16_duration_ms(pcm_bytes.len());
        let cursor = Arc::new(AtomicUsize::new(0));
        let done = Arc::new(AtomicBool::new(false));
        let config: StreamConfig = supported.config();

        let err_fn = |err| {
            eprintln!("cpal output stream error: {err}");
        };

        let stream = match supported.sample_format() {
            SampleFormat::F32 => {
                let data_src = Arc::clone(&decoded);
                let pos = Arc::clone(&cursor);
                let finished = Arc::clone(&done);
                device.build_output_stream(
                    config,
                    move |out: &mut [f32], _| {
                        let start = pos.load(Ordering::Relaxed);
                        let mut written = 0;
                        for slot in out.iter_mut() {
                            if let Some(&sample) = data_src.get(start + written) {
                                *slot = sample;
                                written += 1;
                            } else {
                                *slot = 0.0;
                            }
                        }
                        let next = start + written;
                        pos.store(next, Ordering::Relaxed);
                        if next >= data_src.len() {
                            finished.store(true, Ordering::Release);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::I16 => {
                let data_src = Arc::clone(&decoded);
                let pos = Arc::clone(&cursor);
                let finished = Arc::clone(&done);
                device.build_output_stream(
                    config,
                    move |out: &mut [i16], _| {
                        let start = pos.load(Ordering::Relaxed);
                        let mut written = 0;
                        for slot in out.iter_mut() {
                            if let Some(&sample) = data_src.get(start + written) {
                                *slot = pcm::f32_to_i16(sample);
                                written += 1;
                            } else {
                                *slot = 0;
                            }
                        }
                        let next = start + written;
                        pos.store(next, Ordering::Relaxed);
                        if next >= data_src.len() {
                            finished.store(true, Ordering::Release);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::U16 => {
                let data_src = Arc::clone(&decoded);
                let pos = Arc::clone(&cursor);
                let finished = Arc::clone(&done);
                device.build_output_stream(
                    config,
                    move |out: &mut [u16], _| {
                        let start = pos.load(Ordering::Relaxed);
                        let mut written = 0;
                        for slot in out.iter_mut() {
                            if let Some(&sample) = data_src.get(start + written) {
                                *slot = ((sample.clamp(-1.0, 1.0) + 1.0) * 32_767.5).round() as u16;
                                written += 1;
                            } else {
                                *slot = 32_768;
                            }
                        }
                        let next = start + written;
                        pos.store(next, Ordering::Relaxed);
                        if next >= data_src.len() {
                            finished.store(true, Ordering::Release);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            other => {
                anyhow::bail!("Định dạng mẫu loa không được hỗ trợ: {other:?}");
            }
        }
        .map_err(|err| anyhow::anyhow!("Không mở được luồng phát âm thanh: {err}"))?;

        stream
            .play()
            .map_err(|err| anyhow::anyhow!("Không bắt đầu được luồng phát âm thanh: {err}"))?;

        let max_wait = Duration::from_millis(duration_ms.saturating_add(2_000));
        let started = Instant::now();
        while !done.load(Ordering::Acquire) && started.elapsed() < max_wait {
            thread::sleep(Duration::from_millis(10));
        }
        // Allow hardware output ring buffer to drain cleanly.
        thread::sleep(Duration::from_millis(120));

        drop(stream);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_recording_while_idle_returns_error_without_panicking() {
        let engine = AudioEngine::new();
        assert!(engine.stop_recording().is_err());
    }
}
