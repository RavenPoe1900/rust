# Consumidor

> Lección [31 · Consumidores, más adaptadores e iterador propio](../../samples/31-consumidores-iterador-propio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **consumidor** es un método que **recorre el iterador hasta el final** y produce un resultado. Es lo que pone en marcha una cadena de adaptadores:

```rust
let total: i32 = numeros.iter().sum();
let cuantos = numeros.iter().filter(|n| **n > 3).count();
let primero = numeros.iter().find(|n| **n > 3);   // Some(4)
```

Los más usados: `collect` (construir un `Vec`, `String`...), `sum`, `count`, `max`, `min`, `find`, `any`, `all`, `position` y `fold` (como `reduce` de JS). Un bucle `for` también consume el iterador.

## Ejemplos

```rust
let v = vec![3, 1, 4, 1, 5];
let total: i32 = v.iter().sum();             // 14
let hay_grandes = v.iter().any(|n| *n > 4);  // true
let primero_par = v.iter().find(|n| *n % 2 == 0); // Some(&4)
```

## Para profundizar

Un consumidor (*consuming adaptor*) es un método de `Iterator` que llama a `next()` repetidamente hasta agotar el iterador (o hasta un cortocircuito) y produce un valor final. Es el que ejecuta toda la cadena perezosa.

- **Agregación**: `sum`, `product`, `count`, `min`/`max`, `min_by_key`, `fold`, `reduce`.
- **Búsqueda con cortocircuito**: `find`, `position`, `any`, `all`, `find_map`. Se detienen en cuanto conocen el resultado.
- **Recolección**: `collect`, `partition`, `unzip`, `last`, `nth`.
- **Efectos**: `for_each`, `try_for_each`. Un bucle `for` es el consumidor más habitual.
- **Propiedad**: el consumidor toma el iterador por valor (`self`); con `by_ref()` se puede consumir solo una parte y seguir usándolo después.
