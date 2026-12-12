# Arc

> Lección [35 · Smart pointers](../../samples/35-smart-pointers/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`Arc<T>` (*Atomically Reference Counted*) es igual que `Rc`: un valor con **varios dueños** y un contador que lo libera cuando llega a 0. La diferencia es que su contador es **atómico**: se puede cambiar desde varios hilos a la vez sin errores.

```rust
let config = Arc::new(String::from("datos"));
let para_el_hilo = Arc::clone(&config);
std::thread::spawn(move || println!("{para_el_hilo}"));
```

Úsalo para **compartir datos entre hilos**. Como `Rc`, es solo de lectura: para modificar entre hilos se combina con un `Mutex` (`Arc<Mutex<T>>`). En Axum y Loco se usa para compartir la configuración y la base de datos entre peticiones.

## Ejemplos

```rust
use std::sync::Arc;
use std::thread;

let datos = Arc::new(vec![1, 2, 3]);
let copia = Arc::clone(&datos);
thread::spawn(move || println!("{:?}", copia)).join().unwrap();
```

## Para profundizar

`Arc<T>` (*Atomically Reference Counted*) es la versión de `Rc<T>` segura entre hilos: sus contadores usan operaciones atómicas. Es `Send + Sync` si `T: Send + Sync`.

- **Coste**: cada `clone` y `drop` es una operación atómica, más costosa que en `Rc`, especialmente si muchos núcleos compiten por el mismo contador.
- **Inmutabilidad**: como `Rc`, solo permite acceso compartido. Para mutar se combina con `Mutex<T>`, `RwLock<T>` o tipos atómicos (`AtomicUsize`).
- **Patrón en servidores**: el estado compartido de la aplicación (`Arc<AppState>`) se clona en cada handler o tarea; un pool de conexiones ya contiene un `Arc` internamente.
- **Utilidades**: `Arc::make_mut` (*clone-on-write*), `Arc::try_unwrap` (recupera el valor si es la última referencia) y `Arc<str>`/`Arc<[T]>` para datos inmutables compartidos.
