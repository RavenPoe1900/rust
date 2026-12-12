//! Lección 49 · Task de CLI (generada con `cargo loco g task limpiar_mascotas`).
//!
//! Las tasks son comandos de mantenimiento con acceso a toda la app (BD, config...).
//!   cargo loco task                                       → lista las tasks
//!   cargo loco task limpiar_mascotas especie:pez          → borra los peces
//!   cargo loco task limpiar_mascotas especie:pez dry:si   → solo cuenta

use loco_rs::prelude::*;

use crate::models::_entities::mascotas::{Column, Entity};

pub struct LimpiarMascotas;

#[async_trait]
impl Task for LimpiarMascotas {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "limpiar_mascotas".to_string(),
            detail: "Borra las mascotas de una especie: especie:<nombre> [dry:si]".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let especie = vars.cli_arg("especie")?; // error claro si falta el argumento
        let filtro = Entity::find().filter(Column::Especie.eq(especie));
        if vars.cli_arg("dry").is_ok() {
            println!("se borrarían {} mascota(s) de especie '{especie}'", filtro.count(&ctx.db).await?);
            return Ok(());
        }
        let r = Entity::delete_many().filter(Column::Especie.eq(especie)).exec(&ctx.db).await?;
        println!("borradas {} mascota(s) de especie '{especie}'", r.rows_affected);
        Ok(())
    }
}
