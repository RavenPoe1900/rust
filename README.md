# Aprendiendo Rust — de cero a Loco.rs

> Plan v2 · verificado contra Loco v1.4.0

Mi diario de aprendizaje de Rust: cada lección es un ejemplo **ejecutable** con su propia explicación,
al estilo de los [`sample/`](https://github.com/nestjs/nest/tree/master/sample) de NestJS.

```bash
cargo run  -p <nombre-del-paquete>   # ejecutar una lección
cargo test -p <nombre-del-paquete>   # sus tests
cargo test                           # todos los tests
```

> 📖 ¿Una palabra que no recuerdas? Cada lección termina con su **Glosario**, y todos los términos están en [GLOSARIO.md](GLOSARIO.md).

## Cómo está organizado

```
samples/            ← Fases 1–4: un crate por lección, todos en el mismo workspace
  NN-tema/
    README.md       ← la explicación (lo que comparto)
    Cargo.toml
    src/main.rs     ← el código, con al menos un test
loco/               ← Fases 5–7
  tienda/           ← UNA app Loco con todas las lecciones: `cd loco/tienda && cargo loco start`
  lecciones/NN-tema.md ← documentación de cada lección de Loco
```

### Dependencias compartidas
- Las versiones se declaran una sola vez en `[workspace.dependencies]` del `Cargo.toml` raíz.
  Una lección las usa así: `cargo add serde -p <lección>` (al estar en el workspace, Cargo lo hereda solo), o escribiendo `serde = { workspace = true }` en su `Cargo.toml`.
- No se guarda nada pesado en el repo. Las descargas van a `~/.cargo/registry` y la compilación a `~/.cargo/target`, que se configura una sola vez en el equipo:
  ```toml
  # ~/.cargo/config.toml
  [build]
  target-dir = "/home/<usuario>/.cargo/target"
  ```

Cada lección tiene **tres niveles** en el código (🟢 básico · 🟡 intermedio · 🔴 avanzado), tests, y un README con
**Qué vas a aprender · Conceptos desde cero** (cada idea explicada con ejemplos y su salida real) **· Qué hay en el código · Errores comunes · Resumen · Glosario**.
Al principio y al final de cada lección hay enlaces a la anterior y a la siguiente.

## Hoja de ruta

Ritmo sugerido: 2–3 lecciones por semana. Fuente principal: [The Rust Book](https://doc.rust-lang.org/book/) (hay [versión en español](https://book.rustlang-es.org/)) + [Rustlings](https://github.com/rust-lang/rustlings) para practicar.

### Fase 1 — Fundamentos (Book cap. 1–6)
- [x] [01 · Hola mundo: programa, comentarios, variables y tipos](samples/01-hola-mundo/README.md)
- [x] [02 · Funciones](samples/02-funciones/README.md)
- [x] [03 · Ámbito (scope): dónde existe cada variable](samples/03-ambito/README.md)
- [x] [04 · Recursividad: funciones que se llaman a sí mismas](samples/04-recursividad/README.md)
- [x] [05 · Funciones como valores](samples/05-funciones-como-valores/README.md)
- [x] [06 · Más detalles sobre funciones](samples/06-mas-sobre-funciones/README.md)
- [x] [07 · Macros y formato de texto](samples/07-macros-y-formato/README.md)
- [x] [08 · Cargo y tests](samples/08-cargo-y-tests/README.md)
- [x] [09 · Variables, mut y const](samples/09-variables/README.md)
- [x] [10 · Tipos básicos: enteros, decimales, bool y char](samples/10-tipos-basicos/README.md)
- [x] [11 · Tuplas y arrays](samples/11-tuplas-arrays/README.md)
- [x] [12 · Shadowing, overflow y conversiones](samples/12-shadowing-overflow-conversiones/README.md)
- [x] [13 · Condiciones e if](samples/13-condiciones-if/README.md)
- [x] [14 · Bucles y rangos](samples/14-bucles-rangos/README.md)
- [x] [15 · match, patrones y let else](samples/15-match-patrones/README.md)
- [x] [16 · Ownership](samples/16-ownership/README.md)
- [x] [17 · Referencias y borrowing](samples/17-borrowing/README.md)
- [x] [18 · Structs y métodos](samples/18-structs/README.md)
- [x] [19 · Enums, Option y match](samples/19-enums/README.md)

### Fase 2 — Rust idiomático (Book cap. 7–11 y 13)
- [x] [20 · Colecciones: Vec, String, HashMap](samples/20-colecciones/README.md)
- [x] [21 · Manejo de errores](samples/21-errores/README.md)
- [x] [22 · Módulos y visibilidad](samples/22-modulos/README.md)
- [x] [23 · Rutas y use](samples/23-rutas-use/README.md)
- [x] [24 · Módulos en archivos, campos privados y dependencias](samples/24-modulos-archivos-dependencias/README.md)
- [x] [25 · Traits](samples/25-traits/README.md)
- [x] [26 · Genéricos](samples/26-genericos/README.md)
- [x] [27 · dyn, derive y traits estándar](samples/27-dyn-derive-traits-estandar/README.md)
- [x] [28 · Lifetimes (tiempos de vida)](samples/28-lifetimes/README.md)
- [x] [29 · Closures](samples/29-closures/README.md)
- [x] [30 · Iteradores: qué son, map, filter y pereza](samples/30-iteradores/README.md)
- [x] [31 · Consumidores, más adaptadores e iterador propio](samples/31-consumidores-iterador-propio/README.md)
- [x] [32 · Testing](samples/32-testing/README.md)

### Fase 3 — Ecosistema (Book cap. 15–16 + crates)
- [x] [33 · Programas de terminal (CLI) con clap](samples/33-cli/README.md)
- [x] [34 · JSON con serde](samples/34-json/README.md)
- [x] [35 · Smart pointers](samples/35-smart-pointers/README.md)
- [x] [36 · Concurrencia: hilos, canales y Mutex](samples/36-concurrencia/README.md)

### Fase 4 — Async y web
- [x] [37 · Async con Tokio](samples/37-async-tokio/README.md)
- [x] [38 · API REST con Axum](samples/38-api-axum/README.md)
- [x] [39 · Base de datos con sqlx](samples/39-db-sqlx/README.md)

### Fase 5 — Loco.rs base
Revisado contra la documentación de **Loco v1.4.0** (publicada el 30-11-2026).

```bash
cargo install loco sea-orm-cli    # sea-orm-cli lo necesitan `generate model` y `generate scaffold`
# así se creó la app de este repo:
cd loco && loco new --name tienda --db sqlite --bg async --assets serverside
```
Con SQLite y `--bg async` no hace falta tener Postgres ni Redis instalados.

> Código y documentación de las fases 5–7: [loco/README.md](loco/README.md) (una sola app: [loco/tienda](loco/tienda)).

- [x] [40](loco/lecciones/40-primer-proyecto.md) · Primer proyecto: `loco new`, estructura, `cargo loco start`, config por entorno (`config/development.yaml`)
- [x] [41](loco/lecciones/41-modelos-migraciones.md) · Modelos y migraciones con SeaORM: `cargo loco generate model`, `cargo loco db migrate`, `cargo loco db entities`
- [x] [42](loco/lecciones/42-scaffold-crud.md) · CRUD con `cargo loco generate scaffold` (el equivalente al *cats app* de Nest)
- [x] [43](loco/lecciones/43-validacion.md) · Validación de requests: `validator` + extractor `JsonValidateWithMessage<T>`
- [x] [44](loco/lecciones/44-auth-jwt.md) · Auth JWT: extractores `auth::JWT` y `auth::JWTWithUser<T>`, contraseñas con argon2
- [x] [45](loco/lecciones/45-seeds-fixtures.md) · Seeds y fixtures: `src/fixtures/*.yaml` + `cargo loco db seed`
- [x] [46](loco/lecciones/46-testing.md) · Testing: `request::<App, _, _>`, `boot_test`

### Fase 6 — Loco por funcionalidad (al estilo de los `sample/` de NestJS)
Un proyecto pequeño por funcionalidad. Solo incluye lo que Loco trae **de fábrica**.

- [x] [47](loco/lecciones/47-workers.md) · Workers y colas (Postgres, SQLite o Redis): `cargo loco generate worker`, trait `BackgroundWorker` (≈ Nest `26-queues`)
- [x] [48](loco/lecciones/48-scheduler.md) · Scheduler: `cargo loco generate scheduler`; cron de 7 campos en UTC o en inglés ("every 1 minute") (≈ `27-scheduling`)
- [x] [49](loco/lecciones/49-tasks.md) · Tasks de CLI: `cargo loco generate task`
- [x] [50](loco/lecciones/50-mailers.md) · Mailers (SMTP, se envían por la cola): `cargo loco generate mailer`
- [x] [51](loco/lecciones/51-storage.md) · Storage y subida de archivos (Local, S3, GCS, Azure): `storage:` en config + multipart de axum (≈ `29-file-upload`, `39-file-storage`)
- [x] [52](loco/lecciones/52-cache.md) · Cache (InMem, Redis o Database): `ctx.cache` (≈ `20-cache`)
- [x] [53](loco/lecciones/53-middlewares.md) · Middlewares (cors, timeout, secure_headers…): `server.middlewares` + `cargo loco middleware`
- [x] [54](loco/lecciones/54-vistas-tera.md) · Vistas server-side con Tera: `format::render().view(...)` (≈ `15-mvc`)
- [x] [55](loco/lecciones/55-live-updates-sse.md) · Live updates: Turbo Streams sobre SSE, `loco_rs::controller::turbo` (≈ `28-sse`). Nuevo en 1.4; solo llega a los navegadores conectados al mismo proceso
- [x] [56](loco/lecciones/56-api-key.md) · Autenticación con API key: `auth::ApiToken<T>`
- [ ] [57](loco/lecciones/57-oauth2.md) · ⚠️ (solo documentada) OAuth2 (GitHub, Google): feature `auth_oauth` + `cargo loco generate oauth <proveedor>`
- [x] [58](loco/lecciones/58-deploy.md) · Deploy: `cargo loco generate deployment docker` (también `nginx` y `lambda`)

### Fase 7 — Lo que Loco NO trae (se hace con axum o crates externos)
Loco funciona sobre axum, así que cualquier crate de axum se puede montar en él.
- [x] [59](loco/lecciones/59-websockets.md) · WebSockets: `axum::extract::ws` o `socketioxide` (≈ `02-gateways`)
- [x] [60](loco/lecciones/60-openapi.md) · OpenAPI/Swagger con `utoipa` (≈ `11-swagger`); Loco no trae integración oficial
- [ ] [61](loco/lecciones/61-proyecto-final.md) · Proyecto final

## Si vienes de NestJS

| NestJS                     | Rust / Loco                                   |
|----------------------------|-----------------------------------------------|
| `npm` / `package.json`     | `cargo` / `Cargo.toml`                        |
| `nest g resource`          | `cargo loco generate scaffold`                |
| `class` + `interface`      | `struct` + `trait`                            |
| `try/catch`                | `Result<T, E>` + `?`                          |
| `null/undefined`           | `Option<T>`                                   |
| Controller                 | Controller (Loco) / handler (axum)            |
| DTO + class-validator      | struct + `validator` + `JsonValidate<T>`      |
| TypeORM / Prisma           | SeaORM                                        |
| Guards (JWT)               | extractor `auth::JWT`                         |
| BullMQ                     | Loco workers                                  |
| `@nestjs/schedule`         | Loco scheduler                                |
| `@nestjs/cache-manager`    | `ctx.cache`                                   |
| `@nestjs/swagger`          | `utoipa` (externo)                            |
| Jest / Vitest              | `#[test]` + `cargo test`                      |

## Compartir lo que aprendo
1. Al terminar cada lección: commit + push a GitHub.
2. Un post corto por lección (LinkedIn / dev.to / X) con el "Lo que aprendí" y el enlace a la carpeta.
3. Al terminar la Fase 2: convertir los READMEs en un sitio con [mdBook](https://rust-lang.github.io/mdBook/), la herramienta con la que se hace el propio Rust Book.
