# Runtime async

> Lección [37 · Async con Tokio](../../samples/37-async-tokio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **runtime async** es el programa que **ejecuta los Futures**: decide cuál avanza, los pausa cuando esperan y los despierta cuando su espera termina.

JavaScript trae uno incluido (el *event loop*). **Rust no**: el lenguaje define `async` y `.await`, y el runtime se añade como una dependencia. El más usado es **Tokio**.

```rust
#[tokio::main]       // crea el runtime y ejecuta main dentro
async fn main() { ... }
```

Sin runtime, `async fn main` no compila.

## Ejemplos

```rust
#[tokio::main]
async fn main() {
    let s = saludar().await;
    println!("{s}");
}
```

## Para profundizar

Un runtime async es el componente que ejecuta Futures. Consta de un **ejecutor** (planifica las tareas y llama a `poll`) y un **reactor** (integra el sistema operativo mediante epoll, kqueue o IOCP para despertar las tareas cuando la E/S está lista), además de temporizadores.

- **Por qué no viene incluido**: Rust solo define el trait `Future`. El runtime es una librería, lo que permite elegir según el entorno: `tokio` (servidores), `smol`, `embassy` (sistemas embebidos) o `wasm-bindgen-futures` (navegador).
- **Arranque**: `#[tokio::main]` crea el runtime y ejecuta `main` con `block_on`. Por defecto es *multi-thread* (un hilo por núcleo con *work stealing*); `flavor = "current_thread"` usa uno solo.
- **Incompatibilidades**: los tipos de E/S de un runtime normalmente solo funcionan dentro de ese runtime; mezclar tokio con otro suele provocar panics (`there is no reactor running`).
