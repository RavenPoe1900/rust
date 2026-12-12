# Controller

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **controller** es el **archivo que agrupa los handlers de un mismo tema** (productos, usuarios, pedidos...) junto con la función que registra sus rutas. En Loco vive en `src/controllers/`:

```rust
async fn hola(State(ctx): State<AppContext>) -> Result<Response> {
    format::json(json!({ "mensaje": "¡Hola desde Loco!" }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/hola").add("/", get(hola))
}
```

Para que funcione, sus rutas se registran en `src/app.rs` con `.add_route(controllers::hola::routes())`. Equivale a un controller de NestJS.

## Ejemplos

```rust
// src/controllers/productos.rs
use loco_rs::prelude::*;

async fn listar(State(ctx): State<AppContext>) -> Result<Response> {
    let lista = productos::Entity::find().all(&ctx.db).await?;
    format::json(lista)
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/productos").add("/", get(listar))
}
```

## Para profundizar

En Loco, un controller es un módulo de `src/controllers/` que agrupa los handlers de un recurso y expone una función `routes()` que devuelve un `Routes` con el prefijo y las rutas. Es la capa de entrada HTTP: valida y extrae los datos de la petición, delega en el modelo o en servicios, y formatea la respuesta.

- **Handlers**: son handlers de axum normales; reciben extractores (`State<AppContext>`, `Path`, `Json`, `auth::JWT`) y devuelven `Result<Response>`.
- **Respuestas**: el módulo `format` (`format::json`, `format::render().view(...)`, `format::empty()`) construye respuestas con convenciones uniformes.
- **Buenas prácticas**: controllers *delgados*. La lógica de negocio va en el modelo o en servicios, así se puede reutilizar desde workers y tasks y testear sin HTTP.
- **Inspección**: `cargo loco routes` lista todas las rutas registradas.
