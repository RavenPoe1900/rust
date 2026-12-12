# Mutex

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **`Mutex`** (*mutual exclusion*) es un **candado** que protege un dato: para usarlo hay que cerrarlo con `lock()`, y solo un hilo puede tenerlo cerrado a la vez. Los demás esperan su turno. Como el pestillo del baño de un avión.

```rust
let contador = Mutex::new(0);
{
    let mut valor = contador.lock().unwrap();
    *valor += 1;
}   // el candado se abre solo aquí
```

El dato está **dentro** del `Mutex`: no se puede tocar sin el candado. Y el candado se abre solo cuando el guardián que devuelve `lock()` sale del bloque. Para compartirlo entre hilos se envuelve en un `Arc`: `Arc<Mutex<T>>`.

## Ejemplos

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let contador = Arc::new(Mutex::new(0));
let hilos: Vec<_> = (0..10).map(|_| {
    let c = Arc::clone(&contador);
    thread::spawn(move || *c.lock().unwrap() += 1)
}).collect();

for h in hilos { h.join().unwrap(); }
println!("{}", *contador.lock().unwrap()); // 10
```

## Para profundizar

`Mutex<T>` (*mutual exclusion*) protege un dato para que solo un hilo lo acceda a la vez. A diferencia de C o Java, en Rust el mutex **contiene** el dato: es imposible acceder a él sin adquirir el candado.

- **`lock()`** bloquea hasta obtener el candado y devuelve un `MutexGuard<T>` (que da acceso con `Deref`/`DerefMut`). El candado se libera al hacer drop del guard (RAII).
- **Envenenamiento**: si un hilo hace panic mientras tiene el candado, el mutex queda marcado y los siguientes `lock()` devuelven `Err(PoisonError)`.
- **Buenas prácticas**: mantener el guard el menor tiempo posible, no hacer E/S mientras se tiene y evitar adquirir varios mutex en órdenes distintos (*deadlock*).
- **Variantes**: `RwLock` (varios lectores o un escritor), `parking_lot::Mutex` (más rápido y sin envenenamiento) y `tokio::sync::Mutex` (solo si el guard debe mantenerse a través de un `.await`).
