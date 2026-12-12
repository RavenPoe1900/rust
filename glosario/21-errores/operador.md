# Operador `?`

> Lección [21 · Manejo de errores](../../samples/21-errores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **operador `?`** se pone detrás de un `Result` (o un `Option`) y significa: "si salió bien, saca el valor y sigue; si salió mal, **devuelve el error ahora mismo** a quien llamó a esta función".

```rust
fn sumar(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;   // si falla, la función termina aquí con el error
    let y: i32 = b.parse()?;
    Ok(x + y)
}
```

Evita escribir un `match` entero por cada operación que puede fallar. Solo se puede usar dentro de funciones que devuelven `Result` u `Option`.

## Ejemplos

```rust
use std::fs;

fn leer_puerto() -> Result<u16, Box<dyn std::error::Error>> {
    let texto = fs::read_to_string("puerto.txt")?; // si falla, sale con el error
    let puerto = texto.trim().parse::<u16>()?;     // si falla, sale con el error
    Ok(puerto)
}
```

## Para profundizar

El operador `?` (*question mark*) se aplica a un `Result` u `Option`. En el caso de éxito extrae el valor; en el de error, **retorna inmediatamente** de la función actual con ese error, convertido con `From::from`.

- **Expansión aproximada**: `match expr { Ok(v) => v, Err(e) => return Err(From::from(e)) }`.
- **Requisito**: la función debe devolver un tipo compatible (`Result<_, E2>` con `E2: From<E>`, u `Option`). No se puede mezclar `Result` y `Option` sin convertir (`.ok_or(...)?` u `.ok()?`).
- **Contexto**: `?` propaga el error sin añadir información. Para enriquecerlo se usa `.map_err(...)` o `anyhow::Context` (`.context("leyendo config")?`).
- **Dónde funciona**: en `main` y en tests que devuelven `Result`, en closures que devuelven `Result` y en bloques `async`.
