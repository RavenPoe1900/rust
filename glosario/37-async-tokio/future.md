# Future

> Lección [37 · Async con Tokio](../../samples/37-async-tokio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **Future** es lo que devuelve una función `async`: un valor que representa **un trabajo que todavía no se ha hecho**, como el ticket de un pedido.

```rust
let futuro = buscar_usuario(1);   // no se ejecuta nada
let u = futuro.await;             // ahora sí
```

A diferencia de las Promises de JavaScript, que empiezan al crearse, un Future **no hace nada hasta que alguien le hace `.await`** (o lo lanza con `tokio::spawn`). Si lo olvidas, el compilador avisa: `futures do nothing unless you .await or poll them`.

## Ejemplos

```rust
use tokio::join;

let a = pedir_usuario(1);  // Future, sin ejecutar
let b = pedir_usuario(2);  // Future, sin ejecutar
let (u1, u2) = join!(a, b); // los dos a la vez, como Promise.all
```

## Para profundizar

Un `Future` es un valor que representa un cómputo asíncrono. Su trait tiene un único método: `fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output>`, que devuelve `Poll::Ready(valor)` o `Poll::Pending`.

- **Modelo *poll* (por demanda)**: el runtime llama a `poll`. Si devuelve `Pending`, el Future registra el `Waker` del contexto y el runtime no vuelve a consultarlo hasta que el recurso (un socket o un temporizador) lo despierta.
- **Perezoso y sin coste añadido**: no hay reserva de memoria por Future ni hilo asociado; componer Futures produce una sola máquina de estados.
- **`Pin`**: los Futures generados por `async` pueden contener referencias a sí mismos, así que no deben moverse una vez iniciados. `Pin` lo garantiza (`Box::pin`, `tokio::pin!`).
- **Combinación**: `join!` (todos a la vez), `select!` (el primero que termine, cancelando los demás), `try_join!` y `futures::stream` para secuencias asíncronas.
