# Extractor

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **extractor** es un parámetro de un handler que **saca un dato de la petición** y lo convierte al tipo que pides. Axum los ejecuta antes de llamar al handler:

| Extractor | Saca |
|---|---|
| `Path<T>` | la parte variable de la ruta (`/gatos/{id}`) |
| `Query<T>` | los parámetros después de `?` (`?edad_max=5`) |
| `Json<T>` | el cuerpo en JSON |
| `State<T>` | el estado compartido de la aplicación |

Si el dato no encaja con el tipo, Axum responde con un error (`400`, `415`, `422`) y **el handler no se ejecuta**. Así, dentro del handler, los datos siempre son válidos. Es lo que en NestJS hacen `@Param`, `@Query` y `@Body` junto con los pipes.

## Ejemplos

```rust
use axum::{extract::{Path, Query}, Json};

#[derive(serde::Deserialize)]
struct Filtro { edad_min: Option<u8> }

async fn obtener(Path(id): Path<u32>, Query(f): Query<Filtro>) -> String {
    format!("gato {id}, edad mínima {:?}", f.edad_min)
}   // GET /gatos/7?edad_min=2

async fn crear(Json(nuevo): Json<NuevoGato>) -> Json<Gato> { /* ... */ }
```

## Para profundizar

Un extractor es un tipo que implementa `FromRequestParts` (accede a la cabecera y los metadatos de la petición) o `FromRequest` (además consume el cuerpo), y que axum construye automáticamente a partir de la petición antes de llamar al handler.

- **Integrados**: `Path<T>`, `Query<T>`, `Json<T>`, `Form<T>`, `State<S>`, `HeaderMap`, `TypedHeader`, `Extension<T>`, `ConnectInfo`, `Multipart`.
- **Rechazo**: si la extracción falla, se devuelve una respuesta de error (por ejemplo, `400`, `415` o `422`) y el handler **no** se ejecuta. Esto convierte la validación de forma en una garantía de tipos.
- **Opcionales**: `Option<T>` y `Result<T, T::Rejection>` permiten tratar la ausencia o el error manualmente.
- **Extractores propios**: implementar `FromRequestParts` para, por ejemplo, un `UsuarioAutenticado`. Es el patrón que usa Loco con `auth::JWT`.
