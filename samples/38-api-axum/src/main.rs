//! Lección 38 · API REST con axum
//!
//! axum es el framework web sobre el que está construido Loco.
//! Este ejemplo es el "cats app" de NestJS en Rust.
//!
//!   cargo run -p api-axum
//!   curl localhost:3000/saludo/Ana
//!   curl -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"Michi","edad":3}'
//!   curl localhost:3000/gatos
//!   curl localhost:3000/admin/stats -H 'x-api-key: secreto'

use axum::{
    Json, Router,
    extract::{Path, Query, Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Un handler es una función async. Sus parámetros son "extractores"
// (≈ decoradores @Param, @Body, @Query de NestJS) y su retorno implementa IntoResponse.
async fn raiz() -> &'static str {
    "API de gatos 🐱"
}

async fn saludo(Path(nombre): Path<String>) -> String {
    format!("Hola, {nombre}")
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// CRUD con estado compartido (≈ un Service inyectado en el Controller).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Gato {
    id: u32,
    nombre: String,
    edad: u8,
}

#[derive(Deserialize)]
struct CrearGato {
    nombre: String,
    edad: u8,
}

#[derive(Deserialize)]
struct Filtro {
    edad_max: Option<u8>,
}

#[derive(Default)]
struct Db {
    siguiente_id: u32,
    gatos: BTreeMap<u32, Gato>,
}

// El estado debe ser Clone: Arc lo comparte entre peticiones, RwLock permite mutarlo.
type AppState = Arc<RwLock<Db>>;

async fn listar(State(db): State<AppState>, Query(f): Query<Filtro>) -> Json<Vec<Gato>> {
    let db = db.read().unwrap();
    let gatos = db.gatos.values().filter(|g| f.edad_max.is_none_or(|max| g.edad <= max)).cloned().collect();
    Json(gatos)
}

async fn obtener(State(db): State<AppState>, Path(id): Path<u32>) -> Result<Json<Gato>, ApiError> {
    db.read().unwrap().gatos.get(&id).cloned().map(Json).ok_or(ApiError::NoEncontrado(id))
}

async fn crear(State(db): State<AppState>, Json(dto): Json<CrearGato>) -> Result<(StatusCode, Json<Gato>), ApiError> {
    if dto.nombre.trim().is_empty() {
        return Err(ApiError::Validacion("el nombre no puede estar vacío".into()));
    }
    let mut db = db.write().unwrap();
    db.siguiente_id += 1;
    let gato = Gato { id: db.siguiente_id, nombre: dto.nombre, edad: dto.edad };
    db.gatos.insert(gato.id, gato.clone());
    Ok((StatusCode::CREATED, Json(gato)))
}

async fn borrar(State(db): State<AppState>, Path(id): Path<u32>) -> Result<StatusCode, ApiError> {
    db.write().unwrap().gatos.remove(&id).map(|_| StatusCode::NO_CONTENT).ok_or(ApiError::NoEncontrado(id))
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Errores de dominio → respuestas HTTP (≈ Exception filters de NestJS).
#[derive(Debug)]
enum ApiError {
    NoEncontrado(u32),
    Validacion(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, mensaje) = match self {
            ApiError::NoEncontrado(id) => (StatusCode::NOT_FOUND, format!("gato {id} no existe")),
            ApiError::Validacion(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
        };
        (status, Json(json!({ "error": mensaje }))).into_response()
    }
}

// Middleware (≈ Guard de NestJS): se ejecuta antes del handler y puede cortar la petición.
async fn requiere_api_key(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) {
        Some("secreto") => Ok(next.run(req).await),
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

async fn stats(State(db): State<AppState>) -> Json<serde_json::Value> {
    Json(json!({ "total": db.read().unwrap().gatos.len() }))
}

// Construir el Router en una función permite probarlo sin abrir un puerto.
fn app(state: AppState) -> Router {
    let admin = Router::new()
        .route("/stats", get(stats))
        .route_layer(middleware::from_fn(requiere_api_key)); // solo a las rutas de `admin`

    Router::new()
        .route("/", get(raiz))
        .route("/saludo/{nombre}", get(saludo))
        .route("/gatos", get(listar).post(crear))
        .route("/gatos/{id}", get(obtener).delete(borrar))
        .nest("/admin", admin) // ≈ módulo con prefijo
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("escuchando en http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app(AppState::default())).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt; // `.oneshot()`: envía UNA petición al Router en memoria

    async fn pedir(app: &Router, metodo: &str, uri: &str, body: Option<&str>) -> (StatusCode, String) {
        let mut req = Request::builder().method(metodo).uri(uri);
        if body.is_some() {
            req = req.header("content-type", "application/json");
        }
        if uri.starts_with("/admin") {
            req = req.header("x-api-key", "secreto");
        }
        let req = req.body(Body::from(body.unwrap_or("").to_string())).unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn rutas_basicas() {
        let app = app(AppState::default());
        assert_eq!(pedir(&app, "GET", "/saludo/Ana", None).await, (StatusCode::OK, "Hola, Ana".into()));
    }

    #[tokio::test]
    async fn crud_completo() {
        let app = app(AppState::default());
        let (s, b) = pedir(&app, "POST", "/gatos", Some(r#"{"nombre":"Michi","edad":3}"#)).await;
        assert_eq!(s, StatusCode::CREATED);
        let g: Gato = serde_json::from_str(&b).unwrap();
        assert_eq!(g, Gato { id: 1, nombre: "Michi".into(), edad: 3 });

        pedir(&app, "POST", "/gatos", Some(r#"{"nombre":"Viejo","edad":15}"#)).await;
        let (_, b) = pedir(&app, "GET", "/gatos?edad_max=5", None).await;
        assert_eq!(serde_json::from_str::<Vec<Gato>>(&b).unwrap().len(), 1);

        assert_eq!(pedir(&app, "DELETE", "/gatos/1", None).await.0, StatusCode::NO_CONTENT);
        let (s, b) = pedir(&app, "GET", "/gatos/1", None).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        assert!(b.contains("gato 1 no existe"));
    }

    #[tokio::test]
    async fn validacion_y_json_invalido() {
        let app = app(AppState::default());
        assert_eq!(pedir(&app, "POST", "/gatos", Some(r#"{"nombre":" ","edad":1}"#)).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        // JSON con tipo incorrecto: axum lo rechaza solo antes de llegar al handler
        assert_eq!(pedir(&app, "POST", "/gatos", Some(r#"{"nombre":"x","edad":"uno"}"#)).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn middleware_api_key() {
        let app = app(AppState::default());
        assert_eq!(pedir(&app, "GET", "/admin/stats", None).await, (StatusCode::OK, r#"{"total":0}"#.into()));
        let sin_key = Request::get("/admin/stats").body(Body::empty()).unwrap();
        assert_eq!(app.oneshot(sin_key).await.unwrap().status(), StatusCode::UNAUTHORIZED);
    }
}
