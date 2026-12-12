# Iterador

> Lección [20 · Colecciones: Vec, String, HashMap](../../samples/20-colecciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **iterador** es algo que entrega **elementos uno a uno**, a medida que se le piden. Lo usan, por ejemplo, los bucles `for`: cada vuelta pide el siguiente elemento hasta que no quedan más.

Se obtienen con métodos como `.iter()` (prestando cada elemento), `.chars()` (cada carácter de un texto) o `.split_whitespace()` (cada palabra). Se pueden encadenar transformaciones como `.map()` o `.filter()` y juntar el resultado con `.collect()`. Se explican a fondo en la lección 30.

## Ejemplos

```rust
let v = vec![1, 2, 3];
let mut it = v.iter();
it.next(); // Some(&1)
it.next(); // Some(&2)

let pares: Vec<i32> = v.iter().filter(|n| *n % 2 == 0).cloned().collect(); // [2]
```

## Para profundizar

Un iterador es cualquier tipo que implementa el trait `Iterator`, cuyo único método obligatorio es `fn next(&mut self) -> Option<Self::Item>`. Representa una secuencia que se produce bajo demanda.

- **Tres formas de iterar una colección**: `iter()` produce `&T`, `iter_mut()` produce `&mut T` e `into_iter()` produce `T` (consume la colección). `for` llama a `IntoIterator::into_iter`.
- **Abstracción de coste cero**: las cadenas de adaptadores se compilan a bucles equivalentes a los escritos a mano, y a menudo sin comprobaciones de límites.
- **Más de 70 métodos** se obtienen gratis al implementar `next`. Los traits relacionados (`DoubleEndedIterator`, `ExactSizeIterator`, `FusedIterator`) añaden `rev`, `len`, etc.
- **Crear iteradores propios**: implementar `Iterator` o usar `std::iter::from_fn` / `successors`.
