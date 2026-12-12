# Copy

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Copy** es la característica de los tipos que **se copian solos** al asignarlos, en lugar de moverse. Después de `let y = x;`, las dos variables siguen siendo válidas.

Son `Copy` los tipos simples que caben enteros en el stack: los números (`i32`, `f64`...), `bool`, `char`, y las tuplas y arrays formados solo por ellos. **No** lo son los tipos con datos en el heap, como `String` o `Vec`.

La razón: copiar unos pocos bytes es tan barato como moverlos, y no hay memoria del heap que se pudiera liberar dos veces.

## Ejemplos

```rust
let x = 5;
let y = x;              // se copia
println!("{x} {y}");    // ok: 5 5
```

## Para profundizar

`Copy` es un *marker trait* que indica que duplicar un valor bit a bit produce una copia independiente y válida. Para estos tipos, la asignación y el paso por valor **copian** en lugar de mover, y el original sigue siendo utilizable.

- **Requisitos**: todos los campos deben ser `Copy` y el tipo no puede implementar `Drop`. Por eso `String`, `Vec` o `Box` no pueden ser `Copy`: duplicar el puntero crearía dos dueños del mismo buffer.
- **Implementación**: `#[derive(Clone, Copy)]` (todo tipo `Copy` debe ser también `Clone`).
- **Tipos `Copy`**: enteros, flotantes, `bool`, `char`, `&T` (las referencias compartidas), punteros crudos, y tuplas y arrays de tipos `Copy`. `&mut T` no lo es, porque debe ser exclusiva.
