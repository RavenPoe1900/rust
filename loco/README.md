# Fases 5–7 · Loco.rs

Todas las lecciones de Loco viven en **una sola app**, [`tienda/`](tienda/), y cada lección tiene su propio
controller, worker o config, sus tests y su documentación en [`lecciones/`](lecciones/).

> **Por qué una sola app y no una por lección:** cada app de Loco ocupa más de 1 GB compilada y tarda unos 3,5 min.
> Con una sola app, las dependencias se compilan una vez. Los NestJS samples usan una app por ejemplo porque
> `node_modules` es más ligero que una compilación de Rust.

```bash
cd loco/tienda
cargo test                 # 44 tests: uno o más por lección
cargo loco db seed --reset # datos de ejemplo
cargo loco start           # http://localhost:5150
cargo loco routes          # todas las rutas
```

> 📖 Glosario completo: [GLOSARIO.md](../GLOSARIO.md)

## Fase 5 · Base
| # | Lección | Código principal |
|---|---|---|
| 40 | [Primer proyecto](lecciones/40-primer-proyecto.md) | `controllers/hola.rs`, `app.rs` |
| 41 | [Modelos y migraciones](lecciones/41-modelos-migraciones.md) | `models/productos.rs`, `migration/` |
| 42 | [CRUD con scaffold](lecciones/42-scaffold-crud.md) | `controllers/mascotas.rs` |
| 43 | [Validación](lecciones/43-validacion.md) | `controllers/productos.rs` |
| 44 | [Auth JWT](lecciones/44-auth-jwt.md) | `controllers/perfil.rs`, `controllers/auth.rs` |
| 45 | [Seeds y fixtures](lecciones/45-seeds-fixtures.md) | `fixtures/productos.yaml` |
| 46 | [Testing](lecciones/46-testing.md) | `tests/requests/lecciones.rs` |

## Fase 6 · Por funcionalidad
| # | Lección | Código principal |
|---|---|---|
| 47 | [Workers y colas](lecciones/47-workers.md) | `workers/reporte_stock.rs`, `controllers/reportes.rs` |
| 48 | [Scheduler](lecciones/48-scheduler.md) | `config/scheduler.yaml` |
| 49 | [Tasks de CLI](lecciones/49-tasks.md) | `tasks/limpiar_mascotas.rs` |
| 50 | [Mailers](lecciones/50-mailers.md) | `mailers/aviso_stock.rs` |
| 51 | [Storage y archivos](lecciones/51-storage.md) | `controllers/archivos.rs` |
| 52 | [Cache](lecciones/52-cache.md) | `controllers/productos.rs` + `config` |
| 53 | [Middlewares](lecciones/53-middlewares.md) | `config/development.yaml` |
| 54 | [Vistas con Tera](lecciones/54-vistas-tera.md) | `controllers/tienda_web.rs`, `assets/views/tienda/` |
| 55 | [Live updates (Turbo + SSE)](lecciones/55-live-updates-sse.md) | `controllers/productos.rs`, `controllers/tienda_web.rs` |
| 56 | [API key](lecciones/56-api-key.md) | `controllers/perfil.rs` |
| 57 | [OAuth2](lecciones/57-oauth2.md) | ⚠️ solo documentada |
| 58 | [Deploy con Docker](lecciones/58-deploy.md) | `Dockerfile` |

## Fase 7 · Fuera de Loco
| # | Lección | Código principal |
|---|---|---|
| 59 | [WebSockets](lecciones/59-websockets.md) | `controllers/tiempo_real.rs` |
| 60 | [OpenAPI con utoipa](lecciones/60-openapi.md) | `controllers/openapi.rs` |
| 61 | [Proyecto final](lecciones/61-proyecto-final.md) | ejercicios por nivel |
