//! Lección 51 · Storage y subida de archivos.
//!
//! `ctx.storage` abstrae DÓNDE se guardan los archivos. El driver se elige en
//! `Hooks::after_context` (src/app.rs): memoria, disco local, S3, GCS, Azure...
//! y este código no cambia.
//!
//!   curl -X POST localhost:5150/api/archivos/nota.txt --data-binary 'hola'
//!   curl localhost:5150/api/archivos/nota.txt

use axum::body::Bytes;
use loco_rs::prelude::*;
use serde_json::json;
use std::path::PathBuf;

/// Evita rutas como `../../etc/passwd` (path traversal): solo un nombre simple.
fn nombre_seguro(nombre: &str) -> Result<PathBuf> {
    let valido = !nombre.is_empty()
        && nombre.len() <= 100
        && nombre.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !nombre.starts_with('.');
    if valido { Ok(PathBuf::from("subidas").join(nombre)) } else { Err(Error::BadRequest("nombre de archivo inválido".into())) }
}

#[debug_handler]
async fn subir(State(ctx): State<AppContext>, Path(nombre): Path<String>, cuerpo: Bytes) -> Result<Response> {
    let ruta = nombre_seguro(&nombre)?;
    ctx.storage.upload(&ruta, &cuerpo).await?;
    Ok((axum::http::StatusCode::CREATED, Json(json!({ "guardado": nombre, "bytes": cuerpo.len() }))).into_response())
}

#[debug_handler]
async fn bajar(State(ctx): State<AppContext>, Path(nombre): Path<String>) -> Result<Response> {
    let ruta = nombre_seguro(&nombre)?;
    let contenido: Vec<u8> = ctx.storage.download(&ruta).await.map_err(|_| Error::NotFound)?;
    Ok(contenido.into_response())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/archivos").add("/{nombre}", post(subir)).add("/{nombre}", get(bajar))
}
