# 38 · API REST con Axum

> Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p api-axum` (y en otra terminal, los `curl` de abajo) · Tests: `cargo test -p api-axum`

<!-- nav -->
[← 37 · Async con Tokio](../37-async-tokio/README.md) · [Índice](../../README.md#hoja-de-ruta) · [39 · Base de datos con sqlx →](../39-db-sqlx/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **servidor**, un **cliente** y una **API web**;
- cómo funciona **HTTP**: peticiones (método, ruta, cabeceras, cuerpo) y respuestas (código de estado, cuerpo);
- qué es **REST** y **CRUD**;
- cómo probar una API desde la terminal con **`curl`**;
- **Axum**: rutas (`Router`), funciones que atienden peticiones (**handlers**) y **extractores** (`Path`, `Query`, `Json`, `State`);
- cómo devolver respuestas con su código de estado, y tus propios errores con **`IntoResponse`**;
- **estado compartido** entre peticiones y **middleware**;
- cómo probar la API sin arrancar el servidor.

Esta lección junta todo lo anterior: structs y enums, `Result` y errores propios (09), traits (11), closures (13), JSON con serde (16), `Arc` y `RwLock` (17–18) y async (19). Axum es además la base sobre la que está construido **Loco**, el framework de las lecciones 40 en adelante.

---

## Conceptos desde cero

### 1. Cliente, servidor y API

Cuando abres una web o una app del móvil, intervienen dos programas:

- el **cliente**: el navegador o la app, que **pide** cosas;
- el **servidor**: un programa en otro ordenador que **responde** a esas peticiones.

**Analogía:** un restaurante. Tú (cliente) le pides un plato al camarero; la cocina (servidor) lo prepara y te lo trae. No necesitas saber cómo se cocina: solo qué hay en la carta y cómo pedirlo.

Una **API web** es esa "carta": la lista de cosas que un servidor sabe hacer y cómo pedírselas. Por ejemplo: "pide `GET /gatos` y te devuelvo la lista de gatos en JSON". En esta lección vas a escribir el servidor de una API para gestionar gatos.

### 2. HTTP: el idioma de la web

Cliente y servidor hablan **HTTP**: un protocolo (un conjunto de reglas) para enviar **peticiones** y **respuestas** en forma de texto.

**Una petición** tiene:

```text
POST /gatos HTTP/1.1                  ← método y ruta
content-type: application/json        ← cabeceras (información extra)

{"nombre":"Michi","edad":3}           ← cuerpo (opcional): los datos que envías
```

| Parte | Qué es | Ejemplo |
|---|---|---|
| **Método** | qué quieres hacer | `GET`, `POST`, `DELETE`... |
| **Ruta** | sobre qué recurso | `/gatos`, `/gatos/1` |
| **Parámetros de consulta** | opciones, después de `?` | `/gatos?edad_max=5` |
| **Cabeceras** | información extra, `nombre: valor` | `content-type: application/json` |
| **Cuerpo** | los datos que envías | `{"nombre":"Michi","edad":3}` |

**Una respuesta** tiene:

```text
HTTP/1.1 201 Created                  ← código de estado
content-type: application/json        ← cabeceras

