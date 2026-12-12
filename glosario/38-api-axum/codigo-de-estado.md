# Código de estado

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **código de estado** es el número con el que empieza toda respuesta HTTP y que **resume cómo fue la petición**. La primera cifra dice el tipo:

- **2xx, bien**: `200 OK`, `201 Created` (se creó algo), `204 No Content` (bien, sin cuerpo).
- **4xx, error del cliente**: `400` petición mal formada, `401` no identificado, `403` sin permiso, `404` no existe, `422` datos no válidos.
- **5xx, error del servidor**: `500` (un bug en el servidor).

En Axum se devuelve con `StatusCode`, por ejemplo `(StatusCode::CREATED, Json(gato))`.

## Ejemplos

```rust
use axum::http::StatusCode;

async fn crear() -> (StatusCode, &'static str) {
    (StatusCode::CREATED, "creado")   // responde 201
}
```

## Para profundizar

El código de estado es un entero de tres dígitos que clasifica el resultado de una petición HTTP. La primera cifra indica la clase: `1xx` informativo, `2xx` éxito, `3xx` redirección, `4xx` error del cliente y `5xx` error del servidor.

- **Éxito**: `200 OK`, `201 Created` (con cabecera `Location`), `202 Accepted` (procesamiento asíncrono) y `204 No Content`.
- **Errores del cliente**: `400` (sintaxis inválida), `401` (falta autenticación o es inválida), `403` (autenticado pero sin permiso), `404`, `409 Conflict` (por ejemplo, un duplicado), `422 Unprocessable Content` (la sintaxis es válida pero la semántica no; típico de validación) y `429 Too Many Requests`.
- **Errores del servidor**: `500` (error no controlado), `502`/`503`/`504` (problemas con *proxies* o dependencias).
- **Buena práctica**: el código debe ser coherente con el error y el cuerpo debe tener un formato estable (por ejemplo, RFC 9457 *Problem Details*). Los clientes y la monitorización se basan en él.
