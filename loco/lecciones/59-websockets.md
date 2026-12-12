# 59 · WebSockets (con axum)

> Código de la lección: [tienda/src/controllers/tiempo_real.rs](../tienda/src/controllers/tiempo_real.rs) · feature `ws` de axum en [tienda/Cargo.toml](../tienda/Cargo.toml)
> Probar (con el servidor arrancado): `websocat ws://localhost:5150/ws/eco` (escribe algo y recibes `eco: ...`), o el JavaScript de la sección 4 en la consola del navegador.

<!-- nav -->
[← 58 · Deploy con Docker](58-deploy.md) · [Índice](../../README.md#hoja-de-ruta) · [60 · OpenAPI con utoipa →](60-openapi.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **WebSocket** y en qué se diferencia de HTTP y de SSE;
- el **handshake**: cómo una petición HTTP se convierte en un WebSocket (`101 Switching Protocols`);
- cómo se escribe un servidor WebSocket en Loco usando **axum** directamente: `WebSocketUpgrade`, `on_upgrade`, `recv`, `send`;
- los tipos de mensaje (**texto**, **binario**, **cierre**...);
- cómo conectarse desde el **navegador**;
- un **chat**: reenviar lo que escribe uno a todos, con `broadcast` y `tokio::select!`.

Usa lo visto en las lecciones [55](55-live-updates-sse.md) (SSE y broadcast), [37](../../samples/37-async-tokio/README.md) (tareas async) y [38](../../samples/38-api-axum/README.md) (handlers de axum).

---

## Conceptos desde cero

### 1. Una conversación en los dos sentidos

- **HTTP**: el cliente pregunta y el servidor responde. El servidor no puede hablar primero.
- **SSE** (lección 55): el servidor puede enviar avisos, pero solo **en un sentido** (servidor → navegador).
- **WebSocket**: una conexión que queda **abierta** y por la que **los dos** pueden enviar mensajes **cuando quieran**.

**Analogía:** HTTP es mandar cartas (cada carta, una respuesta). SSE es escuchar la radio. Un WebSocket es una **llamada telefónica**: la línea queda abierta y cualquiera de los dos habla cuando quiere.

| | HTTP | SSE | WebSocket |
|---|---|---|---|
| Quién envía | el cliente pregunta, el servidor responde | solo el servidor (tras conectar) | **los dos**, cuando quieran |
| La conexión | se cierra tras la respuesta | queda abierta | queda abierta |
| Datos | texto o binario | solo texto | texto o binario |
| Reconexión automática | — | sí (el navegador) | no: hay que programarla |
| Úsalo para | casi todo | avisos, notificaciones, feeds | chats, juegos, edición colaborativa |

Si solo necesitas avisar al navegador, **SSE es más sencillo**. WebSocket cuando el cliente también envía mensajes con frecuencia.

### 2. El handshake: de HTTP a WebSocket

Un WebSocket **empieza como una petición HTTP normal** con unas cabeceras especiales que piden "cambiemos de protocolo". Si el servidor acepta, responde **`101 Switching Protocols`** y, desde ese momento, la misma conexión deja de hablar HTTP y pasa a hablar WebSocket. A esto se le llama **handshake** ("apretón de manos").

Con el servidor real:

```text
$ curl -i localhost:5150/ws/eco \
    -H 'Connection: Upgrade' -H 'Upgrade: websocket' \
    -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ=='
HTTP/1.1 101 Switching Protocols
connection: upgrade
upgrade: websocket
sec-websocket-accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=
```

- `Upgrade: websocket`: "quiero cambiar a WebSocket".
- `Sec-WebSocket-Key`: un valor aleatorio del cliente. El servidor responde con `sec-websocket-accept`, calculado a partir de él, para demostrar que entiende WebSocket (no es seguridad, es una comprobación).

Una petición **normal** (sin esas cabeceras) se rechaza:

```text
$ curl -i localhost:5150/ws/eco
HTTP/1.1 400 Bad Request

Connection header did not include 'upgrade'
```

Las direcciones de un WebSocket empiezan por **`ws://`** (o **`wss://`**, cifrado, como `https://`).

### 3. El servidor: `WebSocketUpgrade` y `on_upgrade`

Loco 1.4 **no trae** una capa propia para WebSockets, pero no la necesita: una app de Loco es un `Router` de axum (lección 38), y axum sí los soporta (con la feature `ws` en `Cargo.toml`: `axum = { version = "0.8", features = ["ws"] }`).

[`tiempo_real.rs`](../tienda/src/controllers/tiempo_real.rs):

```rust
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};

// 1. El handler HTTP: solo hace el handshake
async fn conectar(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(eco)
}

// 2. La conversación: una tarea async por cliente
async fn eco(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        let respuesta = match msg {
            Message::Text(t) => Message::Text(format!("eco: {t}").into()),
            Message::Close(_) => break,
            otro => otro,                 // binario o ping: se devuelve igual
        };
        if socket.send(respuesta).await.is_err() {
            break;                        // el cliente se desconectó
        }
    }
}

pub fn routes() -> Routes {
    Routes::new().prefix("/ws").add("/eco", get(conectar))
}
```

1. **`WebSocketUpgrade`** es un extractor: comprueba las cabeceras del handshake (si faltan, responde 400 como vimos).
2. **`ws.on_upgrade(eco)`** responde `101` y, cuando la conexión ya es WebSocket, ejecuta `eco` como **una tarea async aparte** (lección 37), con el `socket` de ese cliente.
3. **`socket.recv().await`** espera el siguiente mensaje. Devuelve `None` cuando la conexión se cierra; por eso `while let Some(Ok(msg))` repite mientras lleguen mensajes.
4. **`socket.send(...)`** envía un mensaje. Si falla, el cliente ya no está.

Prueba real con un cliente mínimo:

```text
HTTP/1.1 101 Switching Protocols
enviado 'hola'        → recibido (texto) 'eco: hola'
enviado '¿me oyes?'   → recibido (texto) 'eco: ¿me oyes?'
enviado binario b'\x01\x02\x03' → recibido (binario) b'\x01\x02\x03'
```

Al enviar un mensaje de cierre, el bucle hace `break`, la función termina y la conexión se cierra.

### 4. Los mensajes

| `Message::` | Qué es |
|---|---|
| `Text(...)` | texto (UTF-8). Lo más habitual; a menudo, JSON |
| `Binary(...)` | bytes (imágenes, audio, datos comprimidos) |
| `Close(...)` | "voy a cerrar la conexión" |
| `Ping(...)` / `Pong(...)` | comprobar que el otro sigue ahí; axum responde los ping automáticamente |

Para mensajes con estructura, lo normal es enviar **JSON** en un `Text` y convertirlo con serde (lección 34): `serde_json::from_str::<MiMensaje>(&t)`.

**Desde el navegador**, WebSocket viene incluido. En la consola (F12) de una página de `localhost:5150`:

```js
const ws = new WebSocket("ws://localhost:5150/ws/eco");
ws.onmessage = (e) => console.log("recibido:", e.data);
ws.onopen = () => ws.send("hola desde el navegador");
// → recibido: eco: hola desde el navegador
```

### 5. Un chat: lo que escribe uno, para todos

El eco solo habla con **su** cliente. En un chat, lo que escribe uno debe llegar a **todos**. Se combina el WebSocket con un canal **`broadcast`** (como el `Broadcaster` de la lección 55). Este ejemplo (ejecutado, en un servidor aparte en el puerto 5199):

```rust
use axum::{extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State}, response::Response, routing::get, Router};
use tokio::sync::broadcast;

async fn conectar(ws: WebSocketUpgrade, State(tx): State<broadcast::Sender<String>>) -> Response {
    ws.on_upgrade(move |socket| chat(socket, tx))
}

async fn chat(mut socket: WebSocket, tx: broadcast::Sender<String>) {
    let mut rx = tx.subscribe();                 // este cliente se suscribe al canal
    loop {
        tokio::select! {
            // algo que escribe ESTE cliente → al canal, para todos
            msg = socket.recv() => match msg {
                Some(Ok(Message::Text(t))) => { let _ = tx.send(format!("alguien dice: {t}")); }
                Some(Ok(_)) => {}
                _ => break,                      // cerrado o error
            },
            // algo que llega del canal → a este cliente
            Ok(texto) = rx.recv() => {
                if socket.send(Message::Text(texto.into())).await.is_err() { break; }
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let (tx, _) = broadcast::channel::<String>(32);
    let app = Router::new().route("/ws/chat", get(conectar)).with_state(tx);
    let oyente = tokio::net::TcpListener::bind("127.0.0.1:5199").await.unwrap();
    axum::serve(oyente, app).await.unwrap();
}
```

Con tres clientes conectados (ana, luis, eva) y ana enviando `"hola a todos"`:

```text
ana recibe: 'alguien dice: hola a todos'
luis recibe: 'alguien dice: hola a todos'
eva recibe: 'alguien dice: hola a todos'
```

- Cada cliente tiene su tarea, y cada tarea **espera dos cosas a la vez**: un mensaje de su cliente o uno del canal. **`tokio::select!`** espera varias operaciones y ejecuta la rama de la que **termine primero**.
- `move |socket| chat(socket, tx)` es un closure (lección 29) que se lleva el emisor `tx` para dárselo a la tarea.
- `with_state(tx)` comparte el emisor con todos los handlers (en Loco, se guardaría en `ctx.shared_store`, como el `Broadcaster`).
- Ana también recibe su propio mensaje: lo envió al canal y está suscrita a él.

Como en la lección 55, el canal vive **en memoria**: con varios servidores, cada uno tendría su propio chat.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Conectarse a `/ws/eco` desde la consola del navegador (sección 4) o con `websocat` | El eco y el handshake (secciones 2 y 3) |
| 🟡 Intermedio | Leer [tiempo_real.rs](../tienda/src/controllers/tiempo_real.rs) y cambiar la respuesta (por ejemplo, el texto en mayúsculas) | `recv`, `send` y `match` sobre `Message` (secciones 3 y 4) |
| 🔴 Avanzado | Añadir a la tienda una ruta `/ws/chat` como la de la sección 5, guardando el `Sender` en `shared_store` | Chat con `broadcast` y `select!` (sección 5) |

**Del código, lo que no se ha explicado arriba:**
- `format!("eco: {t}").into()`: en axum 0.8, `Message::Text` no guarda un `String` sino un tipo propio (`Utf8Bytes`); `.into()` hace la conversión.
- El test `l41_websocket_handshake` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs) solo comprueba que una petición normal se rechaza con un error 4xx; el cliente de pruebas de Loco no habla WebSocket.
- `websocat` es una herramienta de terminal para WebSockets (como `curl`, pero para `ws://`); no viene instalada.