{"id":1,"nombre":"Michi","edad":3}    ← cuerpo: los datos que devuelve
```

### 3. Métodos, REST y CRUD

Casi todas las aplicaciones hacen cuatro operaciones con sus datos, que se conocen como **CRUD**: **C**reate (crear), **R**ead (leer), **U**pdate (actualizar) y **D**elete (borrar).

**REST** es una forma de organizar una API: cada tipo de dato es un **recurso** con su ruta (`/gatos`), y el **método HTTP** dice qué operación hacer:

| Operación | Método | Ruta | Ejemplo |
|---|---|---|---|
| Listar | `GET` | `/gatos` | todos los gatos |
| Leer uno | `GET` | `/gatos/1` | el gato 1 |
| Crear | `POST` | `/gatos` | con los datos en el cuerpo |
| Actualizar | `PUT` o `PATCH` | `/gatos/1` | cambiar el gato 1 |
| Borrar | `DELETE` | `/gatos/1` | borrar el gato 1 |

`GET` solo lee y no lleva cuerpo; `POST`, `PUT` y `PATCH` llevan los datos en el cuerpo, normalmente en JSON.

### 4. Códigos de estado

Cada respuesta empieza con un **código de estado**: un número que resume cómo fue. La primera cifra dice el tipo:

| Código | Nombre | Cuándo |
|---|---|---|
| **200** | OK | todo bien |
| **201** | Created | se creó algo (respuesta típica de `POST`) |
| **204** | No Content | todo bien, sin nada que devolver (típico de `DELETE`) |
| **400** | Bad Request | la petición está mal formada |
| **401** | Unauthorized | no te has identificado (falta la credencial) |
| **403** | Forbidden | te has identificado, pero no tienes permiso |
| **404** | Not Found | no existe |
| **405** | Method Not Allowed | la ruta existe, pero no con ese método |
| **415** | Unsupported Media Type | el cuerpo no tiene el formato esperado |
| **422** | Unprocessable Entity | el formato es correcto, pero los datos no son válidos |
| **500** | Internal Server Error | fallo en el servidor (un bug) |

**2xx** = bien. **4xx** = error **del cliente** (pidió algo mal). **5xx** = error **del servidor**.

### 5. Probar una API con `curl`

**`curl`** es un programa de terminal que hace peticiones HTTP. Arranca el servidor de la lección en una terminal:

```bash
cargo run -p api-axum
```

```text
escuchando en http://127.0.0.1:3000
```

Y en **otra** terminal, haz peticiones (`-i` muestra también el código y las cabeceras):

```bash
curl -i localhost:3000/saludo/Ana
```

```text
HTTP/1.1 200 OK
content-type: text/plain; charset=utf-8

Hola, Ana
```

Opciones de `curl` que usarás:

| Opción | Para qué | Ejemplo |
|---|---|---|
| `-i` | ver código y cabeceras de la respuesta | `curl -i ...` |
| `-X MÉTODO` | usar otro método (por defecto `GET`) | `-X POST`, `-X DELETE` |
| `-H 'nombre: valor'` | añadir una cabecera | `-H 'content-type: application/json'` |
| `-d 'datos'` | enviar un cuerpo | `-d '{"nombre":"Michi","edad":3}'` |

`localhost` significa "este mismo ordenador" y `3000` es el **puerto**: el número de "puerta" por la que escucha el servidor.

### 6. Tu primer servidor con Axum

**Axum** es un crate para escribir servidores web. Un servidor mínimo tiene tres piezas:

```rust
use axum::{Router, routing::get};

async fn raiz() -> &'static str {                // 1. un handler
    "API de gatos 🐱"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(raiz));   // 2. el router

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();       // 3. arrancar
}
```

1. **Handler**: una función `async` que atiende una petición y devuelve la respuesta.
2. **Router**: la tabla que dice "para esta ruta y este método, llama a este handler". `get(raiz)` significa "las peticiones `GET`".
3. **`serve`**: abre el puerto y se queda esperando peticiones para siempre. Cada petición que llega se atiende en su propia tarea async (lección 37).

```text
$ curl -i localhost:3000/
HTTP/1.1 200 OK
content-type: text/plain; charset=utf-8

API de gatos 🐱
```

Axum puso solo el código 200 y el `content-type`, porque el handler devolvió un texto.

### 7. El Router: rutas y métodos

Cada `.route(ruta, métodos)` añade una entrada a la tabla. Una ruta puede atender varios métodos, encadenándolos:

```rust
Router::new()
    .route("/", get(raiz))
    .route("/saludo/{nombre}", get(saludo))
    .route("/gatos", get(listar).post(crear))           // GET y POST en /gatos
    .route("/gatos/{id}", get(obtener).delete(borrar))  // GET y DELETE en /gatos/1
