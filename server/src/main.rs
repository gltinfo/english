//! Server của Sound Island. Giai đoạn đầu chỉ phục vụ dữ liệu bài học;
//! sau này sẽ làm proxy cho LLM / STT / TTS / chấm phát âm (API key chỉ nằm ở đây).

use axum::{extract::Path, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;
use sound_core::{Group, Phoneme, SoundBuddy};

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
}

#[tokio::main]
async fn main() {
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "0.0.0.0:3000".into());
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    println!("Sound Island server đang chạy tại http://{addr}");
    axum::serve(listener, app()).await.expect("server");
}