## Si vienes de NestJS

| NestJS | Loco (axum) |
|---|---|
| `@WebSocketGateway()` | un handler con `WebSocketUpgrade` + `on_upgrade` |
| `@SubscribeMessage('evento')` | `match` sobre los mensajes recibidos (con un campo `tipo` en el JSON) |
| `client.emit(...)` | `socket.send(Message::Text(...))` |
| `server.emit(...)` a todos | `tx.send(...)` en un `broadcast` + cada tarea reenvía |
| rooms de Socket.IO | un canal `broadcast` por sala (o el crate `socketioxide` si el cliente usa Socket.IO) |
| `handleDisconnect` | el código después del bucle (cuando `recv` devuelve `None`) |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `400 Connection header did not include 'upgrade'` | Se abrió la ruta como una página normal | Conectarse con un cliente WebSocket (`ws://...`) |
| `WebSocketUpgrade` no existe / no compila | Falta la feature | `axum = { ..., features = ["ws"] }` |
| El navegador no conecta desde una página `https://` | Usa `ws://` (sin cifrar) | `wss://` detrás de HTTPS |
| El servidor sigue intentando enviar a un cliente que se fue | No se comprueba el error de `send` | `if socket.send(...).await.is_err() { break; }` |
| Solo un servidor recibe los mensajes del chat | El canal `broadcast` vive en memoria | Un solo proceso, o Redis pub/sub entre servidores |
| La conexión se corta sola tras un rato | Proxies que cierran conexiones inactivas | Enviar `Ping` periódicos |

