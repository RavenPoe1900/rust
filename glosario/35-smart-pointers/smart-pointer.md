# Smart pointer

> Lección [35 · Smart pointers](../../samples/35-smart-pointers/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **puntero** es un valor que guarda la **dirección de memoria** de otro valor: no es el dato, es "dónde encontrarlo". Una referencia `&x` es un puntero.

Un **smart pointer** (puntero inteligente) es un puntero que además **hace trabajo por su cuenta**: es dueño del dato, lo libera cuando ya no se usa (trait `Drop`), cuenta cuántos lo usan o comprueba reglas. Se usa casi como el valor de dentro gracias al trait `Deref`.

`String` y `Vec` son smart pointers. Los de la librería estándar para casos concretos son `Box` (un valor en el heap), `Rc` y `Arc` (varios dueños) y `RefCell` (modificar algo compartido).

## Ejemplos

```rust
let b = Box::new(5);
println!("{}", *b + 1);   // se usa como el valor: 6
```

## Para profundizar

Un *smart pointer* es un tipo que se comporta como un puntero (implementa `Deref` y a menudo `DerefMut`) y añade semántica de propiedad o comportamiento adicional, normalmente con su propia lógica de liberación en `Drop`.

- **Catálogo**: `Box<T>` (propiedad única en el heap), `Rc<T>`/`Arc<T>` (propiedad compartida con conteo de referencias), `Weak<T>` (referencia no propietaria), `Cell`/`RefCell` (mutabilidad interior), `Mutex`/`RwLock` (sincronización), `Cow<T>` (préstamo o propiedad según el caso). `String` y `Vec` también lo son.
- **Deref coercion**: `&Box<String>` se convierte automáticamente en `&String` y en `&str`, así que los smart pointers resultan transparentes al llamar a funciones.
- **Composición**: se combinan según la necesidad: `Rc<RefCell<T>>` (compartido y mutable en un hilo), `Arc<Mutex<T>>` (lo mismo entre hilos).
