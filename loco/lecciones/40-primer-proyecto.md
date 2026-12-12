# 40 · Primer proyecto con Loco

> Código de la lección: [tienda/src/controllers/hola.rs](../tienda/src/controllers/hola.rs) · [tienda/src/app.rs](../tienda/src/app.rs)
> Ejecutar (desde `loco/tienda`): `cargo loco start` y, en otra terminal, `curl localhost:5150/api/hola`

<!-- nav -->
[← 39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [Índice](../../README.md#hoja-de-ruta) · [41 · Modelos y migraciones con SeaORM →](41-modelos-migraciones.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **framework** y qué es **Loco**;
- cómo crear un proyecto con `loco new` y arrancarlo con `cargo loco start`;
- para qué sirve cada carpeta del proyecto;
- cómo se escribe un **controller** y se registran sus rutas;
- qué es el **`AppContext`** que reciben los handlers;
- qué son los **hooks** de `src/app.rs`;
- los **entornos** (`development`, `test`, `production`) y sus archivos de configuración en **YAML**;
- los **generadores**: comandos que escriben código por ti.

Conviene haber leído las lecciones [33](../../samples/33-cli/README.md) (CLI con clap), [38](../../samples/38-api-axum/README.md) (Axum: router, handlers, extractores, estado) y [39](../../samples/39-db-sqlx/README.md) (bases de datos).

---

## Conceptos desde cero

### 1. Qué es un framework

En la lección 38 escribiste una API con Axum. Funcionaba, pero tuviste que decidir y montar tú todo: dónde poner cada cosa, cómo guardar los datos, cómo compartir el estado, cómo probarla... En una aplicación real hay mucho más: usuarios y contraseñas, tareas en segundo plano, emails, archivos, configuración distinta para tu ordenador y para el servidor...

Un **framework** es un **esqueleto de aplicación ya organizado**: trae la estructura de carpetas, las piezas más comunes ya conectadas y unas **convenciones** (reglas sobre dónde va cada cosa y cómo se llama). Tú rellenas la parte propia de tu aplicación.

**Analogía:** construir una casa. Con Axum tienes ladrillos, cemento y herramientas de calidad. Con un framework, te entregan la estructura ya levantada, con la instalación eléctrica y la fontanería hechas: tú decides las habitaciones y los muebles.

Si vienes de JavaScript, **NestJS** es un framework (sobre Express); en Ruby, **Rails**.

### 2. Qué es Loco

**Loco** es un framework web para Rust inspirado en Ruby on Rails. No reinventa las piezas: junta las que ya conoces y añade la organización:

| Pieza | Qué hace | Lo viste en |
|---|---|---|
| **Axum** | servidor HTTP, rutas, handlers, extractores | lección 38 |
| **Tokio** | runtime async | lección 37 |
| **SeaORM** (sobre sqlx) | base de datos con structs, sin escribir todo el SQL | lecciones 39 y 41 |
| **serde** | JSON y YAML | lección 34 |
| **clap** | la CLI `cargo loco ...` | lección 33 |

Encima de eso, Loco añade: estructura de carpetas, configuración por entornos, generadores de código, usuarios con login (JWT), tareas en segundo plano, emails, almacenamiento de archivos, caché... Todo eso lo verás en las lecciones 41 a 61.

**Convención sobre configuración.** Es la idea central de Loco (y de Rails): si pones cada cosa donde Loco espera y con el nombre que espera, **funciona sin configurar nada**. Un controller va en `src/controllers/`, sus tests en `tests/requests/`, la configuración de desarrollo en `config/development.yaml`... A cambio de seguir las reglas, te ahorras escribir mucho código de "pegamento".

### 3. Crear y arrancar un proyecto

Loco tiene su propia herramienta de terminal, `loco`, que se instala una vez:

```bash
cargo install loco
```

Para crear un proyecto nuevo (el de este curso ya está creado en `loco/tienda`):

```bash
loco new --name tienda --db sqlite --bg async --assets serverside
```

- `--db sqlite`: usar SQLite como base de datos (lección 39).
- `--bg async`: las tareas en segundo plano se ejecutan dentro del mismo proceso (lección 47).
- `--assets serverside`: preparar el proyecto para generar páginas HTML en el servidor (lección 54).

Para arrancarlo, desde la carpeta del proyecto:

```bash
cd loco/tienda
cargo loco start
```

```text
environment: development
   database: automigrate
     logger: debug
compilation: debug
      modes: server
listening on http://localhost:5150
```

El servidor queda escuchando en el **puerto 5150** (el de Loco por defecto). En otra terminal:

```bash
curl -i localhost:5150/api/hola
```

```text
HTTP/1.1 200 OK
content-type: application/json

{"entorno":"development","mensaje":"¡Hola desde Loco!","puerto":5150}
```

Para pararlo, `Ctrl+C`.

**`cargo loco` no es un programa aparte.** Es un **alias** definido en `.cargo/config.toml` (`loco = "run --"`): `cargo loco start` significa `cargo run -- start`. Es decir, compila **tu** aplicación y la ejecuta con el argumento `start`. Tu aplicación es a la vez el servidor y una CLI (hecha con clap, lección 33), por eso tiene subcomandos:

| Comando | Qué hace |
|---|---|
| `cargo loco start` | arrancar el servidor |
| `cargo loco routes` | listar todas las rutas |
| `cargo loco generate ...` | generar código (sección 8) |
| `cargo loco db migrate` | aplicar las migraciones de la base de datos (lección 41) |
| `cargo loco task ...` | ejecutar una tarea (lección 49) |
| `cargo loco doctor` | comprobar que la configuración y las conexiones están bien |

### 4. La estructura del proyecto

```text
tienda/
├── Cargo.toml
├── config/                 ← configuración por entorno
│   ├── development.yaml
│   ├── test.yaml
│   └── production.yaml
├── migration/              ← cambios en la estructura de la base de datos (lección 41)
├── src/
│   ├── app.rs              ← el centro: qué rutas, workers y tareas tiene la app
│   ├── bin/main.rs         ← el main: arranca la CLI de Loco
│   ├── controllers/        ← handlers HTTP y sus rutas
│   ├── models/             ← los datos y su lógica (base de datos)
│   │   └── _entities/      ← código generado: no se toca a mano
│   ├── dtos/  views/       ← formas de los datos que entran y salen en JSON
│   ├── workers/            ← trabajos en segundo plano (lección 47)
│   ├── tasks/              ← comandos de mantenimiento (lección 49)
│   └── mailers/            ← emails (lección 50)
└── tests/                  ← tests de modelos, peticiones, workers... (lección 46)
```

Si vienes de NestJS:

| Loco | NestJS |
|---|---|
| `src/app.rs` | `AppModule` + `main.ts` |
| `src/controllers/` | controllers |
| `src/models/` | entities + repositories/services |
| `src/dtos/`, `src/views/` | DTOs |
| `config/*.yaml` | `ConfigModule` + `.env` |
| `migration/` | migraciones de TypeORM |

`src/bin/main.rs` es tan corto como esto:

```rust
#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    cli::main::<App, Migrator>().await
}
```

Le pasa a Loco tu aplicación (`App`) y tus migraciones (`Migrator`), y Loco hace el resto: lee los argumentos, carga la configuración, conecta la base de datos y arranca lo que hayas pedido.

### 5. Un controller

Un **controller** es un archivo que agrupa los **handlers** (lección 38) de un mismo tema y la función que registra sus rutas. Este es [hola.rs](../tienda/src/controllers/hola.rs) entero:

```rust
use loco_rs::prelude::*;
use serde_json::json;

#[debug_handler]
async fn hola(State(ctx): State<AppContext>) -> Result<Response> {
    format::json(json!({
        "mensaje": "¡Hola desde Loco!",
        "entorno": ctx.environment.to_string(),
        "puerto": ctx.config.server.port,
    }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/hola").add("/", get(hola))
}
```

Pieza por pieza:

| Pieza | Qué es |
|---|---|
| `use loco_rs::prelude::*;` | trae de golpe todo lo habitual de Loco y Axum (`State`, `Response`, `get`, `format`...) |
| `async fn hola(...)` | un **handler** de Axum, igual que en la lección 38 |
| `State(ctx): State<AppContext>` | el extractor de estado: Loco le da el **`AppContext`** (sección 6) |
| `-> Result<Response>` | devuelve una respuesta o un error de Loco |
| `format::json(...)` | convierte un valor en una respuesta JSON con código 200 |
| `#[debug_handler]` | mejora los mensajes de error del compilador si la firma del handler está mal |
| `Routes::new().prefix("/api/hola")` | todas las rutas de este controller empiezan por `/api/hola` |
| `.add("/", get(hola))` | `GET /api/hola` → `hola` |

Un controller con varias rutas encadena varios `.add(...)`:

```rust
Routes::new()
    .prefix("/api/mascotas")
    .add("/", get(listar))
    .add("/", post(crear))
    .add("/{id}", get(obtener))
    .add("/{id}", delete(borrar))
```

### 6. `AppContext`: todo lo que necesita un handler

En la lección 38, el estado compartido era un `Arc<RwLock<Db>>` que montabas tú. En Loco el estado ya viene hecho: es el **`AppContext`**, un struct con todo lo que la aplicación necesita:

| Campo | Qué es | Lección |
|---|---|---|
| `ctx.db` | la conexión (pool) a la base de datos | 23 |
| `ctx.config` | la configuración leída del YAML | esta |
| `ctx.environment` | el entorno actual (`development`...) | esta |
| `ctx.queue_provider` | la cola de trabajos en segundo plano | 29 |
| `ctx.mailer` | el envío de emails | 32 |
| `ctx.storage` | el almacenamiento de archivos | 33 |
| `ctx.cache` | la caché | 34 |

Cada handler lo pide con `State(ctx): State<AppContext>`. Es barato de clonar (lleva `Arc` dentro, lección 35), así que Loco le da una copia a cada petición.

Si vienes de NestJS: es tu **contenedor de dependencias**. En vez de inyectar servicios en el constructor, los coges del `ctx`.

### 7. `src/app.rs`: los hooks de la aplicación

[src/app.rs](../tienda/src/app.rs) es el centro de la aplicación. Define un struct `App` e implementa para él el trait **`Hooks`** de Loco (lección 25). Cada método del trait es un **hook** (gancho): un punto donde Loco te pregunta algo o te deja hacer algo durante el arranque.

```rust
pub struct App;

#[async_trait]
impl Hooks for App {
    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::hola::routes())
            .add_route(controllers::mascotas::routes())
            // ...
    }

    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> { ... }
    fn register_tasks(tasks: &mut Tasks) { ... }
    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> { ... }
    // ...
}
```

| Hook | Loco te pregunta... | Lección |
|---|---|---|
| `routes` | ¿qué controllers tiene la app? | esta |
| `after_context` | ¿quieres cambiar algo del `AppContext` antes de arrancar? | 33, 37 |
| `connect_workers` | ¿qué trabajos en segundo plano hay? | 29 |
| `register_tasks` | ¿qué tareas de terminal hay? | 31 |
| `seed` | ¿con qué datos iniciales llenar la base de datos? | 27 |
| `initializers` | ¿qué piezas extra hay que preparar al arrancar? | 36 |

**Un controller que no se añade en `routes` no existe**: sus rutas no se registran. Es lo mismo que pasaba con `mod` en la lección 22.

`AppRoutes::with_default_routes()` añade las rutas que trae Loco de serie, útiles para saber si el servidor está vivo:

```text
$ curl localhost:5150/_ping
{"ok":true}
```

Para ver todas las rutas registradas:

```bash
cargo loco routes
```

```text
/_health GET                                       /_health
/_ping GET                                         /_ping
/api
│  ├─ /hola GET                                    /api/hola
│  ├─ /mascotas
│  │  ├─ GET                                       /api/mascotas
│  │  ├─ POST                                      /api/mascotas
│  │  └─ /{id}
│  │     ├─ GET                                    /api/mascotas/{id}
│  │     ├─ PUT                                    /api/mascotas/{id}
│  │     └─ DELETE                                 /api/mascotas/{id}
...
```

Una ruta que no existe devuelve un **404** con una página de bienvenida de Loco (solo fuera de producción), que explica cómo desactivarla.

### 8. Entornos y configuración en YAML

Una aplicación no se configura igual en tu ordenador, en los tests y en el servidor real: la base de datos es otra, el nivel de detalle de los mensajes es otro, las claves secretas son otras... Cada una de esas situaciones es un **entorno**:

| Entorno | Para qué | Archivo |
|---|---|---|
| `development` | programar en tu ordenador (el de por defecto) | `config/development.yaml` |
| `test` | ejecutar los tests | `config/test.yaml` |
| `production` | el servidor real, con usuarios de verdad | `config/production.yaml` |

Se elige con la opción `-e` (`cargo loco start -e production`) o con la variable de entorno `LOCO_ENV` (`LOCO_ENV=production cargo loco start`).

La configuración se escribe en **YAML**, un formato de texto donde la **sangría** (los espacios al principio de la línea) indica qué va dentro de qué:

```yaml
server:
  port: <%= get_env(name="PORT", default="5150") %>
  binding: <%= get_env(name="BINDING", default="localhost") %>
  host: http://localhost
```

- `server:` contiene `port`, `binding` y `host`, porque están sangrados debajo.
- `clave: valor` asigna un valor.
- Es como un JSON sin llaves ni comillas: `{"server": {"port": 5150, ...}}`.

**`<%= get_env(...) %>`** no es YAML: es una **plantilla** que Loco resuelve al arrancar. `get_env(name="PORT", default="5150")` significa "usa la variable de entorno `PORT` si existe; si no, 5150". Así puedes cambiar valores sin tocar el archivo:

```bash
PORT=5151 cargo loco start
```

Las **variables de entorno** son valores que se le pasan a un programa desde fuera (el sistema, la terminal, el servidor). Son la forma habitual de dar las claves secretas en producción sin escribirlas en el código.

En los handlers, la configuración está en `ctx.config`: por eso `/api/hola` puede responder con el puerto (`ctx.config.server.port`).

### 9. Generadores

Un **generador** es un comando que **escribe código por ti** siguiendo las convenciones de Loco: crea los archivos en su carpeta, con la estructura correcta, y los registra donde haga falta.

```bash
cargo loco generate controller saludos             # un controller con su test
cargo loco generate model producto nombre:string precio:int   # modelo + migración (lección 41)
cargo loco generate scaffold mascota nombre:string             # todo el CRUD (lección 42)
cargo loco generate worker reporte                 # trabajo en segundo plano (lección 47)
cargo loco generate task limpiar                   # tarea de terminal (lección 49)
```

Es el equivalente de `nest g controller ...`. El código generado es código normal: lo lees, lo entiendes y lo cambias como quieras.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer [hola.rs](../tienda/src/controllers/hola.rs) y probar `curl localhost:5150/api/hola` | Un handler, `format::json` y `routes()` (sección 5) |
| 🟡 Intermedio | Seguir en [app.rs](../tienda/src/app.rs) cómo `Hooks::routes` monta cada controller, y comparar con `cargo loco routes` | El trait `Hooks` y el registro de rutas (sección 7) |
| 🔴 Avanzado | Leer [config/development.yaml](../tienda/config/development.yaml) y arrancar con `PORT=5151 cargo loco start` | Configuración por entorno y plantillas `get_env` (sección 8) |

**Del código, lo que no se ha explicado arriba:**
- `env!("CARGO_CRATE_NAME")` en `app_name()` es una macro que lee, **al compilar**, el nombre del crate del `Cargo.toml`.
- `#[async_trait]` encima de `impl Hooks for App` permite que un trait tenga métodos `async`. Es un detalle técnico; basta con saber que tiene que estar.
- El resto de hooks de `app.rs` (`after_context`, `connect_workers`, `register_tasks`, `truncate`, `seed`) se explican en sus lecciones, indicadas en los comentarios del propio archivo.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `nest new` | `loco new` |
| `npm run start:dev` | `cargo loco start` |
| `nest g controller x` | `cargo loco generate controller x` |
| `@Controller('api/hola')` | `Routes::new().prefix("/api/hola")` |
| `@Get()` | `.add("/", get(hola))` |
| registrar el controller en el módulo | `.add_route(controllers::hola::routes())` en `app.rs` |
| inyectar servicios por constructor | `State(ctx): State<AppContext>` |
| `ConfigModule` + `.env` | `config/<entorno>.yaml` + variables de entorno |
| `NODE_ENV` | `LOCO_ENV` |
| puerto 3000 | puerto 5150 |

## Errores comunes

| Problema | Causa | Solución |
|---|---|---|
| Una ruta nueva da 404 | El controller no está en `routes()` de `app.rs` | Añadir `.add_route(controllers::x::routes())` |
| `Address already in use` al arrancar | Ya hay otra app (u otra copia) en el 5150 | Pararla, o `PORT=5151 cargo loco start` |
| `cargo loco` tarda en arrancar | Compila la aplicación antes de ejecutarla | Normal; las siguientes veces solo recompila lo cambiado |
| Error al leer la configuración | Sangría incorrecta en el YAML | Revisar los espacios: en YAML no se pueden usar tabuladores |
| `the trait bound ... Handler<_, _> is not satisfied` | Firma del handler incorrecta | `#[debug_handler]` encima da un mensaje más claro |
| Un archivo nuevo en `controllers/` no compila o no se usa | Falta `pub mod x;` en `controllers/mod.rs` | Añadirlo (los generadores lo hacen solos) |

## Cómo funciona Loco por dentro

**Tu aplicación es una CLI.** `src/bin/main.rs` llama a `cli::main::<App, Migrator>()`, que usa clap (lección 33) para leer el subcomando (`start`, `routes`, `task`...). Según cuál sea, carga la configuración, prepara el `AppContext` y hace lo que toca.

**Los hooks son un trait.** No hay decoradores ni nada que se descubra mientras el programa corre: Loco llama a los métodos de `impl Hooks for App`, y el compilador comprueba que existen y que los tipos encajan. Si un controller no se registra en `routes`, simplemente no existe.

**Debajo, Axum.** Cada `Routes` de un controller se convierte en un `Router` de Axum, y `AppRoutes` los junta todos y añade los middlewares configurados en el YAML. El `AppContext` se pasa como estado con `with_state`, exactamente como en la lección 38.

## Resumen

- Un **framework** da la estructura y las piezas comunes ya conectadas; tú escribes lo propio de tu aplicación.
- **Loco** junta Axum, Tokio, SeaORM, serde y clap, con convenciones al estilo de Rails: **convención sobre configuración**.
- `loco new` crea el proyecto; **`cargo loco start`** lo arranca en el puerto **5150**. `cargo loco` es un alias de `cargo run --`.
- Un **controller** tiene handlers y una función `routes()` con `Routes::new().prefix(...).add(...)`.
- **`AppContext`** (con `State(ctx)`) da acceso a la base de datos, la configuración, la caché, los emails...
- **`src/app.rs`** implementa los **hooks** del trait `Hooks`: rutas, workers, tareas, seeds...
- Cada **entorno** (`development`, `test`, `production`) tiene su **YAML** en `config/`; `get_env` lee variables de entorno.
- Los **generadores** (`cargo loco generate ...`) escriben el código con la estructura correcta.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Framework](../../glosario/40-primer-proyecto/framework.md) · [Loco](../../glosario/40-primer-proyecto/loco.md) · [Convención sobre configuración](../../glosario/40-primer-proyecto/convencion-sobre-configuracion.md) · [Generador](../../glosario/40-primer-proyecto/generador.md) · [Controller](../../glosario/40-primer-proyecto/controller.md) · [Hook de la app](../../glosario/40-primer-proyecto/hook-de-la-app.md) · [AppContext](../../glosario/40-primer-proyecto/appcontext.md) · [Entorno](../../glosario/40-primer-proyecto/entorno.md) · [YAML](../../glosario/40-primer-proyecto/yaml.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [Índice](../../README.md#hoja-de-ruta) · [41 · Modelos y migraciones con SeaORM →](41-modelos-migraciones.md)
<!-- /nav -->
