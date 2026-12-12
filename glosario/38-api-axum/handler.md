# Handler

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **handler** es la **función que atiende una petición** y devuelve la respuesta. En Axum es una `async fn` normal:

```rust
async fn saludo(Path(nombre): Path<String>) -> String {
    format!("Hola, {nombre}")
}
```

Sus **parámetros** son extractores, que sacan los datos de la petición (`Path`, `Query`, `Json`, `State`), y lo que **devuelve** debe implementar `IntoResponse`.

Es el equivalente de un método de un controlador en NestJS. En Loco, los handlers de cada controlador funcionan igual.

## Ejemplos

```rust
async fn hola() -> &'static str {
    "Hola, mundo"   // responde 200 con ese texto
}
```

## Para profundizar

En axum, un handler es cualquier función `async` cuyos parámetros implementan los traits de extracción (`FromRequestParts`, y `FromRequest` en el último) y cuyo retorno implementa `IntoResponse`. axum los convierte en servicios mediante el trait `Handler`.

- **Orden de los extractores**: el que consume el cuerpo (`Json`, `Form`, `Bytes`, `String`) debe ir **el último**, porque el cuerpo solo puede leerse una vez.
- **Errores**: devolver `Result<T, E>` con `E: IntoResponse` permite usar `?` y centralizar la conversión de errores en respuestas HTTP.
- **Diagnóstico**: cuando una función no cumple los requisitos, el error del compilador es poco claro; `#[axum::debug_handler]` produce mensajes precisos.
- **Requisito**: el Future del handler debe ser `Send`. Mantener un `Rc` o un `std::sync::MutexGuard` a través de un `.await` lo impide.