```

- `{nombre}` y `{id}` son **partes variables** de la ruta: `/gatos/{id}` encaja con `/gatos/1`, `/gatos/42`...
- Si la ruta no existe → **404**. Si existe pero no con ese método → **405**, y Axum dice cuáles sí valen:

```text
$ curl -i -X PUT localhost:3000/gatos
HTTP/1.1 405 Method Not Allowed
allow: GET,HEAD,POST
```

### 8. Extractores: sacar datos de la petición

Un handler pide lo que necesita **en sus parámetros**, y Axum se lo da. Esos parámetros se llaman **extractores**:

| Extractor | Saca... | De | Ejemplo |
|---|---|---|---|
| `Path<T>` | partes variables de la ruta | `/gatos/{id}` | `Path(id): Path<u32>` |
| `Query<T>` | parámetros después de `?` | `/gatos?edad_max=5` | `Query(f): Query<Filtro>` |
| `Json<T>` | el cuerpo, en JSON | `{"nombre":"Michi"}` | `Json(dto): Json<CrearGato>` |
| `State<T>` | el estado compartido de la app | (sección 10) | `State(db): State<AppState>` |

**`Path`**, la parte variable de la ruta:

```rust
async fn saludo(Path(nombre): Path<String>) -> String {
    format!("Hola, {nombre}")
}
```

`Path(nombre): Path<String>` es un **patrón** (lección 19): el parámetro es un `Path<String>` y lo desempaqueta en la variable `nombre`. Si el tipo es `u32` y la ruta trae otra cosa, Axum responde por ti:

```text
$ curl -i localhost:3000/gatos/abc
HTTP/1.1 400 Bad Request

Invalid URL: Cannot parse `abc` to a `u32`
```

**`Query`**, los parámetros de consulta. Se describen con un struct que implementa `Deserialize` (lección 34):

```rust
#[derive(Deserialize)]
struct Filtro {
    edad_max: Option<u8>,     // opcional: /gatos o /gatos?edad_max=5
}

async fn listar(State(db): State<AppState>, Query(f): Query<Filtro>) -> Json<Vec<Gato>> { ... }
```

```text
$ curl localhost:3000/gatos?edad_max=5
[{"id":1,"nombre":"Michi","edad":3}]
```

**`Json`**, el cuerpo. También con un struct `Deserialize`, que hace de **DTO** (los datos que llegan para crear un gato):

```rust
#[derive(Deserialize)]
struct CrearGato {
    nombre: String,
    edad: u8,
}

async fn crear(State(db): State<AppState>, Json(dto): Json<CrearGato>) -> ... { ... }
```

```text
$ curl -i -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"Michi","edad":3}'
HTTP/1.1 201 Created
content-type: application/json

{"id":1,"nombre":"Michi","edad":3}
```

**Si los datos no encajan, el handler ni se ejecuta.** Axum valida antes, con las reglas de serde:

```text
$ curl -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"X"}'
HTTP/1.1 422 Unprocessable Entity

Failed to deserialize the JSON body into the target type: missing field `edad` at line 1 column 14
```

```text
$ curl -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"X","edad":"tres"}'
HTTP/1.1 422 Unprocessable Entity

Failed to deserialize the JSON body into the target type: edad: invalid type: string "tres", expected u8 at line 1 column 27
```

```text
$ curl -X POST localhost:3000/gatos -d 'nada'
HTTP/1.1 415 Unsupported Media Type

Expected request with `Content-Type: application/json`
```

Dentro del handler, `dto` siempre es un `CrearGato` válido. Es lo que en NestJS hacen los decoradores (`@Param`, `@Body`) y el `ValidationPipe`, pero comprobado con tipos.

### 9. Respuestas: `IntoResponse`

Un handler puede devolver muchas cosas, siempre que implementen el trait **`IntoResponse`** ("se puede convertir en una respuesta HTTP"):

| Devuelves | Respuesta |
|---|---|
| `&str` o `String` | 200, texto |
| `Json(valor)` | 200, el valor en JSON |
| `StatusCode::NO_CONTENT` | solo el código |
| `(StatusCode::CREATED, Json(valor))` | código elegido + JSON |
| `Result<A, B>` | `A` si es `Ok`, `B` si es `Err` (los dos `IntoResponse`) |

Por ejemplo, `crear` devuelve un 201 con el gato creado:

```rust
async fn crear(...) -> Result<(StatusCode, Json<Gato>), ApiError> {
    // ...
    Ok((StatusCode::CREATED, Json(gato)))
}
```

### 10. Estado compartido

Los handlers necesitan datos comunes a todas las peticiones: la base de datos, la configuración... Eso es el **estado** de la aplicación.

Como cada petición se atiende en su propia tarea, y pueden ir en hilos distintos (lección 37), el estado se comparte con las herramientas de la lección 36: **`Arc`** para tener varios dueños y **`RwLock`** para modificarlo sin conflictos.

```rust
#[derive(Default)]
struct Db {
    siguiente_id: u32,
    gatos: BTreeMap<u32, Gato>,
}

