//! Lecciones 41 (modelo), 25 (validación), 34 (cache) y 37 (live updates).
//!
//! El modelo `productos` se generó con:
//!   cargo loco g model producto nombre:string! precio:int! stock:int!
//! y los datos de ejemplo están en `src/fixtures/productos.yaml` (lección 45).

use loco_rs::controller::turbo::{Broadcaster, TurboStream};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::models::_entities::productos::{ActiveModel, Column, Entity, Model};

/// Clave del cache donde guardamos el listado (lección 52).
pub const CACHE_LISTADO: &str = "productos:listado";
/// Nombre del stream de Turbo al que se suscriben las páginas (lección 55).
pub const STREAM: &str = "productos";

// ─────────────── 🟢 Lección 41 · DTO de salida ───────────────
// No devolvemos el `Model` de SeaORM directamente: un DTO decide qué campos
// son públicos (≈ class-transformer / @Exclude en NestJS).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, utoipa::ToSchema)]
pub struct ProductoDto {
    pub id: i64,
    pub nombre: String,
    pub precio: i64,
    pub stock: i64,
}

impl From<Model> for ProductoDto {
    fn from(m: Model) -> Self {
        Self { id: m.id, nombre: m.nombre, precio: m.precio, stock: m.stock }
    }
}

// ─────────────── 🟡 Lección 43 · Validación ───────────────
// `validator::Validate` + el extractor `JsonValidateWithMessage` de Loco:
// si algo falla, responde 400 con el detalle por campo y el handler no se ejecuta.
// (≈ class-validator + ValidationPipe de NestJS)
#[derive(Debug, Deserialize, Validate, utoipa::ToSchema)]
pub struct CrearProducto {
    #[validate(length(min = 2, max = 60, message = "el nombre debe tener entre 2 y 60 caracteres"))]
    pub nombre: String,
    #[validate(range(min = 0, message = "el precio no puede ser negativo"))]
    pub precio: i64,
    #[validate(range(min = 0, max = 10000, message = "el stock debe estar entre 0 y 10000"))]
    pub stock: i64,
}

// ─────────────── 🔴 Lección 52 · Cache ───────────────
// `ctx.cache.get_or_insert`: si la clave existe la devuelve; si no, ejecuta la
// consulta, la guarda y la devuelve. El backend (InMem, Redis, Database) se
// elige en config/*.yaml, sin tocar este código.
/// Lista los productos (cacheado).
// Lección 60: `#[utoipa::path]` describe el endpoint para OpenAPI.
#[utoipa::path(get, path = "/api/productos", responses((status = 200, body = Vec<ProductoDto>)))]
#[debug_handler]
pub async fn listar(State(ctx): State<AppContext>) -> Result<Response> {
    let productos: Vec<ProductoDto> = ctx
        .cache
        .get_or_insert(CACHE_LISTADO, async {
            let filas = Entity::find().order_by_asc(Column::Nombre).all(&ctx.db).await?;
            Ok(filas.into_iter().map(ProductoDto::from).collect())
        })
        .await?;
    format::json(productos)
}

/// Crea un producto (valida el cuerpo).
#[utoipa::path(post, path = "/api/productos", request_body = CrearProducto,
    responses((status = 201, body = ProductoDto), (status = 400, description = "validación fallida")))]
#[debug_handler]
pub async fn crear(
    State(ctx): State<AppContext>,
    JsonValidateWithMessage(dto): JsonValidateWithMessage<CrearProducto>,
) -> Result<Response> {
    let nuevo = ActiveModel {
        nombre: Set(dto.nombre),
        precio: Set(dto.precio),
        stock: Set(dto.stock),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await?;

    // El listado cambió: invalidar el cache (lección 52).
    ctx.cache.remove(CACHE_LISTADO).await?;

    // Lección 55: avisar en vivo a las páginas suscritas (Turbo Stream por SSE).
    // El nombre lo escribe el usuario: se escapa para que no se inyecte HTML (XSS).
    let html = format!("<li id=\"producto_{}\">{} · ${}</li>", nuevo.id, escapar_html(&nuevo.nombre), nuevo.precio);
    if let Ok(b) = Broadcaster::from_store(&ctx.shared_store) {
        b.broadcast(STREAM, TurboStream::append("lista-productos", html));
    }

    Ok((axum::http::StatusCode::CREATED, Json(ProductoDto::from(nuevo))).into_response())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/productos").add("/", get(listar)).add("/", post(crear))
}

/// Convierte `& < > " '` en entidades HTML para poder meter texto del usuario en HTML.
fn escapar_html(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    #[test]
    fn escapar_html_neutraliza_etiquetas() {
        assert_eq!(
            super::escapar_html("<img src=x onerror='a'>&"),
            "&lt;img src=x onerror=&#39;a&#39;&gt;&amp;"
        );
    }
}
