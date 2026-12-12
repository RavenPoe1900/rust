//! Lección 46 · Tests de petición: levantan la app completa (con BD de test)
//! y hacen peticiones HTTP reales en memoria. Un test por lección.
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use tienda::{app::App, controllers::productos::ProductoDto};

use super::prepare_data::{auth_header, init_user_login};

#[tokio::test]
#[serial]
async fn l22_hola() {
    request::<App, _, _>(|request, _ctx| async move {
        let r = request.get("/api/hola").await;
        assert_eq!(r.status_code(), 200);
        assert_eq!(r.json::<Value>()["entorno"], "test");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l24_scaffold_crud_mascotas() {
    request::<App, _, _>(|request, _ctx| async move {
        let r = request.post("/api/mascotas").json(&json!({"nombre": "Michi", "especie": "gato", "edad": 3})).await;
        assert_eq!(r.status_code(), 201);
        let id = r.json::<Value>()["id"].as_i64().unwrap();
        assert_eq!(request.get(&format!("/api/mascotas/{id}")).await.json::<Value>()["nombre"], "Michi");
        assert_eq!(request.delete(&format!("/api/mascotas/{id}")).await.status_code(), 204);
        assert_eq!(request.get(&format!("/api/mascotas/{id}")).await.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l25_validacion() {
    request::<App, _, _>(|request, _ctx| async move {
        let r = request.post("/api/productos").json(&json!({"nombre": "x", "precio": -1, "stock": 1})).await;
        assert_eq!(r.status_code(), 400);
        let cuerpo = r.text();
        assert!(cuerpo.contains("el nombre debe tener entre 2 y 60 caracteres"), "{cuerpo}");
        assert!(cuerpo.contains("el precio no puede ser negativo"), "{cuerpo}");

        let ok = request.post("/api/productos").json(&json!({"nombre": "Cable", "precio": 10, "stock": 1})).await;
        assert_eq!(ok.status_code(), 201);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l26_jwt() {
    request::<App, _, _>(|request, ctx| async move {
        assert_eq!(request.get("/api/perfil/claims").await.status_code(), 401);
        let usuario = init_user_login(&request, &ctx).await;
        let (k, v) = auth_header(&usuario.token);
        let r = request.get("/api/perfil/yo").add_header(k, v).await;
        assert_eq!(r.status_code(), 200);
        assert_eq!(r.json::<Value>()["email"], "test@loco.com");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l27_l34_seed_y_cache() {
    request::<App, _, _>(|request, ctx| async move {
        seed::<App>(&ctx).await.unwrap();
        let lista: Vec<ProductoDto> = request.get("/api/productos").await.json();
        assert_eq!(lista.len(), 3);
        // la segunda llamada sale del cache
        assert!(ctx.cache.get::<Vec<ProductoDto>>("productos:listado").await.unwrap().is_some());
        // crear invalida el cache
        request.post("/api/productos").json(&json!({"nombre": "Webcam", "precio": 1, "stock": 1})).await;
        assert!(ctx.cache.get::<Vec<ProductoDto>>("productos:listado").await.unwrap().is_none());
        assert_eq!(request.get("/api/productos").await.json::<Vec<ProductoDto>>().len(), 4);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l29_encolar_reporte() {
    request::<App, _, _>(|request, _ctx| async move {
        let r = request.post("/api/reportes/stock").json(&json!({"umbral": 5, "email": "a@b.com"})).await;
        assert_eq!(r.status_code(), 202);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l33_storage() {
    request::<App, _, _>(|request, _ctx| async move {
        let r = request.post("/api/archivos/nota.txt").bytes("hola storage".into()).await;
        assert_eq!(r.status_code(), 201);
        assert_eq!(request.get("/api/archivos/nota.txt").await.text(), "hola storage");
        assert_eq!(request.get("/api/archivos/no-existe.txt").await.status_code(), 404);
        assert_eq!(request.post("/api/archivos/..secreto").bytes("x".into()).await.status_code(), 400);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l36_vista_tera() {
    request::<App, _, _>(|request, ctx| async move {
        seed::<App>(&ctx).await.unwrap();
        let html = request.get("/tienda").await.text();
        assert!(html.contains("Teclado mecánico"));
        assert!(html.contains("(agotado)")); // monitor con stock 0
        assert!(html.contains("(quedan 2)")); // mouse
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l38_api_key() {
    request::<App, _, _>(|request, ctx| async move {
        let usuario = init_user_login(&request, &ctx).await;
        let (k, v) = auth_header(&usuario.user.api_key);
        let r = request.get("/api/perfil/integracion").add_header(k, v).await;
        assert_eq!(r.status_code(), 200);
        let (k, v) = auth_header("lo-clave-falsa");
        assert_eq!(request.get("/api/perfil/integracion").add_header(k, v).await.status_code(), 401);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l42_openapi() {
    request::<App, _, _>(|request, _ctx| async move {
        let spec: Value = request.get("/api/openapi.json").await.json();
        assert_eq!(spec["info"]["title"], "Tienda API");
        assert!(spec["paths"]["/api/productos"]["post"].is_object());
        assert!(spec["components"]["schemas"]["CrearProducto"].is_object());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn l41_websocket_handshake() {
    request::<App, _, _>(|request, _ctx| async move {
        // Sin las cabeceras de upgrade, el endpoint rechaza la petición HTTP normal.
        let r = request.get("/ws/eco").await;
        assert!(r.status_code().is_client_error());
    })
    .await;
}
