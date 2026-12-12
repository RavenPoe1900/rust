//! Lecciones 54 (vistas Tera) y 37 (live updates con Turbo Streams + SSE).
//!
//! GET /tienda          → HTML renderizado en el servidor con Tera
//! GET /tienda/stream   → Server-Sent Events: la página recibe los productos nuevos en vivo

use loco_rs::controller::turbo::Broadcaster;
use loco_rs::prelude::*;

use super::productos::STREAM;
use crate::models::_entities::productos::{Column, Entity};

/// `ViewEngine<TeraView>` es un extractor: Loco inyecta el motor de plantillas
/// que registró `initializers/view_engine.rs`.
#[debug_handler]
async fn pagina(ViewEngine(v): ViewEngine<TeraView>, State(ctx): State<AppContext>) -> Result<Response> {
    let productos = Entity::find().order_by_asc(Column::Nombre).all(&ctx.db).await?;
    format::render().view(&v, "tienda/index.html", data!({ "productos": productos }))
}

#[debug_handler]
async fn stream(State(ctx): State<AppContext>) -> Result<Response> {
    let b = Broadcaster::from_store(&ctx.shared_store)?;
    Ok(b.sse(STREAM).into_response())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/tienda").add("/", get(pagina)).add("/stream", get(stream))
}
