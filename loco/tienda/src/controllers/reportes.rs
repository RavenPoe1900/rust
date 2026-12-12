//! Lección 47 · Encolar un trabajo en segundo plano.
//!
//! El handler responde de inmediato (202 Accepted) y el worker hace el trabajo
//! pesado después (≈ BullMQ `queue.add(...)` en NestJS).

use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::workers::reporte_stock::{Worker, WorkerArgs};

#[derive(Deserialize)]
pub struct PedirReporte {
    pub umbral: i64,
    pub email: String,
}

#[debug_handler]
async fn pedir(State(ctx): State<AppContext>, Json(p): Json<PedirReporte>) -> Result<Response> {
    Worker::perform_later(&ctx, WorkerArgs { umbral: p.umbral, email: p.email }).await?;
    Ok((axum::http::StatusCode::ACCEPTED, Json(json!({ "estado": "encolado" }))).into_response())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/reportes").add("/stock", post(pedir))
}
