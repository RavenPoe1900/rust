# Router

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **router** es la **tabla que dice qué función atiende cada petición**, según su ruta y su método:

```rust
Router::new()
    .route("/gatos", get(listar).post(crear))
    .route("/gatos/{id}", get(obtener).delete(borrar))
```

`{id}` es una parte variable: encaja con `/gatos/1`, `/gatos/42`... Si la ruta no existe, responde `404`; si existe pero no con ese método, `405`.

`.nest("/admin", otro_router)` monta un router dentro de otro con un prefijo, y `.with_state(...)` le da el estado compartido.

## Ejemplos

```rust
use axum::{Router, routing::get};

let app = Router::new()
    .route("/gatos", get(listar).post(crear))
    .route("/gatos/{id}", get(obtener).delete(borrar));
```

## Para profundizar

El router asigna cada petición entrante (método y ruta) a un handler. En axum, `Router` es un servicio de `tower` que se construye de forma declarativa con `.route(ruta, method_router)`.

- **Sintaxis de rutas** (axum 0.8): parámetros `/{id}` y comodín `/{*resto}`. Las rutas se resuelven con un árbol *radix* (`matchit`), sin depender del orden de declaración.
- **Composición**: `.nest("/api", otro_router)` monta subrouters, `.merge()` combina routers y `.fallback()` define la respuesta para rutas desconocidas.
- **Respuestas automáticas**: una ruta existente con un método no registrado responde `405 Method Not Allowed`; una inexistente, `404`.
- **Capas**: `.layer()` aplica middleware a las rutas declaradas **antes** de la llamada; `.route_layer()` solo a las que coinciden.
