//! Async WebSocket echo client measuring audio round-trip latency.

use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

/// Default WebSocket echo endpoint when running locally (`adb reverse tcp:3000 tcp:3000`).
pub const DEFAULT_WS_URL: &str = "ws://127.0.0.1:3000/ws/echo";

/// Echoed 16 kHz mono PCM payload and measured round-trip latency in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EchoReply {
    pub audio_pcm16: Vec<u8>,
    pub rtt_ms: u64,
}

/// Send recorded 16 kHz mono 16-bit PCM bytes over WebSocket and wait for the echoed bytes.
pub async fn echo_audio(ws_url: &str, pcm16_bytes: Vec<u8>) -> anyhow::Result<EchoReply> {
    if pcm16_bytes.is_empty() {
        anyhow::bail!("Không có dữ liệu âm thanh để gửi.");
    }

    let url = ws_url.trim();
    if !url.starts_with("ws://") && !url.starts_with("wss://") {
        anyhow::bail!("Địa chỉ WebSocket phải bắt đầu bằng ws:// hoặc wss://");
    }

    let (mut ws_stream, _) = tokio::time::timeout(Duration::from_secs(10), connect_async(url))
        .await
        .map_err(|_| anyhow::anyhow!("Hết thời gian kết nối WebSocket tới {url}"))?
        .map_err(|err| anyhow::anyhow!("Không thể kết nối WebSocket tới {url}: {err}"))?;

    let started = Instant::now();
    ws_stream
        .send(Message::binary(pcm16_bytes))
        .await
        .map_err(|err| anyhow::anyhow!("Gửi âm thanh qua WebSocket thất bại: {err}"))?;

    let reply = tokio::time::timeout(Duration::from_secs(15), async {
        while let Some(frame) = ws_stream.next().await {
            match frame {
                Ok(Message::Binary(echoed)) => {
                    let rtt_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                    return Ok(EchoReply {
                        audio_pcm16: echoed.to_vec(),
                        rtt_ms,
                    });
                }
                Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {}
                Ok(Message::Text(txt)) => {
                    anyhow::bail!("Server trả về text thay vì binary audio: {txt}");
                }
                Ok(Message::Close(_)) => {
                    anyhow::bail!("Server đóng kết nối trước khi trả audio");
                }
                Err(err) => {
                    anyhow::bail!("Lỗi nhận dữ liệu từ WebSocket: {err}");
                }
            }
        }
        anyhow::bail!("Kết nối WebSocket bị ngắt trước khi nhận đủ audio")
    })
    .await
    .map_err(|_| anyhow::anyhow!("Hết thời gian chờ server phản hồi audio"))??;

    let _ = ws_stream.close(None).await;
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;
    use tokio_tungstenite::accept_async;

    #[tokio::test]
    async fn echo_audio_rejects_empty_payload_and_bad_scheme() {
        let empty = echo_audio(DEFAULT_WS_URL, Vec::new()).await;
        assert!(empty.is_err());

        let bad_url = echo_audio("http://127.0.0.1:3000/ws/echo", vec![1, 2]).await;
        assert!(bad_url.is_err());
    }

    #[tokio::test]
    async fn echo_audio_round_trip_against_local_ws_server() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server_task = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = accept_async(stream).await.unwrap();
            while let Some(Ok(msg)) = ws.next().await {
                if let Message::Binary(data) = msg {
                    ws.send(Message::Binary(data)).await.unwrap();
                    break;
                }
            }
        });

        let expected: Vec<u8> = (0..1_600).map(|i| (i % 251) as u8).collect();
        let url = format!("ws://{addr}/ws/echo");
        let reply = echo_audio(&url, expected.clone()).await.unwrap();

        assert_eq!(reply.audio_pcm16, expected);
        assert!(reply.rtt_ms < 5_000);

        server_task.await.unwrap();
    }
}
