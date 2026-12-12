//! Lección 59 · WebSockets (Loco no trae abstracción propia: usamos axum directamente).
//!
//! Requiere la feature `ws` de axum en Cargo.toml. Prueba con:
//!   websocat ws://localhost:5150/ws/eco

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use loco_rs::prelude::*;

/// El handler HTTP solo "actualiza" la conexión a WebSocket;
/// la conversación ocurre en `eco`, una tarea async por cliente.
#[debug_handler]
async fn conectar(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(eco)
}

async fn eco(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        let respuesta = match msg {
            Message::Text(t) => Message::Text(format!("eco: {t}").into()),
            Message::Close(_) => break,
            otro => otro, // binario/ping: se devuelve igual
        };
        if socket.send(respuesta).await.is_err() {
            break; // el cliente se desconectó
        }
    }
}

pub fn routes() -> Routes {
    Routes::new().prefix("/ws").add("/eco", get(conectar))
}
