# AppContext

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **`AppContext`** es el **estado compartido de una aplicación Loco**: un struct con todo lo que pueden necesitar los handlers.

```rust
async fn listar(State(ctx): State<AppContext>) -> Result<Response> {
    let productos = productos::Entity::find().all(&ctx.db).await?;
    format::json(productos)
}
```

Contiene la base de datos (`ctx.db`), la configuración (`ctx.config`), el entorno (`ctx.environment`), la cola de trabajos, el envío de emails (`ctx.mailer`), el almacenamiento (`ctx.storage`) y la caché (`ctx.cache`). Se pide con el extractor `State`, como en Axum. Es el equivalente al contenedor de dependencias de NestJS.

## Ejemplos

```rust
async fn ver(State(ctx): State<AppContext>, Path(id): Path<i32>) -> Result<Response> {
    let p = productos::Entity::find_by_id(id).one(&ctx.db).await?;  // BD
    let puerto = ctx.config.server.port;                             // configuración
    format::json(p)
}
```

## Para profundizar

`AppContext` es el contenedor de dependencias de Loco: un struct clonable con los recursos compartidos de la aplicación, que reciben los handlers (vía `State<AppContext>`), los workers, las tasks y los mailers.

- **Contenido**: `db` (`DatabaseConnection` de SeaORM, con pool), `config` (configuración del entorno), `environment`, `queue_provider` (cola de jobs), `mailer`, `storage`, `cache` y `shared_store` (para registrar dependencias propias).
- **Clonado barato**: sus componentes están detrás de `Arc` o son pools; clonarlo por cada petición no copia recursos.
- **Testing**: en los tests de petición se construye un contexto completo con la configuración de `test.yaml`; los componentes con estado (cache, storage) pueden usar implementaciones en memoria.
