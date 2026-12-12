# Broadcast

> Lección [55 · Actualizaciones en vivo: Turbo Streams sobre SSE](../../loco/lecciones/55-live-updates-sse.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Broadcast** (difusión) es enviar **un mensaje a todos los que escuchan** un canal, como una emisora de radio. En Loco, el `Broadcaster` tiene canales por nombre: cada conexión SSE se suscribe (`subscribe` o `sse`) y `broadcast(canal, mensaje)` lo entrega a todas. Vive en la memoria del proceso: con varios servidores, cada uno solo llega a sus conexiones.

## Ejemplos

```rust
broadcaster.broadcast(STREAM, TurboStream::append("lista-productos", html));
// todos los navegadores con la página abierta añaden el <li> nuevo
```

## Para profundizar

El *broadcast* (difusión) entrega cada mensaje publicado a **todos** los suscriptores activos (patrón *publish/subscribe*). En tiempo real, sirve para notificar a todos los clientes conectados un cambio de estado.

- **Primitiva**: `tokio::sync::broadcast` es un canal con capacidad acotada y varios receptores; cada suscriptor recibe una copia (`T: Clone`). Un receptor lento que se queda atrás recibe `RecvError::Lagged(n)` y pierde mensajes, en lugar de bloquear al emisor.
- **Alcance**: un canal en memoria solo llega a los clientes conectados a **ese proceso**. Con varias réplicas hace falta un bus externo (Redis Pub/Sub, NATS, PostgreSQL `LISTEN/NOTIFY`) que cada réplica reenvíe a sus clientes locales.
- **Entrega**: es *best effort* (como máximo una vez); un cliente desconectado pierde los eventos. Para garantizarla, el cliente debe resincronizar su estado al reconectarse.
