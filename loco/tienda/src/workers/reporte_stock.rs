//! Lección 47 · Worker (generado con `cargo loco g worker reporte_stock`).
//!
//! Busca productos con stock bajo y envía un email (lección 50).
//! El modo de ejecución se elige en config: `workers.mode`
//!   - BackgroundAsync  → tokio::spawn en el mismo proceso (lo que usamos aquí)
//!   - BackgroundQueue  → cola persistente (Redis, Postgres o SQLite) + `cargo loco start --worker`
//!   - ForegroundBlocking → se ejecuta en el momento (útil en tests)

use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::mailers::aviso_stock::AvisoStock;
use crate::models::_entities::productos::{Column, Entity};

pub struct Worker {
    pub ctx: AppContext,
}

/// Argumentos del trabajo. Se serializan a JSON al encolar: deben ser `Serialize`.
#[derive(Deserialize, Debug, Serialize)]
pub struct WorkerArgs {
    pub umbral: i64,
    pub email: String,
}

#[async_trait]
impl BackgroundWorker<WorkerArgs> for Worker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    fn class_name() -> String {
        "ReporteStock".to_string()
    }

    async fn perform(&self, args: WorkerArgs) -> Result<()> {
        let bajos = Entity::find().filter(Column::Stock.lt(args.umbral)).all(&self.ctx.db).await?;
        tracing::info!(cantidad = bajos.len(), umbral = args.umbral, "reporte de stock");
        if bajos.is_empty() {
            return Ok(());
        }
        let lista: Vec<String> = bajos.iter().map(|p| format!("{} (stock: {})", p.nombre, p.stock)).collect();
        AvisoStock::stock_bajo(&self.ctx, &args.email, &lista).await
    }
}
