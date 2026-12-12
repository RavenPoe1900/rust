# `Send` / `Sync`

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Son dos traits que el compilador **implementa solo** y que usa para saber qué se puede usar entre hilos:

- **`Send`**: el valor se puede **mover** a otro hilo. Casi todo lo es; `Rc` no.
- **`Sync`**: el valor se puede **compartir** (`&T`) entre varios hilos a la vez. `RefCell` no lo es; `Mutex` sí.

`thread::spawn` exige que lo que se lleva la closure sea `Send`. Si no lo es, no compila:

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
```

Casi nunca hay que pensar en ellos: son la razón por la que los errores de concurrencia aparecen al compilar y no al ejecutar.

## Ejemplos

```rust
use std::rc::Rc;

let dato = Rc::new(5);
std::thread::spawn(move || println!("{dato}"));
// ERROR: `Rc<i32>` cannot be sent between threads safely
// solución: usar Arc
```

## Para profundizar

`Send` y `Sync` son *auto traits* (el compilador los implementa automáticamente cuando todos los componentes de un tipo los implementan) que codifican la seguridad entre hilos en el sistema de tipos:

- **`Send`**: la propiedad del valor puede transferirse a otro hilo.
- **`Sync`**: es seguro compartir `&T` entre hilos. Formalmente, `T: Sync` si y solo si `&T: Send`.

- **Excepciones habituales**: `Rc<T>` no es ni `Send` ni `Sync`; `RefCell<T>` y `Cell<T>` son `Send` pero no `Sync`; `MutexGuard` no es `Send`; los punteros crudos no son ninguno de los dos.
- **Consecuencia**: `thread::spawn` y `tokio::spawn` exigen `Send`. Un error como ``Rc<..> cannot be sent between threads safely`` señala exactamente el componente problemático.
- **Implementación manual**: requiere `unsafe impl Send for T {}` y solo es correcta si se garantiza la seguridad a mano.
