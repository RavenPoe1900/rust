//! Lección 60 · OpenAPI con utoipa (Loco no trae integración oficial).
//!
//! utoipa genera la especificación OpenAPI EN COMPILACIÓN a partir de los
//! atributos `#[utoipa::path]` y `#[derive(ToSchema)]`. Si un tipo cambia, el
//! documento cambia con él: no hay YAML que mantener a mano.
//!
//!   curl localhost:5150/api/openapi.json
//! Pega ese JSON en https://editor.swagger.io para verlo como Swagger UI
//! (o añade el crate `utoipa-swagger-ui` para servirlo desde la app).

use loco_rs::prelude::*;
use utoipa::OpenApi;

use super::productos;

#[derive(OpenApi)]
#[openapi(
    info(title = "Tienda API", description = "API de ejemplo del curso de Rust + Loco"),
    paths(productos::listar, productos::crear),
    components(schemas(productos::ProductoDto, productos::CrearProducto))
)]
pub struct ApiDoc;

#[debug_handler]
async fn spec() -> Result<Response> {
    format::json(ApiDoc::openapi())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api").add("/openapi.json", get(spec))
}
