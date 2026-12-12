# Tipo compuesto

> Lección [11 · Tuplas y arrays](../../samples/11-tuplas-arrays/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **tipo compuesto** agrupa **varios valores** en uno solo. Los dos más básicos son:

- la **tupla**: valores de tipos distintos, como `("Ana", 30, true)`;
- el **array**: valores del mismo tipo, como `[1, 2, 3]`.

Los dos tienen **tamaño fijo**: no se pueden añadir ni quitar elementos. Para una lista que crezca existe `Vec` (lección 20).

## Ejemplos

```rust
let persona: (&str, u32) = ("Ana", 30); // tupla
let notas: [u8; 3] = [7, 9, 10];        // array
```

## Para profundizar

Los tipos compuestos primitivos agrupan varios valores en uno solo con tamaño conocido al compilar: las **tuplas** (heterogéneas) y los **arrays** (homogéneos). Ambos se almacenan de forma contigua (*inline*), sin reserva en el heap.

- **`Copy` condicional**: una tupla o un array es `Copy` si todos sus elementos lo son.
- **Comparación y orden**: implementan `PartialEq`, `Ord`, `Hash`, `Debug`... cuando sus elementos los implementan, comparando en orden lexicográfico.
- **Para datos con nombre** se usan `struct`; para tamaño variable, `Vec<T>`.
