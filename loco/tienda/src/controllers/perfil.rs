//! Lecciones 44 (JWT) y 38 (API key).
//!
//! La autenticación en Loco son EXTRACTORES: si el handler pide `auth::JWT`
//! y la petición no trae un token válido, Loco responde 401 y el handler no corre
//! (≈ `@UseGuards(JwtAuthGuard)` en NestJS).

use loco_rs::prelude::*;
use serde_json::json;

use crate::models::users;

/// 🟢 GET /api/perfil/claims — solo valida el JWT; NO consulta la BD.
/// Header: `Authorization: Bearer <token de /api/auth/login>`
// `debug_handler` necesita saber el tipo de estado cuando el handler no pide `State`.
#[debug_handler(state = AppContext)]
async fn claims(auth: auth::JWT) -> Result<Response> {
    format::json(json!({ "pid": auth.claims.pid }))
}

/// 🟡 GET /api/perfil/yo — valida el JWT Y carga el usuario de la BD.
#[debug_handler(state = AppContext)]
async fn yo(auth: auth::JWTWithUser<users::Model>) -> Result<Response> {
    format::json(json!({ "nombre": auth.user.name, "email": auth.user.email }))
}

/// 🔴 GET /api/perfil/integracion — autenticación por API key (lección 56),
/// pensada para máquinas (scripts, integraciones) en vez de personas.
/// Header: `Authorization: Bearer <api_key del usuario>` (columna `users.api_key`).
#[debug_handler(state = AppContext)]
async fn integracion(auth: auth::ApiToken<users::Model>) -> Result<Response> {
    format::json(json!({ "integracion_de": auth.user.email }))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/perfil")
        .add("/claims", get(claims))
        .add("/yo", get(yo))
        .add("/integracion", get(integracion))
}
