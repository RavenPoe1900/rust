# Mutabilidad interior

> Lección [35 · Smart pointers](../../samples/35-smart-pointers/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Mutabilidad interior** es poder **modificar algo que desde fuera parece inmutable**, es decir, a través de un préstamo compartido `&` en vez de `&mut`.

```rust
let contador = RefCell::new(0);     // la variable no es mut
*contador.borrow_mut() += 1;        // pero su interior sí cambia
```

Normalmente Rust lo prohíbe: con `&` solo se puede leer. Algunos tipos lo permiten porque comprueban las reglas por su cuenta: `RefCell` (un hilo, comprueba al ejecutar y hace panic si fallan), `Mutex` y `RwLock` (varios hilos, esperan su turno) y `Cell` (para valores pequeños que se copian).

Se usa cuando el compilador no puede demostrar que algo es seguro, aunque lo sea.

## Ejemplos

```rust
use std::cell::Cell;

struct Pagina { visitas: Cell<u32> }
impl Pagina {
    fn ver(&self) {                       // &self, no &mut self
        self.visitas.set(self.visitas.get() + 1);
    }
}
```

## Para profundizar

La mutabilidad interior es el patrón que permite modificar un valor a través de una referencia compartida `&T`, trasladando la verificación de exclusividad de la compilación a la ejecución, o garantizándola por construcción. Todos los tipos que lo permiten se basan en `UnsafeCell<T>`, la única vía legal en Rust para mutar a través de `&`.

- **Un solo hilo**: `Cell<T>` (para tipos `Copy` o mediante `replace`/`take`, sin préstamos y sin coste), `RefCell<T>` (préstamos comprobados en ejecución) y `OnceCell<T>` (se inicializa una sola vez).
- **Varios hilos**: `Mutex<T>`, `RwLock<T>`, tipos atómicos (`AtomicU64`...) y `OnceLock<T>`/`LazyLock<T>`.
- **Cuándo usarla**: cachés, contadores, inicialización perezosa o estado compartido. Abusar de ella reintroduce los errores que el borrow checker evita, ahora como panics o bloqueos en ejecución.
