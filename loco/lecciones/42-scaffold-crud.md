# 42 · CRUD con scaffold

> Código de la lección: [tienda/src/controllers/mascotas.rs](../tienda/src/controllers/mascotas.rs) · [tienda/src/dtos/mascotas.rs](../tienda/src/dtos/mascotas.rs) · [tienda/src/dtos/common.rs](../tienda/src/dtos/common.rs)
> Probar (con el servidor arrancado): `curl localhost:5150/api/mascotas`

<!-- nav -->
[← 41 · Modelos y migraciones con SeaORM](41-modelos-migraciones.md) · [Índice](../../README.md#hoja-de-ruta) · [43 · Validación de peticiones →](43-validacion.md)
<!-- /nav -->

## Qué vas a aprender

- qué es **CRUD** y cómo se corresponde con los métodos HTTP;
- qué es un **scaffold** y qué archivos crea `cargo loco generate scaffold`;
- cómo es por dentro cada uno de los **5 handlers** de un recurso;
- qué es la **paginación** y cómo funciona `?page=1&page_size=10`;
- cómo responder **404** con un cuerpo de error propio;
- qué devuelve Loco cuando el JSON que llega no es válido.

Usa lo visto en las lecciones [38](../../samples/38-api-axum/README.md) (handlers, extractores, códigos de estado) y [41](41-modelos-migraciones.md) (`find`, `ActiveModel`, DTO).

---

## Conceptos desde cero

### 1. CRUD: las cuatro operaciones

Casi todo lo que hace una API con sus datos se reduce a cuatro operaciones. Sus iniciales en inglés forman **CRUD**:

| Letra | Operación | Método HTTP | Ruta | Respuesta típica |
|---|---|---|---|---|
| **C**reate | crear | `POST` | `/api/mascotas` | `201 Created` + la mascota creada |
| **R**ead | leer todas | `GET` | `/api/mascotas` | `200 OK` + una lista |
| **R**ead | leer una | `GET` | `/api/mascotas/1` | `200 OK`, o `404` si no existe |
| **U**pdate | modificar | `PUT` | `/api/mascotas/1` | `200 OK` + la mascota cambiada |
| **D**elete | borrar | `DELETE` | `/api/mascotas/1` | `204 No Content` (sin cuerpo) |

A cada tipo de dato que la API ofrece (mascotas, productos, usuarios) se le llama **recurso**. La ruta del recurso va en plural (`/api/mascotas`), y para hablar de uno concreto se añade su id (`/api/mascotas/1`).

**Analogía:** la ficha de un paciente en una consulta. Se abre una nueva (C), se consulta (R), se corrige (U) o se archiva (D). Da igual el tipo de ficha: las operaciones son siempre las mismas.

### 2. Scaffold: generar el CRUD entero

Escribir esos 5 handlers para cada recurso es repetitivo. Un **scaffold** (andamio) es un generador que crea **de una vez** todo lo necesario para un recurso:

```bash
cargo loco generate scaffold mascota nombre:string! especie:string! edad:int! --no-auth
```

Los campos se escriben igual que en `generate model` (lección 41). Crea:

| Archivo | Qué es |
|---|---|
| `migration/src/m..._mascotas.rs` | la migración que crea la tabla |
| `src/models/_entities/mascotas.rs` y `src/models/mascotas.rs` | el modelo |
| `src/dtos/mascotas.rs` | los DTOs: lo que entra y sale por la API |
| `src/controllers/mascotas.rs` | el controller con los 5 handlers y sus rutas |
| `tests/...` | tests del modelo y de las peticiones |

Y registra las rutas en `src/app.rs`:

```rust
.add_route(controllers::mascotas::routes())
```

**Opciones:**
- **`--no-auth`**: rutas públicas. **Sin** esta opción, cada handler exige un token de usuario y responde **401** si no lo hay (la autenticación se ve en la lección 44).
- `--without-tz`: no añade las columnas `created_at` y `updated_at`.

**Cuidado con el singular.** El generador aplica reglas del inglés para pasar entre singular y plural. Con `mascota`, el plural `mascotas` sale bien, pero el singular que usó para el tipo fue `Mascotum` (la regla del latín `datum` → `data`). Lo renombré a mano a `Mascota`. Revisa siempre los nombres generados.

### 3. Los DTOs: lo que entra y lo que sale

El scaffold crea tres structs en [`dtos/mascotas.rs`](../tienda/src/dtos/mascotas.rs):

```rust
// lo que SALE en las respuestas
pub struct MascotaDto {
    pub id: i64,
    pub nombre: String,
    pub especie: String,
    pub edad: i64,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

// lo que ENTRA al crear (no lleva id ni fechas: los pone la base de datos)
pub struct CreateMascota {
    pub nombre: String,
    pub especie: String,
    pub edad: i64,
}

// lo que ENTRA al modificar
pub struct UpdateMascota {
    pub nombre: String,
    pub especie: String,
    pub edad: i64,
}
```

Son tres tipos distintos porque **cada dirección tiene campos distintos**: quien crea una mascota no debe poder elegir su `id` ni su `created_at`. Si el JSON que llega tiene un campo de más, serde lo ignora; si le falta uno, la petición se rechaza (sección 7).

### 4. Leer una: `get_one` y el 404

```rust
async fn get_one(State(ctx): State<AppContext>, Path(id): Path<i64>) -> Result<Response> {
    let Some(model) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found("mascota no encontrada"));
    };
    Ok(Json(MascotaDto::from(model)).into_response())
}
```

Paso a paso:
1. `Path(id): Path<i64>` saca el `1` de `/api/mascotas/1` y lo convierte a número (lección 38).
2. `find_by_id(id).one(...)` devuelve `Option<Model>`: `Some` si existe, `None` si no (lección 41).
3. **`let Some(model) = ... else { return ...; };`** es un `let-else`: "si es `Some`, guarda el valor en `model` y sigue; si no, ejecuta el bloque `else`, que **tiene** que salir de la función". Evita un `match` con el caso feliz metido dentro.
4. Convierte el `Model` en `MascotaDto` y lo devuelve como JSON.

`not_found` es una función del propio archivo que construye la respuesta 404 con un cuerpo uniforme, `ApiError`:

```rust
fn not_found(message: &str) -> Response {
    let error = ApiError { code: "not_found".to_string(), message: message.to_string(), details: None };
    (StatusCode::NOT_FOUND, Json(error)).into_response()
}
```

```text
$ curl localhost:5150/api/mascotas/1
{"id":1,"nombre":"Michi","especie":"gato","edad":3,"created_at":"2026-12-11T17:23:40Z","updated_at":"2026-12-11T17:23:40Z"}   [200]

$ curl localhost:5150/api/mascotas/999
{"code":"not_found","message":"mascota no encontrada","details":null}   [404]

$ curl localhost:5150/api/mascotas/abc
Invalid URL: Cannot parse `abc` to a `i64`   [400]
```

El último caso no llega al handler: `Path<i64>` no puede convertir `abc` en número y axum responde 400 directamente.

### 5. Crear, modificar y borrar

**Crear:** el JSON del cuerpo llega como `CreateMascota`; se pasa a un `ActiveModel` y se inserta.

```rust
async fn create(State(ctx): State<AppContext>, Json(params): Json<CreateMascota>) -> Result<Response> {
    let item = ActiveModel {
        nombre: Set(params.nombre),
        especie: Set(params.especie),
        edad: Set(params.edad),
        ..Default::default()
    };
    let item = item.insert(&ctx.db).await?;
    Ok((StatusCode::CREATED, Json(MascotaDto::from(item))).into_response())
}
```

```text
$ curl -X POST localhost:5150/api/mascotas -H 'content-type: application/json' \
       -d '{"nombre":"Rex","especie":"perro","edad":5}'
{"id":2,"nombre":"Rex","especie":"perro","edad":5,"created_at":"2026-12-11T17:23:45Z","updated_at":"2026-12-11T17:23:45Z"}   [201]
```

Devolver una tupla `(StatusCode::CREATED, Json(...))` es la forma de elegir el código de estado (lección 38).

**Modificar:** primero se busca (404 si no existe). Después, `into_active_model()` convierte el `Model` en `ActiveModel`, se cambian los campos con `Set` y se llama a `update`.

```rust
let mut item = model.into_active_model();
item.nombre = Set(params.nombre);
item.especie = Set(params.especie);
item.edad = Set(params.edad);
let item = item.update(&ctx.db).await?;
```

```text
$ curl -X PUT localhost:5150/api/mascotas/1 -H 'content-type: application/json' \
       -d '{"nombre":"Michi","especie":"gato","edad":4}'
{"id":1,"nombre":"Michi","especie":"gato","edad":4,"created_at":"2026-12-11T17:23:40Z","updated_at":"2026-12-11T17:23:45.792654793Z"}   [200]
```

`updated_at` ha cambiado solo, gracias al `before_save` del modelo (lección 41).

**Borrar:** se busca, se borra y se responde **204** sin cuerpo. La segunda vez ya no existe:

```text
$ curl -X DELETE localhost:5150/api/mascotas/1
   [204]
$ curl -X DELETE localhost:5150/api/mascotas/1
{"code":"not_found","message":"mascota no encontrada","details":null}   [404]
```

**`PUT` y `PATCH`.** `PUT` sustituye el recurso entero: hay que enviar **todos** los campos. `PATCH` cambia solo los que envías. El scaffold genera `PUT`; para un `PATCH` harías un DTO con campos `Option<...>` y solo pondrías `Set` en los que lleguen.

### 6. Paginación

Si hay 10.000 mascotas, devolverlas todas en una respuesta sería lento y pesado. La **paginación** divide el resultado en **páginas** de un tamaño fijo, y el cliente pide la que quiere:

```text
$ curl 'localhost:5150/api/mascotas?page=1&page_size=2'
{"items":[{"id":1,"nombre":"Michi",...},{"id":2,"nombre":"Rex",...}],"page":1,"page_size":2,"total_pages":2,"total_items":3}

$ curl 'localhost:5150/api/mascotas?page=2&page_size=2'
{"items":[{"id":3,"nombre":"Nemo",...}],"page":2,"page_size":2,"total_pages":2,"total_items":3}
```

Además de los `items`, la respuesta indica la página actual, el tamaño, **cuántas páginas hay** y **cuántos elementos en total**. Con eso un frontend puede dibujar "página 1 de 2".

- Sin parámetros, la página es la 1 y el tamaño **25**.
- Una página que no existe devuelve `items` vacío, no un error: `?page=5` → `{"items":[],"page":5,"page_size":25,"total_pages":1,"total_items":2}`.

El handler:

```rust
async fn list(
    State(ctx): State<AppContext>,
    Query(pagination): Query<query::PaginationQuery>,
) -> Result<Json<Page<MascotaDto>>> {
    let res = query::paginate(
        &ctx.db,
        Entity::find().order_by_asc(Column::Id),
        None,
        &pagination,
    )
    .await?;
    Ok(Json(Page::from_query(res)))
}
```

- `Query<query::PaginationQuery>` lee `page` y `page_size` de la URL (el `?page=...`).
- `query::paginate` es una función de Loco que, a partir de la consulta, hace **dos** consultas: una que cuenta el total (`COUNT`) y otra que trae solo la página pedida (`LIMIT 2 OFFSET 2`). El tercer argumento, `None`, es un filtro opcional.
- **`order_by_asc(Column::Id)` es necesario**: sin un orden fijo, la base de datos no garantiza el mismo orden en cada consulta y podrías ver un elemento repetido en dos páginas o ninguna vez.
- `Page::from_query` (en [`dtos/common.rs`](../tienda/src/dtos/common.rs)) convierte cada `Model` en `MascotaDto` y copia los datos de paginación.

### 7. Cuando el JSON no es válido

Si el cuerpo no tiene la forma de `CreateMascota`, el extractor `Json` rechaza la petición **antes** de llegar al handler:

```text
# falta un campo
$ curl -X POST localhost:5150/api/mascotas -H 'content-type: application/json' -d '{"nombre":"Sin especie"}'
{"error":"Bad Request"}   [422]

# tipo equivocado: "tres" no es un número
$ curl -X POST ... -d '{"nombre":"X","especie":"gato","edad":"tres"}'
{"error":"Bad Request"}   [422]

# sin la cabecera content-type
$ curl -X POST localhost:5150/api/mascotas -d '{"nombre":"X"}'
{"error":"Bad Request"}   [415]
```

- **422** (*Unprocessable Entity*): el JSON se pudo leer pero no encaja con el struct.
- **415** (*Unsupported Media Type*): no se indicó `content-type: application/json`.

El mensaje es genérico. Por ahora **no hay reglas** (una edad de `-3` o un nombre vacío se aceptarían): eso es la **validación**, en la lección 43.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Probar las 5 rutas con los `curl` de arriba | El ciclo CRUD completo y sus códigos (secciones 1, 4, 5) |
| 🟡 Intermedio | Leer [controllers/mascotas.rs](../tienda/src/controllers/mascotas.rs) y [dtos/mascotas.rs](../tienda/src/dtos/mascotas.rs) | `let-else`, `into_active_model`, DTOs de entrada y salida (secciones 3–5) |
| 🔴 Avanzado | Leer `list` y [dtos/common.rs](../tienda/src/dtos/common.rs); probar `page` y `page_size` | Paginación y el sobre de error `ApiError` (secciones 4 y 6) |

**Del código, lo que no se ha explicado arriba:**
- `#[debug_handler]` encima de cada handler no cambia lo que hace: solo mejora los mensajes de error del compilador si el handler está mal escrito (por ejemplo, un extractor en mal orden).
- `#![allow(clippy::unused_async)]` al principio del archivo silencia un aviso de Clippy (el revisor de estilo de Rust) para funciones `async` que no usan `.await`.
- Los DTOs derivan `TS` (del crate `ts_rs`) con anotaciones `#[ts(type = "number")]`. Sirve para **generar tipos TypeScript** iguales a los DTOs, de modo que un frontend comparta el mismo contrato. Si no tienes frontend en TypeScript, ignóralo.
- `Routes::new().prefix("/api/mascotas").add("/{id}", get(get_one))` construye un `Router` de axum (lección 38); Loco añade el prefijo y lo muestra en `cargo loco routes`.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `nest g resource mascotas` | `cargo loco generate scaffold mascota campos... --no-auth` |
| `@Controller('mascotas')` | `Routes::new().prefix("/api/mascotas")` |
| `@Get(':id') findOne(@Param('id') id)` | `.add("/{id}", get(get_one))` + `Path(id): Path<i64>` |
| `@Body() dto: CreateMascotaDto` | `Json(params): Json<CreateMascota>` |
| `throw new NotFoundException()` | `return Ok(not_found("..."))` |
| `@HttpCode(204)` | `Ok(StatusCode::NO_CONTENT.into_response())` |
| `@UseGuards(JwtAuthGuard)` (por defecto en el scaffold de Loco) | sin `--no-auth`, un extractor `auth::JWT` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `401 Unauthorized` en todas las rutas | El scaffold se generó sin `--no-auth` | Enviar un token (lección 44) o regenerar con `--no-auth` |
| `422 {"error":"Bad Request"}` | Falta un campo o tiene el tipo equivocado | Revisar el JSON contra `CreateMascota` |
| `415` | Falta `-H 'content-type: application/json'` | Añadir la cabecera |
| `404` en todas las rutas del recurso | No se registró `routes()` en `app.rs` | `.add_route(controllers::mascotas::routes())` |
| Tipos con nombres raros (`Mascotum`) | El generador singulariza con reglas del inglés | Renombrar a mano |
| La misma mascota en dos páginas | La consulta paginada no tiene un orden fijo | `order_by_asc(Column::Id)` |

## Cómo funciona por dentro

**El scaffold es una plantilla.** Loco tiene plantillas de cada archivo (con huecos como `{{ snake_plural }}`) y las rellena con el nombre y los campos que le das. El resultado es código normal: puedes modificarlo como quieras, y no se vuelve a generar.

**`let-else` termina la función en el caso malo.** El bloque `else` debe salir (`return`, `break`, `panic!`...): el compilador lo exige, para que después de la línea `model` siempre exista.

**La paginación es `LIMIT`/`OFFSET`.** `page=2&page_size=2` se convierte en `LIMIT 2 OFFSET 2`: "sáltate 2 filas y dame 2". Es sencillo, pero con tablas muy grandes y páginas muy altas la base de datos tiene que recorrer todas las filas saltadas; para esos casos se usa paginación por cursor ("dame las 10 siguientes a la id 500").

## Resumen

- **CRUD** = crear (`POST`), leer (`GET`), modificar (`PUT`) y borrar (`DELETE`) un **recurso**.
- **`cargo loco generate scaffold nombre campos... --no-auth`** crea migración, modelo, DTOs, controller y tests. Sin `--no-auth`, las rutas exigen token.
- Hay un DTO para la **salida** (`MascotaDto`) y otros para la **entrada** (`CreateMascota`, `UpdateMascota`).
- **`let Some(x) = ... else { return 404 };`** es el patrón para "buscar o responder 404".
- Códigos: **201** al crear, **200** al leer y modificar, **204** al borrar, **404** si no existe, **422** si el JSON no encaja.
- **Paginación**: `?page=1&page_size=10`, con `query::paginate` y un orden fijo.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Scaffold](../../glosario/42-scaffold-crud/scaffold.md) · [CRUD](../../glosario/42-scaffold-crud/crud.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 41 · Modelos y migraciones con SeaORM](41-modelos-migraciones.md) · [Índice](../../README.md#hoja-de-ruta) · [43 · Validación de peticiones →](43-validacion.md)
<!-- /nav -->
