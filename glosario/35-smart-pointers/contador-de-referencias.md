# Contador de referencias

> Lección [35 · Smart pointers](../../samples/35-smart-pointers/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **contador de referencias** es una forma de saber **cuándo liberar un valor compartido**: se lleva la cuenta de cuántos dueños tiene, y se libera cuando la cuenta llega a 0.

```rust
let a = Rc::new(5);                       // cuenta = 1
let b = Rc::clone(&a);                    // cuenta = 2
drop(b);                                  // cuenta = 1
println!("{}", Rc::strong_count(&a));     // 1
```

Es lo que usan `Rc` (un hilo) y `Arc` (varios hilos). Su punto débil son los **ciclos**: si A apunta a B y B a A, la cuenta nunca llega a 0 y la memoria no se libera. Se evitan con `Weak`, una referencia que no cuenta.

## Ejemplos

```rust
use std::rc::Rc;

let a = Rc::new(5);
println!("{}", Rc::strong_count(&a)); // 1
let b = Rc::clone(&a);
println!("{}", Rc::strong_count(&a)); // 2
drop(b);
println!("{}", Rc::strong_count(&a)); // 1
```

## Para profundizar

El conteo de referencias es una técnica de gestión de memoria en la que cada asignación lleva un contador de propietarios. `Rc`/`Arc` mantienen dos contadores: **fuertes** (`strong_count`, mantienen vivo el valor) y **débiles** (`weak_count`, no lo mantienen).

- **Ciclo de vida**: cuando el contador fuerte llega a cero se destruye `T`; cuando además el débil llega a cero se libera la memoria del bloque de control.
- **`Weak<T>`**: se obtiene con `Rc::downgrade`. `upgrade()` devuelve `Option<Rc<T>>` (`None` si el valor ya se destruyó). Sirve para romper ciclos y para cachés que no deben mantener vivos los datos.
- **Determinismo**: a diferencia de un recolector de basura, la liberación ocurre exactamente en el último `drop`, pero los ciclos de referencias fuertes no se detectan.
