# utoipa

> Lección [60 · OpenAPI con utoipa](../../loco/lecciones/60-openapi.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**utoipa** es un crate de Rust que **genera el documento OpenAPI al compilar**, a partir del código: `#[derive(ToSchema)]` en los DTOs describe los datos, `#[utoipa::path(...)]` en los handlers describe las rutas y `#[derive(OpenApi)]` lo reúne todo. Como sale de los tipos, el documento cambia solo cuando cambian los structs. No lee las reglas de `#[validate]`.

## Ejemplos

```rust
#[derive(Serialize, utoipa::ToSchema)]
struct Producto { id: i32, nombre: String }

#[utoipa::path(
    get,
    path = "/api/productos/{id}",
    responses(
        (status = 200, body = Producto),
        (status = 404, description = "No existe"),
    )
)]
async fn ver(Path(id): Path<i32>) -> Result<Response> { /* ... */ }
```

## Para profundizar

utoipa es un crate de generación **code-first** de especificaciones OpenAPI 3.1 en tiempo de compilación, mediante macros procedurales. No usa reflexión en ejecución: la especificación se construye a partir de anotaciones junto al código.

- **Piezas**: `#[derive(ToSchema)]` (esquemas a partir de structs y enums, respetando los atributos de serde), `#[derive(IntoParams)]` (parámetros de *path* y *query*), `#[utoipa::path(...)]` (documenta una operación: método, ruta, parámetros, cuerpo y respuestas) y `#[derive(OpenApi)]` (agrega rutas, componentes y seguridad).
- **Integración**: `utoipa-axum` (`OpenApiRouter`) registra rutas y documentación a la vez, evitando discrepancias; `utoipa-swagger-ui`, `utoipa-redoc` y `utoipa-scalar` sirven la interfaz. En Loco existe un inicializador oficial.
- **Limitación**: utoipa documenta lo que se anota. Si el handler devuelve un código no declarado en `responses`, la especificación no lo refleja; conviene comprobarlo con tests de contrato.
