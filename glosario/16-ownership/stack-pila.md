# Stack (pila)

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **stack** (pila) es una zona de memoria **muy rápida y ordenada**, como una pila de platos: lo último que entra es lo primero que sale.

Cada vez que se llama a una función, sus variables se colocan en el stack; cuando la función termina, se quitan todas de golpe. Solo puede guardar datos de **tamaño fijo conocido al compilar**: números, `bool`, `char`, tuplas y arrays de tamaño fijo, y los "tickets" (punteros) que apuntan al heap.

## Ejemplos

```rust
fn main() {
    let x = 42;        // i32: 4 bytes en el stack
    let p = (1.0, 2.0); // tupla de dos f64: 16 bytes en el stack
} // se liberan solas al salir
```

## Para profundizar

El *stack* es la región de memoria de cada hilo que almacena los *frames* de las llamadas a función: variables locales, argumentos y direcciones de retorno. Reservar en él es tan barato como mover un puntero, y lo liberado se reutiliza en orden LIFO.

- **Requisito**: el tamaño de cada valor debe conocerse al compilar (`Sized`). Por eso `str`, `[T]` y `dyn Trait` no pueden vivir directamente en el stack.
- **Tamaño limitado**: el hilo principal suele tener 8 MiB en Linux y los hilos creados con `thread::spawn`, 2 MiB por defecto. Arrays grandes o recursión profunda provocan *stack overflow*.
- **Localidad**: al ser contiguo y estar casi siempre en caché, el acceso es muy rápido. Esa es la razón de evitar reservas en el heap en el código crítico.