type AppState = Arc<RwLock<Db>>;      // un alias, para no repetir el tipo largo

// al construir el router:
Router::new()
    .route("/gatos", get(listar).post(crear))
    .with_state(AppState::default())  // el estado que recibirán los handlers
```

Cada handler lo pide con el extractor `State`:

```rust
async fn listar(State(db): State<AppState>, ...) -> Json<Vec<Gato>> {
    let db = db.read().unwrap();      // candado de lectura: muchos a la vez
    ...
}

async fn crear(State(db): State<AppState>, ...) -> ... {
    let mut db = db.write().unwrap(); // candado de escritura: uno solo
    ...
}
```

Aquí la "base de datos" es un mapa en memoria (se borra al parar el servidor). En la [lección 39](../39-db-sqlx/README.md) se cambia por una base de datos real, y el estado pasa a ser el *pool* de conexiones.

Si vienes de NestJS: es el equivalente a inyectar un *Service* en el controlador.

### 11. Tus propios errores como respuestas

Igual que en la lección 21, los errores de la aplicación se describen con un **enum**. Implementándole `IntoResponse`, decides en un solo sitio cómo se convierte cada error en una respuesta HTTP:

```rust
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
```

Y los handlers devuelven `Result<..., ApiError>`:

```rust
async fn obtener(State(db): State<AppState>, Path(id): Path<u32>) -> Result<Json<Gato>, ApiError> {
    db.read().unwrap().gatos.get(&id).cloned().map(Json).ok_or(ApiError::NoEncontrado(id))
}
```

```text
$ curl -i localhost:3000/gatos/99
HTTP/1.1 404 Not Found
content-type: application/json

{"error":"gato 99 no existe"}
```

```text
$ curl -i -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"","edad":3}'
HTTP/1.1 422 Unprocessable Entity
content-type: application/json

{"error":"el nombre no puede estar vacío"}
```

El handler solo dice **qué** falló (`ApiError::NoEncontrado(id)`); el **cómo se responde** está en un único sitio. Es lo que hacen los *exception filters* de NestJS. Y con `?`, los errores se propagan solos (lección 21).

### 12. Middleware: código antes de cada handler

Un **middleware** es código que se ejecuta **antes** (y después) de los handlers. Sirve para cosas comunes a muchas rutas: comprobar que el usuario está identificado, registrar las peticiones, medir tiempos...

**Analogía:** el control de seguridad de un aeropuerto. Todos pasan por él antes de llegar a la puerta de embarque, y puede **dejarte pasar** o **pararte**.

```rust
async fn requiere_api_key(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) {
        Some("secreto") => Ok(next.run(req).await),   // dejar pasar: llamar al siguiente
        _ => Err(StatusCode::UNAUTHORIZED),            // parar: responder 401
    }
}
```

- Recibe la petición (`req`) y `next`, que representa "lo que viene después" (otro middleware o el handler).
- `next.run(req).await` deja pasar la petición y devuelve la respuesta del handler.
- Devolver un error sin llamar a `next` corta la petición: el handler no se ejecuta.

Se aplica a un grupo de rutas:

```rust
let admin = Router::new()
    .route("/stats", get(stats))
    .route_layer(middleware::from_fn(requiere_api_key));   // solo a estas rutas

Router::new()
    .nest("/admin", admin)      // todas las rutas de admin, bajo /admin
```

```text
$ curl -i localhost:3000/admin/stats
HTTP/1.1 401 Unauthorized

$ curl -i localhost:3000/admin/stats -H 'x-api-key: secreto'
HTTP/1.1 200 OK
content-type: application/json

{"total":1}
```

`.nest("/admin", admin)` monta un router dentro de otro con un prefijo: `/stats` pasa a ser `/admin/stats`. Es el equivalente a un módulo con prefijo en NestJS, y el middleware a un *Guard*.

### 13. Probar la API sin arrancar el servidor

Arrancar el servidor y lanzar `curl` a mano no sirve para tests automáticos. Como el router se construye en una función (`fn app(state) -> Router`), los tests pueden **enviarle peticiones directamente, en memoria**, sin abrir ningún puerto:

```rust
use tower::ServiceExt;   // aporta .oneshot()

