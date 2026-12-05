//! Server của Sound Island. Giai đoạn đầu chỉ phục vụ dữ liệu bài học;
//! sau này sẽ làm proxy cho LLM / STT / TTS / chấm phát âm (API key chỉ nằm ở đây).

mod config;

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
    Router::new()
        .route("/health", get(health))
        .route("/phonemes", get(phonemes))
        .route("/islands", get(islands))
        .route("/buddies/{symbol}", get(buddy))
        .layer(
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
}
