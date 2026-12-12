# Option

> Lección [19 · Enums, Option y match](../../samples/19-enums/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`Option` es el tipo de Rust para un valor que **puede faltar**. Es un enum con dos variantes:

- `Some(valor)`: hay un valor;
- `None`: no hay valor.

Sustituye a `null`/`undefined`. La diferencia clave es que un `Option<u32>` **no es** un `u32`: el compilador no te deja usarlo hasta que compruebes si es `Some` o `None`. Así es imposible olvidarse del caso vacío.

```rust
fn buscar(id: u32) -> Option<&'static str> {
    if id == 1 { Some("Ana") } else { None }
}
```

## Ejemplos

```rust
fn buscar(id: u32) -> Option<&'static str> {
    if id == 1 { Some("Ana") } else { None }
}

match buscar(2) {
    Some(nombre) => println!("encontrado: {nombre}"),
    None => println!("no existe"),
}
let nombre = buscar(2).unwrap_or("anónimo"); // valor por defecto
```

## Para profundizar

`Option<T>` es el enum de la librería estándar (`Some(T)` | `None`) que modela la **ausencia opcional** de un valor. Sustituye a las referencias nulas: como `Option<T>` y `T` son tipos distintos, el compilador obliga a tratar el caso `None` antes de acceder al valor.

- **Coste cero**: gracias a la *niche optimization*, `Option<&T>`, `Option<Box<T>>` y `Option<NonZeroU32>` ocupan lo mismo que el tipo interior.
- **Combinadores**: `map`, `and_then`, `filter`, `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, `ok_or` (convierte a `Result`), `take`, `replace`, `as_ref`, `as_deref`.
- **Propagación**: el operador `?` funciona en funciones que devuelven `Option`.
- **Cuándo usarlo**: cuando la ausencia es un resultado normal (una búsqueda sin coincidencias). Si la ausencia indica un fallo con causa, se usa `Result`.
