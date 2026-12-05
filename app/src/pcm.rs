//! Pure-Rust PCM conversion utilities normalizing captured audio to 16 kHz mono 16-bit LE PCM.

/// Target sample rate (Hz) required for speech recognition and WebSocket echo spike.
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Target channel count (mono).
#[allow(dead_code)]
pub const TARGET_CHANNELS: u16 = 1;

/// Convert a normalized `f32` sample in `[-1.0, 1.0]` to signed 16-bit integer PCM.
pub fn f32_to_i16(sample: f32) -> i16 {
    if !sample.is_finite() {
        return 0;
    }
    let clamped = sample.clamp(-1.0, 1.0);
    (clamped * 32_767.0).round() as i16
}

/// Convert a signed 16-bit integer PCM sample into `f32` in `[-1.0, 1.0]`.
pub fn i16_to_f32(sample: i16) -> f32 {
    f32::from(sample) / 32_768.0
}

/// Average interleaved multi-channel `f32` frames into a single mono `f32` slice.
pub fn downmix_to_mono_f32(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels == 0 || interleaved.is_empty() {
        return Vec::new();
    }
    if channels == 1 {
        return interleaved.to_vec();
    }

    let channel_count = channels as f32;
    interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().copied().sum::<f32>() / channel_count)
        .collect()
}

/// Resample mono `f32` audio between sample rates using linear interpolation.
pub fn resample_linear_f32(mono: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if mono.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    if from_rate == to_rate || mono.len() == 1 {
        return mono.to_vec();
    }

    let out_len_u128 = ((mono.len() as u128) * u128::from(to_rate)) / u128::from(from_rate);
    let out_len = usize::try_from(out_len_u128.max(1)).unwrap_or(usize::MAX);
    let ratio = f64::from(from_rate) / f64::from(to_rate);
    let max_idx = mono.len() - 1;

    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = (i as f64) * ratio;
        let idx0 = (pos.floor() as usize).min(max_idx);
        let idx1 = (idx0 + 1).min(max_idx);
        let frac = (pos - (idx0 as f64)).clamp(0.0, 1.0) as f32;
        let sample = mono[idx0] + (mono[idx1] - mono[idx0]) * frac;
        out.push(sample);
    }
    out
}

/// Encode interleaved `f32` audio into 16 kHz mono 16-bit little-endian PCM bytes.
#[allow(dead_code)]
pub fn encode_pcm16_le(interleaved: &[f32], src_rate: u32, src_channels: usize) -> Vec<u8> {
    let mono = downmix_to_mono_f32(interleaved, src_channels);
    let resampled = resample_linear_f32(&mono, src_rate, TARGET_SAMPLE_RATE);
    let mut out = Vec::with_capacity(resampled.len() * 2);
    for sample in resampled {
        out.extend_from_slice(&f32_to_i16(sample).to_le_bytes());
    }
    out
}

/// Decode 16 kHz mono 16-bit little-endian PCM bytes into interleaved `f32` samples for output.
#[allow(dead_code)]
pub fn decode_pcm16_le_to_interleaved_f32(
    pcm_bytes: &[u8],
    dst_rate: u32,
    dst_channels: usize,
) -> Vec<f32> {
    if pcm_bytes.is_empty() || dst_rate == 0 || dst_channels == 0 {
        return Vec::new();
    }

    let mono_16k: Vec<f32> = pcm_bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| i16_to_f32(i16::from_le_bytes(pair)))
        .collect();
    let resampled = resample_linear_f32(&mono_16k, TARGET_SAMPLE_RATE, dst_rate);

    if dst_channels == 1 {
        return resampled;
    }

    let mut interleaved = Vec::with_capacity(resampled.len() * dst_channels);
    for sample in resampled {
        for _ in 0..dst_channels {
            interleaved.push(sample);
        }
    }
    interleaved
}

/// Compute playback duration in milliseconds for 16 kHz mono 16-bit PCM byte length.
pub fn pcm16_duration_ms(byte_len: usize) -> u64 {
    let sample_count = (byte_len / 2) as u64;
    (sample_count * 1_000) / u64::from(TARGET_SAMPLE_RATE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_round_trip_at_16khz_mono() {
        let input = [0.0_f32, 0.25, -0.5, 0.75, -1.0, 1.0];
        let encoded = encode_pcm16_le(&input, TARGET_SAMPLE_RATE, 1);
        assert_eq!(encoded.len(), input.len() * 2);

        let decoded = decode_pcm16_le_to_interleaved_f32(&encoded, TARGET_SAMPLE_RATE, 1);
        assert_eq!(decoded.len(), input.len());

        for (orig, rec) in input.iter().zip(decoded.iter()) {
            assert!((orig - rec).abs() < 1e-3, "orig={orig}, rec={rec}");
        }
    }

    #[test]
    fn downmix_stereo_to_mono_averages_channels() {
        let stereo = [1.0_f32, -1.0, 0.5, 0.5, -0.8, -0.2];
        let mono = downmix_to_mono_f32(&stereo, 2);
        assert_eq!(mono.len(), 3);
        assert!((mono[0] - 0.0).abs() < 1e-6);
        assert!((mono[1] - 0.5).abs() < 1e-6);
        assert!((mono[2] - (-0.5)).abs() < 1e-6);
    }

    #[test]
    fn resample_48khz_to_16khz_reduces_sample_count_3x() {
        let input = vec![0.4_f32; 4_800];
        let output = resample_linear_f32(&input, 48_000, 16_000);
        assert_eq!(output.len(), 1_600);
        assert!(output.iter().all(|&s| (s - 0.4).abs() < 1e-5));
    }

    #[test]
    fn decode_upsamples_and_expands_channels_for_playback() {
        let input = vec![0.5_f32; 160];
        let pcm16 = encode_pcm16_le(&input, 16_000, 1);
        assert_eq!(pcm16_duration_ms(pcm16.len()), 10);

        let stereo_48k = decode_pcm16_le_to_interleaved_f32(&pcm16, 48_000, 2);
        assert_eq!(stereo_48k.len(), 480 * 2);
        assert!((stereo_48k[0] - stereo_48k[1]).abs() < 1e-6);
    }

    #[test]
    fn edge_cases_empty_zero_rate_and_odd_bytes_do_not_panic() {
        assert!(downmix_to_mono_f32(&[], 2).is_empty());
        assert!(downmix_to_mono_f32(&[0.5, 0.5], 0).is_empty());
        assert!(resample_linear_f32(&[], 48_000, 16_000).is_empty());
        assert!(resample_linear_f32(&[0.5], 0, 16_000).is_empty());
        assert!(resample_linear_f32(&[0.5], 16_000, 0).is_empty());
        assert_eq!(f32_to_i16(f32::NAN), 0);
        assert_eq!(f32_to_i16(f32::INFINITY), 0);
        // Odd byte length drops trailing incomplete byte safely.
        let decoded = decode_pcm16_le_to_interleaved_f32(&[0x00, 0x40, 0xFF], 16_000, 1);
        assert_eq!(decoded.len(), 1);
    }
}
