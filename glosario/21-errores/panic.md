# Panic

> Lección [21 · Manejo de errores](../../samples/21-errores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **panic** detiene el programa (o el hilo actual) de inmediato, mostrando un mensaje. Es la reacción de Rust ante un **bug**: una situación que nunca debería pasar si el código fuera correcto.

Lo provocan `panic!("mensaje")`, `unwrap()` sobre un `None` o un `Err`, una posición que no existe en una lista o un overflow en modo debug.

Úsalo solo para errores de programación. Los fallos esperados (el usuario escribe mal un dato, un archivo no existe) se tratan con `Result`.

## Ejemplos

```rust
let v = vec![1, 2, 3];
v[10];                          // panic: index out of bounds
panic!("estado imposible: {}", 42);
```

## Para profundizar

Un *panic* señala un **error irrecuperable**, es decir, un bug: se ha violado una invariante del programa. Por defecto deshace la pila del hilo (*unwinding*) ejecutando los `drop` pendientes; si ocurre en el hilo principal, el proceso termina con código 101.

- **Causas**: `panic!`, `unreachable!`, `todo!`, `unwrap`/`expect` sobre `None`/`Err`, indexación fuera de rango, overflow aritmético en `dev`, división entera por cero.
- **Alcance**: afecta a un solo hilo. `thread::spawn(...).join()` devuelve `Err` si el hilo hizo panic, y tokio aísla los panics de cada tarea.
- **`panic = "abort"`** en el perfil termina el proceso sin *unwinding*: binarios más pequeños, pero sin limpieza.
- **Criterio**: `Result` para errores esperables (entrada del usuario, red, E/S); `panic` para estados que indican un bug. No debe usarse como mecanismo de control de flujo (`catch_unwind` existe para aislar fallos, no para eso).