## Cómo funciona por dentro

**Una conexión TCP reutilizada.** El handshake es HTTP sobre una conexión TCP. Tras el `101`, esa misma conexión se usa para **tramas** WebSocket: pequeños bloques con una cabecera de 2 a 14 bytes (tipo de mensaje, longitud) y los datos. Los mensajes del cliente al servidor van además "enmascarados" con 4 bytes aleatorios, para que proxies antiguos no los confundan con HTTP.

**Una tarea por cliente, muy barata.** `on_upgrade` lanza una tarea de tokio por conexión. Mientras espera en `recv().await` no ocupa ningún hilo (lección 37): una tarea dormida cuesta unos pocos KB de memoria. Por eso un solo servidor puede mantener decenas de miles de WebSockets abiertos.

**`select!` cancela la rama que pierde.** Cuando una de las operaciones de `tokio::select!` termina, las demás se cancelan y el bucle vuelve a empezar, esperando de nuevo las dos. Así la tarea reacciona tanto a su cliente como al canal sin necesitar dos hilos.

## Resumen

- Un **WebSocket** es una conexión abierta en la que **cliente y servidor** envían mensajes cuando quieren. Para avisos en un solo sentido, **SSE** es más simple.
- Empieza con un **handshake** HTTP: `Upgrade: websocket` → `101 Switching Protocols`.
- En Loco se usa **axum** directamente (feature `ws`): extractor **`WebSocketUpgrade`** + **`on_upgrade(funcion)`**; dentro, **`socket.recv()`** y **`socket.send()`** en un bucle.
- Mensajes: `Text`, `Binary`, `Close`, `Ping`/`Pong`. Para datos con estructura, JSON en `Text`.
- Para un chat: un canal **`broadcast`** compartido y **`tokio::select!`** para atender a la vez al cliente y al canal.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[WebSocket](../../glosario/59-websockets/websocket.md) · [Handshake](../../glosario/59-websockets/handshake.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 58 · Deploy con Docker](58-deploy.md) · [Índice](../../README.md#hoja-de-ruta) · [60 · OpenAPI con utoipa →](60-openapi.md)
<!-- /nav -->
