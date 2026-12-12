# Canal (mpsc)

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **canal** es un tubo para **enviar valores de un hilo a otro**. Tiene un emisor (`tx`), que envía con `send`, y un receptor (`rx`), que recibe:

```rust
let (tx, rx) = std::sync::mpsc::channel();
std::thread::spawn(move || tx.send("hola").unwrap());
println!("{}", rx.recv().unwrap());
```

`mpsc` significa *multiple producer, single consumer*: varios emisores (con `tx.clone()`), un receptor. Es como un buzón.

El valor enviado **se mueve** al otro hilo, así que nunca hay dos hilos tocando lo mismo. El receptor deja de esperar cuando **todos** los emisores han desaparecido: por eso a menudo hay que hacer `drop(tx)` del emisor original.

## Ejemplos

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send(format!("hola desde {id}")).unwrap());
}
drop(tx); // cerramos el emisor original para que el bucle termine
for msg in rx { println!("{msg}"); }
```

## Para profundizar

Un canal es una cola segura entre hilos que comunica productores y consumidores por **paso de mensajes**, en lugar de compartir memoria. `std::sync::mpsc` (*multiple producer, single consumer*) devuelve un par `(Sender<T>, Receiver<T>)`.

- **Variantes**: `channel()` (sin límite) y `sync_channel(n)` (con capacidad acotada: `send` se bloquea cuando está lleno, lo que aplica *backpressure*).
- **Propiedad**: enviar un valor **lo mueve** al canal, así que no puede haber accesos concurrentes a él.
- **Cierre**: cuando todos los `Sender` se destruyen, `recv()` devuelve `Err` y el bucle `for msg in rx` termina. Si no se destruye un `Sender`, el consumidor espera indefinidamente.
- **Alternativas**: `crossbeam-channel` (varios consumidores, más rápido) y en async `tokio::sync::{mpsc, oneshot, broadcast, watch}`.
