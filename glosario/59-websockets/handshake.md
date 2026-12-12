# Handshake

> Lección [59 · WebSockets (con axum)](../../loco/lecciones/59-websockets.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **handshake** ("apretón de manos") es el intercambio inicial con el que dos partes acuerdan cómo van a comunicarse. En WebSocket, el cliente envía una petición HTTP con `Upgrade: websocket` y una clave aleatoria; si el servidor acepta, responde `101 Switching Protocols` y desde ese momento la conexión deja de hablar HTTP y pasa a hablar WebSocket.

## Ejemplos

```http
GET /ws HTTP/1.1
Upgrade: websocket
Connection: Upgrade
Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==

HTTP/1.1 101 Switching Protocols
Upgrade: websocket
Connection: Upgrade
```

## Para profundizar

El *handshake* de WebSocket es la negociación inicial que convierte una conexión HTTP/1.1 en una conexión WebSocket. El cliente envía un `GET` con `Upgrade: websocket`, `Connection: Upgrade`, `Sec-WebSocket-Version: 13` y una `Sec-WebSocket-Key` aleatoria; el servidor responde `101 Switching Protocols` con `Sec-WebSocket-Accept`, que es el SHA-1 en base64 de la key concatenada con un GUID fijo.

- **Finalidad de la key**: demuestra que el servidor entiende el protocolo WebSocket (evita que un servidor HTTP cualquiera acepte la conexión por error). **No es un mecanismo de seguridad.**
- **Seguridad**: el servidor debe validar la cabecera `Origin` para evitar el *Cross-Site WebSocket Hijacking* (las cookies se envían automáticamente) y autenticar en este punto, antes de aceptar.
- **Negociación opcional**: subprotocolos (`Sec-WebSocket-Protocol`) y extensiones (`permessage-deflate` para compresión).
- **Infraestructura**: los *proxies* inversos (nginx) deben configurarse para reenviar las cabeceras `Upgrade` y `Connection`.