#[tokio::test]
async fn saludo() {
    let app = app(AppState::default());
    let req = Request::get("/saludo/Ana").body(Body::empty()).unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
```

`oneshot` envía **una** petición al router y devuelve la respuesta. Es rápido y cada test empieza con un estado limpio.

---

## Qué hay en el código

[src/main.rs](src/main.rs) es la API completa de gatos. Arranca el servidor con `cargo run -p api-axum` y prueba en otra terminal:

```bash
curl localhost:3000/saludo/Ana
curl -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"Michi","edad":3}'
curl -X POST localhost:3000/gatos -H 'content-type: application/json' -d '{"nombre":"Tom","edad":9}'
curl localhost:3000/gatos
curl 'localhost:3000/gatos?edad_max=5'
curl localhost:3000/gatos/1
curl -X DELETE localhost:3000/gatos/2
curl localhost:3000/admin/stats -H 'x-api-key: secreto'
```

```text
Hola, Ana
{"id":1,"nombre":"Michi","edad":3}
{"id":2,"nombre":"Tom","edad":9}
[{"id":1,"nombre":"Michi","edad":3},{"id":2,"nombre":"Tom","edad":9}]
[{"id":1,"nombre":"Michi","edad":3}]
{"id":1,"nombre":"Michi","edad":3}

{"total":1}
```

(El `DELETE` responde 204 sin cuerpo.) Para parar el servidor, `Ctrl+C`.

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `raiz`, `saludo` | Handlers que devuelven texto y el extractor `Path` (secciones 6–8) |
| 🟡 Intermedio | `Gato`, `CrearGato`, `Filtro`, `Db`, `listar`, `obtener`, `crear`, `borrar` | CRUD con `State<Arc<RwLock<_>>>`, `Json`, `Query`, códigos 201 y 204 (secciones 8–10) |
| 🔴 Avanzado | `ApiError`, `requiere_api_key`, `stats`, `app`, `mod tests` | Errores con `IntoResponse`, middleware, `nest`, tests con `oneshot` (secciones 11–13) |

**Del código, lo que no se ha explicado arriba:**
- `BTreeMap` es como un `HashMap` (lección 20), pero mantiene las claves **ordenadas**; así la lista de gatos sale por orden de id.
- `f.edad_max.is_none_or(|max| g.edad <= max)`: "si no hay filtro, vale cualquiera; si lo hay, la edad debe ser menor o igual".
- `.cloned()`: los gatos están dentro del candado; se copian para devolverlos después de soltarlo.
- `.map(Json)`: aplicar `Json` como si fuera una función, para envolver el gato encontrado. `.ok_or(ApiError::NoEncontrado(id))` convierte el `None` en el error (lección 21).
- `json!({ "error": mensaje })` crea el JSON del error sin struct (lección 34).
- `route_layer` aplica el middleware solo a las rutas que **existen** en ese router; una ruta inexistente sigue dando 404, no 401.
- En los tests, la función `pedir` construye la petición con `Request::builder()`, añade las cabeceras necesarias y lee el cuerpo de la respuesta con `to_bytes`.
- `tower` es la librería sobre la que está construido Axum; solo hace falta en los tests (`[dev-dependencies]` en el `Cargo.toml`: dependencias que solo se usan al probar).

## Si vienes de NestJS

| NestJS | Axum |
|---|---|
| `@Controller('gatos')` + `@Get()` | `.route("/gatos", get(listar))` |
| método del controlador | handler (`async fn`) |
| `@Param('id') id: string` | `Path(id): Path<u32>` |
| `@Query() filtro` | `Query(f): Query<Filtro>` |
| `@Body() dto: CrearGatoDto` | `Json(dto): Json<CrearGato>` |
| `ValidationPipe` | la deserialización de serde (422 si no encaja) |
| Service inyectado | `State(db): State<AppState>` |
| `@HttpCode(201)` | devolver `(StatusCode::CREATED, ...)` |
| `throw new NotFoundException()` | `Err(ApiError::NoEncontrado(id))` |
| Exception filter | `impl IntoResponse for ApiError` |
| Guard | `middleware::from_fn` |
| Módulo con prefijo | `.nest("/admin", router)` |
| `supertest` | `oneshot` de tower |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `the trait bound fn(...) {handler}: Handler<_, _> is not satisfied` | Un parámetro no es un extractor, falta `async`, o el retorno no es `IntoResponse` | Revisar la firma; el crate `axum-macros` con `#[debug_handler]` da un mensaje más claro |
| El extractor `Json` da error de compilación al ponerlo antes que otros | `Json` lee el cuerpo y tiene que ser **el último** parámetro | Moverlo al final |
| 415 Unsupported Media Type | Falta la cabecera `content-type: application/json` | Añadirla en el cliente (`-H` en curl) |
| 422 con `missing field` | El JSON no trae un campo obligatorio | Enviarlo, o hacerlo `Option` en el DTO |
| 404 en una ruta que crees que existe | Ruta mal escrita, o falta el prefijo de `nest` | Revisar `.route(...)` y `.nest(...)` |
| 405 Method Not Allowed | La ruta existe, pero no con ese método | Añadir el método: `get(a).post(b)` |
| `Address already in use` al arrancar | Ya hay otro programa (u otra copia) en el puerto 3000 | Parar el otro, o usar otro puerto |
| `missing ... State` / el estado no compila | Falta `.with_state(...)` o el tipo no coincide | Mismo tipo en `with_state` y en `State<...>` |

