# SSE

> Lección [55 · Actualizaciones en vivo: Turbo Streams sobre SSE](../../loco/lecciones/55-live-updates-sse.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**SSE** (*Server-Sent Events*) es una forma de que el **servidor envíe avisos al navegador**: una respuesta HTTP que **no termina** (`content-type: text/event-stream`) y por la que el servidor escribe un mensaje `data: ...` cada vez que hay novedades. Solo funciona en un sentido (servidor → navegador); para los dos sentidos están los WebSockets. En Loco: `Broadcaster::sse(canal)`.

## Ejemplos

```javascript
// en el navegador
const fuente = new EventSource("/api/eventos");
fuente.onmessage = (e) => console.log("nuevo evento:", e.data);
```

```text
# lo que envía el servidor, en texto plano
data: {"producto": "Teclado"}

data: {"producto": "Ratón"}
```

## Para profundizar

SSE (*Server-Sent Events*, parte del estándar HTML) es un mecanismo de *streaming* **unidireccional** del servidor al cliente sobre una respuesta HTTP de larga duración con `Content-Type: text/event-stream`. El servidor escribe eventos de texto (`event:`, `data:`, `id:`, `retry:`) separados por una línea en blanco.

- **Cliente**: la API `EventSource` del navegador gestiona la conexión, la **reconexión automática** y la reanudación, enviando la cabecera `Last-Event-ID` para recuperar eventos perdidos.
- **Frente a WebSocket**: SSE es más simple, funciona sobre HTTP normal (*proxies*, autenticación por cookie, HTTP/2) y solo transmite del servidor al cliente; el cliente envía datos con peticiones normales.
- **Límites**: en HTTP/1.1 los navegadores permiten unas 6 conexiones por dominio (con HTTP/2 desaparece el problema) y solo transmite texto (UTF-8).
- **Operación**: *proxies* y balanceadores pueden cortar las conexiones inactivas; se mitiga con eventos de *keep-alive* periódicos (axum: `Sse::keep_alive`).
