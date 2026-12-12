# WebSocket

> Lección [59 · WebSockets (con axum)](../../loco/lecciones/59-websockets.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **WebSocket** es una conexión que queda **abierta** entre el navegador y el servidor y por la que **los dos** pueden enviar mensajes cuando quieran (texto o binario). Es como una llamada telefónica, frente a HTTP (cartas: pregunta y respuesta) o SSE (radio: solo habla el servidor). Se usa para chats, juegos o edición colaborativa. Direcciones `ws://` o `wss://` (cifrado). En Loco se usa el soporte de axum: `WebSocketUpgrade` + `on_upgrade`.

## Ejemplos

```rust
use axum::extract::ws::{WebSocketUpgrade, WebSocket, Message};

async fn ws(upgrade: WebSocketUpgrade) -> impl IntoResponse {
    upgrade.on_upgrade(eco)
}

async fn eco(mut socket: WebSocket) {
    while let Some(Ok(Message::Text(t))) = socket.recv().await {
        socket.send(Message::Text(format!("eco: {t}").into())).await.ok();
    }
}
```

```javascript
const ws = new WebSocket("ws://localhost:5150/ws");
ws.onmessage = (e) => console.log(e.data);
ws.onopen = () => ws.send("hola");     // → "eco: hola"
```

## Para profundizar

WebSocket (RFC 6455) es un protocolo de comunicación **bidireccional y *full-duplex*** sobre una única conexión TCP de larga duración, establecida mediante un *upgrade* desde HTTP/1.1. Tras el *handshake*, ambos extremos intercambian **frames** (de texto, binarios, de control `ping`/`pong`/`close`) en cualquier momento.

- **Casos de uso**: chats, edición colaborativa, juegos y cualquier escenario de baja latencia en ambos sentidos. Si solo envía el servidor, SSE es más simple.
- **En axum**: el extractor `WebSocketUpgrade` y `on_upgrade(|socket| ...)` lanzan una tarea por conexión. `socket.split()` separa emisor y receptor para leer y escribir de forma concurrente.
- **Responsabilidades de la aplicación**: autenticación (en el *handshake*, por cookie o *token*, porque el navegador no permite cabeceras personalizadas), *heartbeats* para detectar conexiones muertas, reconexión en el cliente, *backpressure* y límites de tamaño de mensaje.
- **Escalado**: las conexiones tienen estado y viven en un proceso concreto. Con varias réplicas se necesita un bus de mensajes compartido y, a veces, afinidad de sesión en el balanceador.