## Cómo funciona Rust por dentro

**Los extractores son traits.** Cada tipo que puede ir como parámetro de un handler implementa un trait de Axum (`FromRequestParts` o `FromRequest`). Antes de llamar a tu función, Axum ejecuta cada extractor en orden; si uno falla, devuelve su error como respuesta y tu handler no se llama. Por eso los handlers son funciones normales, fáciles de leer y de probar.

**Todo se comprueba al compilar.** No hay reflexión ni un contenedor de inyección de dependencias decidiendo cosas mientras el programa corre: qué extractores usa cada handler y qué devuelve se resuelve al compilar. Por eso los errores de un handler mal escrito aparecen antes de ejecutar.

**Tower y los servicios.** Axum está construido sobre `tower::Service`: "algo que recibe una petición y devuelve, de forma asíncrona, una respuesta". El router, cada handler y cada middleware son servicios que se envuelven unos a otros como capas. Por eso los tests pueden llamar al router directamente con `oneshot`.

**El estado debe ser `Clone + Send + Sync`.** Axum clona el estado para cada petición, y las peticiones pueden ir en hilos distintos. `Arc` hace que clonar sea barato (sumar 1 a un contador) y `RwLock` protege el acceso.

## Resumen

- Un **servidor** responde a las peticiones de los **clientes**; una **API** es la lista de cosas que sabe hacer.
- **HTTP**: la petición lleva **método**, **ruta**, **cabeceras** y **cuerpo**; la respuesta, un **código de estado** y un cuerpo.
- **REST**: un recurso por ruta y el método dice la operación (**CRUD**: `POST` crear, `GET` leer, `PUT`/`PATCH` actualizar, `DELETE` borrar).
- Códigos: **2xx** bien, **4xx** error del cliente, **5xx** error del servidor.
- **Axum**: un **Router** asigna rutas y métodos a **handlers** (`async fn`).
- **Extractores** (`Path`, `Query`, `Json`, `State`) sacan los datos de la petición y la validan antes del handler.
- Lo que devuelve un handler implementa **`IntoResponse`**; un enum de errores con `IntoResponse` centraliza las respuestas de error.
- **Estado compartido** con `Arc<RwLock<...>>` y `.with_state(...)`; **middleware** con `from_fn`; tests sin red con **`oneshot`**.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[HTTP](../../glosario/38-api-axum/http.md) · [Código de estado](../../glosario/38-api-axum/codigo-de-estado.md) · [Router](../../glosario/38-api-axum/router.md) · [Handler](../../glosario/38-api-axum/handler.md) · [Extractor](../../glosario/38-api-axum/extractor.md) · [Estado compartido](../../glosario/38-api-axum/estado-compartido.md) · [Middleware](../../glosario/38-api-axum/middleware.md) · [`IntoResponse`](../../glosario/38-api-axum/intoresponse.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 37 · Async con Tokio](../37-async-tokio/README.md) · [Índice](../../README.md#hoja-de-ruta) · [39 · Base de datos con sqlx →](../39-db-sqlx/README.md)
<!-- /nav -->
