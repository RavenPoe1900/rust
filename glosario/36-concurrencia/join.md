# `join`

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`join()` hace que un hilo **espere a que otro termine**. Se llama sobre el `JoinHandle` que devuelve `thread::spawn`:

```rust
let h = std::thread::spawn(|| 2 + 2);
let resultado = h.join().unwrap();   // espera, y recoge lo que devolvió el hilo: 4
```

Devuelve un `Result`: `Ok(valor)` con lo que devolvió el hilo, o `Err` si el hilo hizo panic.

Sin `join`, si `main` termina antes que el hilo, el programa acaba y el hilo se corta a medias.

## Ejemplos

```rust
let h = std::thread::spawn(|| 2 + 2);
let resultado = h.join().unwrap(); // espera y recoge: 4
```

## Para profundizar

`join` bloquea al llamador hasta que el hilo (o la tarea) termina y devuelve su resultado. En `std`, `JoinHandle::join()` devuelve `Result<T, Box<dyn Any + Send>>`, donde el `Err` contiene el valor del panic si el hilo falló.

- **Hilos sin `join`**: al terminar `main`, el proceso finaliza aunque haya hilos en ejecución, que se interrumpen sin ejecutar sus `drop`.
- **En tokio**: `JoinHandle` es un Future; `.await` devuelve `Result<T, JoinError>` (falla si la tarea hizo panic o fue cancelada). Para varias tareas se usan `JoinSet` o las macros `join!`/`try_join!`.
- **Concurrencia estructurada**: `thread::scope` y `JoinSet` garantizan que ninguna tarea quede huérfana.
