//! WebSocket audio echo endpoint enabled only under the experimental `spike` feature.

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;

/// Upgrade an incoming `GET /ws/echo` request to echo received audio frames verbatim.
pub async fn ws_echo(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    tracing::debug!("ws echo connection opened");

    while let Some(incoming) = socket.recv().await {
        match incoming {
            Ok(Message::Binary(payload)) => {
                tracing::debug!(bytes = payload.len(), "echoing binary audio frame");
                if socket.send(Message::Binary(payload)).await.is_err() {
                    break;
                }
            }
            Ok(Message::Text(text)) => {
                tracing::debug!(bytes = text.len(), "echoing text frame");
                if socket.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            Ok(Message::Close(_)) => break,
            Err(err) => {
                tracing::warn!(%err, "ws echo receive error");
                break;
            }
        }
    }

    tracing::debug!("ws echo connection closed");
}
