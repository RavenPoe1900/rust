# `collect`

> Lección [31 · Consumidores, más adaptadores e iterador propio](../../samples/31-consumidores-iterador-propio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`collect()` es el consumidor que **junta los elementos de un iterador en una colección**: un `Vec`, un `String`, un `HashMap`...

```rust
let dobles: Vec<i32> = numeros.iter().map(|n| n * 2).collect();
```

Como puede construir muchas cosas, **hay que decirle cuál**: con el tipo en la variable (`let x: Vec<i32>`) o con el *turbofish* (`.collect::<Vec<i32>>()`). Si no, da `error[E0283]: type annotations needed`. `Vec<_>` vale: "un `Vec`, y lo de dentro dedúcelo tú".

Truco útil: un iterador de `Result` se puede recoger en `Result<Vec<_>, E>`, que es `Err` si alguno falló.

## Ejemplos

```rust
let v: Vec<i32> = (1..=3).collect();
let s: String = vec!['h', 'o', 'l', 'a'].into_iter().collect();
let m: std::collections::HashMap<_, _> = vec![("a", 1), ("b", 2)].into_iter().collect();
let n = "1,2,3".split(',').map(|x| x.parse::<i32>()).collect::<Result<Vec<_>, _>>(); // Ok([1, 2, 3])
```

## Para profundizar

`collect` es un consumidor genérico que construye cualquier tipo que implemente `FromIterator<Item>`. El tipo de destino se determina por inferencia (anotación del enlace o del retorno) o con *turbofish*.

- **Destinos habituales**: `Vec<T>`, `String` (desde `char` o `&str`), `HashMap<K, V>` (desde pares `(K, V)`), `HashSet<T>` y `BTreeMap`.
- **Inversión de errores**: un iterador de `Result<T, E>` se puede recolectar como `Result<Vec<T>, E>`, que se detiene en el primer `Err`; lo mismo con `Option`.
- **Reserva de memoria**: usa `size_hint` para reservar la capacidad por adelantado cuando el tamaño es conocido.
- **`_` parcial**: `collect::<Vec<_>>()` fija el contenedor y deja que el tipo de elemento se infiera.
