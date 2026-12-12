# Evaluación perezosa (lazy)

> Lección [30 · Iteradores: qué son, map, filter y pereza](../../samples/30-iteradores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Perezoso** (*lazy*) significa que un iterador **no hace ningún trabajo hasta que alguien pide los resultados**. Escribir `.map(...)` solo describe lo que habrá que hacer:

```rust
numeros.iter().map(|n| n * 2);   // no se ejecuta nada
// warning: unused `Map` that must be used
//   = note: iterators are lazy and do nothing unless consumed
```

El trabajo empieza al usar un consumidor (`collect`, `sum`, `for`...), y los elementos pasan **de uno en uno** por toda la cadena, sin crear listas intermedias (a diferencia de `.map()` en JS, que crea un array nuevo en cada paso).

Por eso los iteradores son tan rápidos como un bucle a mano y pueden ser infinitos: `(1..).take(5)` solo calcula 5 números.

## Ejemplos

```rust
let v = vec![1, 2, 3];
v.iter().map(|x| println!("{x}"));   // NO imprime nada (y el compilador avisa)

let primeros: Vec<u64> = (1..)        // rango infinito
    .map(|n| n * n)
    .take(3)                          // solo se calculan 3
    .collect();                       // [1, 4, 9]
```

## Para profundizar

La evaluación perezosa significa que los adaptadores no realizan ningún trabajo al construirse: solo describen la transformación. El cómputo ocurre elemento a elemento cuando un consumidor llama a `next()`.

- **Sin colecciones intermedias**: `v.iter().map(f).filter(g).sum()` recorre `v` una sola vez y no crea vectores temporales (a diferencia de `arr.map().filter()` en JS).
- **Secuencias infinitas**: `(1..).map(...).take(10)` es válido porque solo se calculan los elementos pedidos.
- **Aviso del compilador**: los adaptadores son `#[must_use]`; un `map` sin consumir genera *warning*, porque es casi siempre un error (los efectos dentro de `map` nunca se ejecutan).
- **Orden de ejecución**: se procesa un elemento completo a lo largo de toda la cadena antes de pasar al siguiente, no etapa por etapa.
