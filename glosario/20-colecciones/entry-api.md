# Entry API

> Lección [20 · Colecciones: Vec, String, HashMap](../../samples/20-colecciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

La **Entry API** permite **insertar o actualizar** un valor de un `HashMap` en un solo paso, sin comprobar antes si la clave existe.

El uso típico es contar:

```rust
*conteo.entry(palabra).or_insert(0) += 1;
```

Se lee: "busca el hueco de `palabra`; si no existe, créalo con 0; después súmale 1". Otras variantes: `.or_default()` (usa el valor vacío del tipo) y `.and_modify(...)` (modifica solo si existe).

## Ejemplos

```rust
use std::collections::HashMap;

let mut cuenta = HashMap::new();
for palabra in "el gato y el perro".split_whitespace() {
    *cuenta.entry(palabra).or_insert(0) += 1;
}
// {"el": 2, "gato": 1, "y": 1, "perro": 1}
```

## Para profundizar

La *Entry API* (`map.entry(k)`) devuelve un `Entry`, un enum `Occupied | Vacant` que representa la posición de la clave en el mapa tras **una sola** búsqueda de hash. Permite insertar o actualizar sin búsquedas dobles y sin conflictos con el borrow checker.

- **Métodos**: `or_insert(v)`, `or_insert_with(|| ...)` (evaluación perezosa del valor por defecto), `or_default()`, `and_modify(|v| ...)` y `match` sobre `Entry::Occupied` / `Entry::Vacant` para lógica compleja.
- **Qué sustituye**: el patrón `if map.contains_key(&k) { ... } else { map.insert(k, ...) }`, que hace dos búsquedas y a menudo choca con el borrow checker.
- **Coste**: la clave se toma por valor, así que con `String` puede requerir reservar memoria aunque ya exista.
