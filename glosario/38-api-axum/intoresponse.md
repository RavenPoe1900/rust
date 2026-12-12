# `IntoResponse`

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`IntoResponse` es el trait de Axum para **todo lo que se puede convertir en una respuesta HTTP**. Lo que devuelve un handler tiene que implementarlo, y ya viene implementado para:

- `&str` y `String` → 200 con texto;
- `Json(valor)` → 200 con JSON;
- `StatusCode` → solo el código;
- `(StatusCode, algo)` → el código que elijas y el cuerpo;
- `Result<A, B>` → `A` o `B` según sea `Ok` o `Err`.

Implementándolo para tu propio enum de errores, decides en un solo sitio cómo se responde a cada error:

```rust
impl IntoResponse for ApiError {
    fn into_response(self) -> Response { ... }
}
```

## Ejemplos

```rust
use axum::{response::{IntoResponse, Response}, http::StatusCode, Json};

enum ApiError { NoEncontrado }

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::NoEncontrado =>
                (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "no existe"}))).into_response(),
        }
    }
}

async fn obtener(Path(id): Path<u32>) -> Result<Json<Gato>, ApiError> {
    buscar(id).map(Json).ok_or(ApiError::NoEncontrado) // 404 si None
}
```

## Para profundizar

`IntoResponse` es el trait de axum para convertir un valor en una `Response` HTTP. Cualquier tipo que lo implemente puede devolverse desde un handler.

- **Implementaciones incluidas**: `&str`/`String` (`text/plain`), `Json<T>` (`application/json`), `Html<T>`, `StatusCode`, `Redirect`, `()`, tuplas de `(StatusCode, cabeceras, cuerpo)` y `Result<T, E>` cuando ambos lo implementan.
- **Errores de dominio**: implementarlo para el tipo de error de la aplicación centraliza la correspondencia entre error y código HTTP. Cada handler devuelve `Result<_, AppError>` y usa `?`.
- **Seguridad**: los errores internos (`sqlx::Error`) deben registrarse en el log y transformarse en un `500` genérico, sin exponer detalles al cliente.
