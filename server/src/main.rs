//! Server của Sound Island. Giai đoạn đầu chỉ phục vụ dữ liệu bài học;
//! sau này sẽ làm proxy cho LLM / STT / TTS / chấm phát âm (API key chỉ nằm ở đây).

mod config;
#[cfg(feature = "spike")]
mod ws_echo;

use anyhow::Context;
use axum::{extract::Path, http::StatusCode, routing::get, Json, Router};
use config::{Config, LogFormat};
use serde::Serialize;
use sound_core::{Group, Phoneme, SoundBuddy};
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;
use tracing_subscriber::EnvFilter;

const DEFAULT_LOG_FILTER: &str = "info,sound_server=debug";

#[derive(Serialize)]
struct Island {
    group: Group,
    name: &'static str,
    phonemes: Vec<&'static Phoneme>,
}

async fn health() -> &'static str {
    "ok"
}

/// Toàn bộ 44 âm theo thứ tự học đề xuất.
async fn phonemes() -> Json<Vec<&'static Phoneme>> {
    Json(sound_core::learning_order())
}

/// Bản đồ đảo: các khu và âm trong từng khu.
async fn islands() -> Json<Vec<Island>> {
    Json(
        Group::ALL
            .iter()
            .map(|&g| Island {
                group: g,
                name: g.island_name(),
                phonemes: sound_core::by_group(g).collect(),
            })
            .collect(),
    )
}

async fn buddy(Path(symbol): Path<String>) -> Result<Json<&'static SoundBuddy>, StatusCode> {
    sound_core::buddy(&symbol)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

fn app() -> Router {
    let router = Router::new()
        .route("/health", get(health))
        .route("/phonemes", get(phonemes))
        .route("/islands", get(islands))
        .route("/buddies/{symbol}", get(buddy));

    #[cfg(feature = "spike")]
    let router = router.route("/ws/echo", get(ws_echo::ws_echo));

    router.layer(
        TraceLayer::new_for_http()
            .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
            .on_response(DefaultOnResponse::new().level(Level::INFO)),
    )
}

fn init_tracing(log_format: LogFormat) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER));

    match log_format {
        LogFormat::Pretty => {
            tracing_subscriber::fmt()
                .with_env_filter(filter)
                .pretty()
                .init();
        }
        LogFormat::Json => {
            tracing_subscriber::fmt()
                .with_env_filter(filter)
                .json()
                .init();
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env().context("failed to load server configuration")?;
    init_tracing(config.log_format);

    let listener = tokio::net::TcpListener::bind(config.addr)
        .await
        .with_context(|| format!("failed to bind listener on {}", config.addr))?;

    tracing::info!(
        addr = %config.addr,
        log_format = ?config.log_format,
        database_configured = config.database_url.is_some(),
        anthropic_configured = config.anthropic_api_key.is_some(),
        "Sound Island server listening"
    );

    axum::serve(listener, app())
        .await
        .context("HTTP server exited with error")?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use serde_json::Value;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_returns_200_ok() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&body[..], b"ok");
    }

    #[tokio::test]
    async fn phonemes_returns_44_items() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/phonemes")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let items: Vec<Value> = serde_json::from_slice(&body).unwrap();
        assert_eq!(items.len(), 44);
    }

    #[tokio::test]
    async fn unknown_buddy_returns_404() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/buddies/unknown")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[cfg(not(feature = "spike"))]
    #[tokio::test]
    async fn ws_echo_is_disabled_by_default() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/ws/echo")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[cfg(feature = "spike")]
    #[tokio::test]
    async fn ws_echo_returns_binary_audio_verbatim() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app()).await;
        });

        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let handshake = format!(
            "GET /ws/echo HTTP/1.1\r\n\
             Host: {addr}\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
             Sec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(handshake.as_bytes()).await.unwrap();

        let mut resp = Vec::new();
        let mut byte = [0_u8; 1];
        while !resp.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).await.unwrap();
            resp.push(byte[0]);
            assert!(resp.len() < 4096, "HTTP upgrade response too large");
        }
        let resp_text = std::str::from_utf8(&resp).unwrap();
        assert!(
            resp_text.starts_with("HTTP/1.1 101"),
            "unexpected handshake response: {resp_text}"
        );

        // Send 1,600 bytes (126 extended 16-bit length) as a masked RFC 6455 binary frame.
        let expected: Vec<u8> = (0..1_600).map(|i| (i % 251) as u8).collect();
        let mask = [0x12_u8, 0x34, 0x56, 0x78];
        let mut frame = Vec::with_capacity(8 + expected.len());
        frame.push(0x82); // FIN + Binary opcode
        frame.push(0xFE); // MASK + 126 extended length
        frame.extend_from_slice(&(expected.len() as u16).to_be_bytes());
        frame.extend_from_slice(&mask);
        for (idx, b) in expected.iter().enumerate() {
            frame.push(b ^ mask[idx % 4]);
        }
        stream.write_all(&frame).await.unwrap();

        let mut hdr = [0_u8; 2];
        stream.read_exact(&mut hdr).await.unwrap();
        assert_eq!(hdr[0], 0x82);
        assert_eq!(hdr[1], 126); // Server frames are unmasked.

        let mut ext = [0_u8; 2];
        stream.read_exact(&mut ext).await.unwrap();
        let len = usize::from(u16::from_be_bytes(ext));
        assert_eq!(len, expected.len());

        let mut received = vec![0_u8; len];
        stream.read_exact(&mut received).await.unwrap();
        assert_eq!(received, expected);

        let _ = stream.shutdown().await;
        server_handle.abort();
    }
}
