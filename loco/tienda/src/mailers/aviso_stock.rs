//! Lección 50 · Mailer (generado con `cargo loco g mailer aviso_stock`).
//!
//! Las plantillas viven en `src/mailers/aviso_stock/stock_bajo/` (subject.t,
//! text.t, html.t) y usan Tera. `include_dir!` las mete DENTRO del binario
//! en tiempo de compilación. El envío pasa por la cola de workers.

#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::json;

static stock_bajo: Dir<'_> = include_dir!("src/mailers/aviso_stock/stock_bajo");

pub struct AvisoStock {}
impl Mailer for AvisoStock {}

impl AvisoStock {
    /// Envía el aviso de stock bajo.
    ///
    /// # Errors
    /// Si falla el envío o el renderizado de la plantilla.
    pub async fn stock_bajo(ctx: &AppContext, to: &str, productos: &[String]) -> Result<()> {
        Self::mail_template(
            ctx,
            &stock_bajo,
            mailer::Args {
                to: to.to_string(),
                locals: json!({ "productos": productos, "total": productos.len() }),
                ..Default::default()
            },
        )
        .await
    }
}
