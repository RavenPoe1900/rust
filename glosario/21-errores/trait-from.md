# Trait `From`

> Lección [21 · Manejo de errores](../../samples/21-errores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`From` es el trait que define **cómo convertir un tipo en otro**. Si implementas `From<A> for B`, puedes convertir un `A` en un `B` con `B::from(a)` o `a.into()`.

Su uso más importante está en los errores: el operador `?` usa `From` para convertir automáticamente el error que recibe en el tipo de error de tu función. Por ejemplo, con `impl From<ParseIntError> for ErrorEdad`, un `?` sobre `parse()` convierte el `ParseIntError` en tu `ErrorEdad` sin escribir nada más.

## Ejemplos

```rust
#[derive(Debug)]
enum MiError { Io(std::io::Error), Parse(std::num::ParseIntError) }

impl From<std::io::Error> for MiError {
    fn from(e: std::io::Error) -> Self { MiError::Io(e) }
}
impl From<std::num::ParseIntError> for MiError {
    fn from(e: std::num::ParseIntError) -> Self { MiError::Parse(e) }
}

fn leer() -> Result<i32, MiError> {
    let s = std::fs::read_to_string("n.txt")?;  // io::Error → MiError
    Ok(s.trim().parse()?)                       // ParseIntError → MiError
}
```

## Para profundizar

`From<T>` define una conversión infalible de `T` hacia `Self`. Su recíproco `Into<U>` se obtiene automáticamente mediante una implementación genérica, por lo que solo se implementa `From`.

- **Relación con `?`**: el operador llama a `From::from` sobre el error, lo que permite convertir errores de bajo nivel (`io::Error`, `sqlx::Error`) en el error de dominio de forma transparente.
- **Conversiones falibles**: `TryFrom`/`TryInto` devuelven `Result` (`u8::try_from(300)` da `Err`).
- **APIs flexibles**: `fn new(nombre: impl Into<String>)` acepta tanto `&str` como `String`.
- **Automatización**: con `thiserror`, el atributo `#[from]` genera las implementaciones `From` de cada variante de error.
