# Middleware

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **middleware** es código que se ejecuta **antes (y después) de los handlers**, para tareas comunes a muchas rutas: comprobar que el usuario está identificado, registrar peticiones, medir tiempos, añadir cabeceras...

Como un control de seguridad: puede **dejar pasar** la petición al handler o **pararla** con una respuesta de error.

```rust
async fn requiere_api_key(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) {
        Some("secreto") => Ok(next.run(req).await),   // dejar pasar
        _ => Err(StatusCode::UNAUTHORIZED),            // parar
    }
}
```

En NestJS equivale a los guards, interceptors y middlewares.

## Ejemplos

```rust
use tower_http::trace::TraceLayer;

let app = Router::new()
    .route("/gatos", get(listar))
    .layer(TraceLayer::new_for_http()); // registra cada petición en el log
```

## Para profundizar

Un middleware es un componente que envuelve a un servicio para interceptar la petición antes del handler y la respuesta después. En axum se basa en el trait `Service` y en `Layer` de **tower**, de modo que cualquier middleware del ecosistema tower o `tower-http` es compatible.

- **Casos de uso**: *tracing* y logs, autenticación, CORS, compresión, límites de tamaño del cuerpo, *timeouts*, limitación de tasa e IDs de petición.
- **Escribirlos**: `axum::middleware::from_fn(|req, next| async { ... next.run(req).await })` para casos simples; implementar `Layer`/`Service` para los reutilizables.
- **Orden**: con `Router::layer` la última capa añadida es la más externa (se ejecuta primero en la petición). `ServiceBuilder` invierte el orden para que sea de arriba abajo.
- **Alcance**: global (`.layer`), por grupo de rutas (`nest` con su propia capa) o por ruta (`route_layer`).
