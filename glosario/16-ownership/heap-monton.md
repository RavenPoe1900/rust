# Heap (montón)

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **heap** (montón) es una zona de memoria **flexible**, para datos cuyo tamaño puede cambiar o no se conoce al compilar: un texto que crece (`String`), una lista a la que se añaden elementos (`Vec`).

Funciona como un almacén: pides el espacio que necesitas, te dan la dirección (un **puntero**) y la guardas en el stack. Es más lento de gestionar que el stack, y alguien tiene que liberar ese espacio cuando ya no se usa. En Rust lo decide el ownership: se libera cuando el dueño sale de su ámbito.

## Ejemplos

```rust
let mut v = Vec::new(); // en el stack: puntero + longitud + capacidad
v.push(1);              // los elementos viven en el heap
v.push(2);              // puede crecer: el heap se amplía si hace falta
```

## Para profundizar

El *heap* es la memoria de reserva dinámica, gestionada por un *allocator* global (por defecto, el `malloc` del sistema). Se usa para datos cuyo tamaño se decide en ejecución o que deben sobrevivir al *frame* que los crea.

- **Tipos que lo usan**: `Box<T>`, `Vec<T>`, `String`, `HashMap`, `Rc`/`Arc`. En el stack queda solo un "manejador" (puntero más metadatos).
- **Coste**: cada reserva y liberación implica llamar al *allocator* y posible fragmentación. Se reduce reservando por adelantado (`Vec::with_capacity`) o reutilizando buffers.
- **Gestión**: el ownership determina exactamente cuándo se libera cada bloque, sin pausas de recolector de basura. Se puede sustituir el *allocator* global (p. ej. jemalloc o mimalloc) con `#[global_allocator]`.
