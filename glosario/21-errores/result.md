# Result

> Lección [21 · Manejo de errores](../../samples/21-errores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`Result` es el tipo de Rust para operaciones que **pueden fallar**. Es un enum con dos variantes:

- `Ok(valor)`: salió bien;
- `Err(error)`: salió mal, y `error` explica qué pasó.

```rust
fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 { Err(String::from("división por cero")) } else { Ok(a / b) }
}
```

Sustituye a las excepciones: la firma de la función avisa de que puede fallar, y el compilador obliga a tratar el error antes de usar el valor. A diferencia de `Option`, el caso malo lleva información.

## Ejemplos

```rust
fn dividir(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { Err("división por cero".into()) } else { Ok(a / b) }
}

match dividir(10.0, 0.0) {
    Ok(r) => println!("resultado: {r}"),
    Err(e) => println!("error: {e}"),
}
```

## Para profundizar

`Result<T, E>` (`Ok(T)` | `Err(E)`) es el tipo estándar para operaciones **falibles con un error recuperable**. El error forma parte de la firma, así que quien llama sabe que puede fallar y está obligado a decidir qué hacer.

- **`#[must_use]`**: ignorar un `Result` produce un *warning*.
- **Combinadores**: `map`, `map_err` (adaptar el error), `and_then` (encadenar operaciones falibles), `unwrap_or_else`, `ok()` (convierte a `Option`) y `?` para propagar.
- **Tipos de error**: en librerías, enums propios que implementan `std::error::Error` (el crate `thiserror` lo automatiza); en aplicaciones, errores opacos con contexto (`anyhow::Result`, `Box<dyn Error + Send + Sync>`).
- **Sin excepciones**: el flujo de error es explícito y visible en cada `?`, sin saltos ocultos de pila.
