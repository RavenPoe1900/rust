# Adaptador de iterador

> Lección [30 · Iteradores: qué son, map, filter y pereza](../../samples/30-iteradores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **adaptador** es un método que toma un iterador y devuelve **otro iterador** transformado. Recibe una closure que dice qué hacer con cada elemento.

```rust
numeros.iter()
    .filter(|n| **n % 2 == 0)   // deja pasar los pares
    .map(|n| n * 10)            // multiplica cada uno
```

Los más usados: `map` (transformar), `filter` (filtrar), `enumerate` (añadir la posición), `zip` (emparejar dos listas), `take` y `skip` (tomar o saltar los primeros), `rev` (al revés).

Los adaptadores son **perezosos**: no hacen nada hasta que un consumidor (`collect`, `sum`, `for`...) pide los resultados.

## Ejemplos

```rust
let nombres = ["ana", "luis", "eva"];
let it = nombres.iter()
    .enumerate()                          // (0, "ana"), (1, "luis")...
    .filter(|(_, n)| n.len() == 3)        // solo los de 3 letras
    .map(|(i, n)| format!("{i}:{n}"));    // aún no se ha ejecutado nada
```

## Para profundizar

Un adaptador es un método de `Iterator` que recibe un iterador y devuelve **otro** iterador que transforma, filtra o combina los elementos. Es perezoso: no consume nada hasta que se pide el siguiente elemento.

- **Transformación**: `map`, `filter_map`, `flat_map`, `flatten`, `scan`, `inspect`.
- **Selección**: `filter`, `take`, `skip`, `take_while`, `skip_while`, `step_by`, `peekable`.
- **Combinación**: `zip`, `chain`, `enumerate`, `rev`, `cycle`.
- **Implementación**: cada adaptador es un struct genérico que envuelve al anterior (`Map<Filter<Iter<'_, T>, P>, F>`), y el compilador fusiona toda la cadena en un único bucle.
- **Errores en cadena**: `map(|x| x.parse::<u32>())` seguido de `collect::<Result<Vec<_>, _>>()` corta en el primer error.
