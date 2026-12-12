//! Lección 40 · Primer endpoint en Loco.
//!
//! Un controller de Loco es un módulo con handlers de axum (lección 38) y una
//! función `routes()` que los registra. `src/app.rs` los monta en `Hooks::routes`.

use loco_rs::prelude::*;
use serde_json::json;

/// GET /api/hola → `{"mensaje": "...", "app": "...", "entorno": "..."}`
///
/// `State(ctx)` es el `AppContext`: BD, config, cache, storage, cola... todo lo
/// que en NestJS inyectarías por constructor.
#[debug_handler]
async fn hola(State(ctx): State<AppContext>) -> Result<Response> {
    format::json(json!({
        "mensaje": "¡Hola desde Loco!",
        "entorno": ctx.environment.to_string(),
        "puerto": ctx.config.server.port,
    }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/hola").add("/", get(hola))
}
