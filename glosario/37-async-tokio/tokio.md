# tokio

> Lección [37 · Async con Tokio](../../samples/37-async-tokio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Tokio** es el runtime async más usado de Rust: el que ejecuta las funciones `async`. Lo usan Axum y Loco.

```toml
tokio = { version = "1", features = ["full"] }
```

Además del runtime (`#[tokio::main]`, `#[tokio::test]`), trae versiones async de todo lo que espera: `tokio::time::sleep`, `tokio::fs` (archivos), `tokio::net` (red), canales y `Mutex` async, y utilidades como `join!`, `select!`, `spawn` y `timeout`.

Por defecto usa un hilo por núcleo de la CPU y reparte entre ellos todas las tareas.

## Ejemplos

```rust
use tokio::time::{sleep, timeout, Duration};

sleep(Duration::from_secs(1)).await;
let r = timeout(Duration::from_secs(2), operacion_lenta()).await; // Err si tarda más
```

## Para profundizar

Tokio es el runtime async de referencia del ecosistema Rust. Ofrece un planificador *multi-thread* con *work stealing*, E/S de red y de archivos no bloqueante, temporizadores, primitivas de sincronización async y utilidades para servidores.

- **Módulos principales**: `tokio::net` (TCP/UDP), `tokio::time` (`sleep`, `timeout`, `interval`), `tokio::sync` (`Mutex`, `RwLock`, `Semaphore`, canales `mpsc`/`oneshot`/`broadcast`/`watch`), `tokio::task` (`spawn`, `spawn_blocking`, `JoinSet`) y `tokio::signal`.
- **Ecosistema**: hyper, axum, tonic, reqwest, sqlx y Loco se construyen sobre él.
- **Features**: son granulares (`rt-multi-thread`, `macros`, `net`, `time`, `sync`...); `features = ["full"]` las activa todas.
- **Depuración**: `tokio-console` muestra en tiempo real el estado de las tareas.
