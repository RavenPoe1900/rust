# 46 · Testing en Loco

> Código de la lección: [tienda/tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs) · [tienda/tests/requests/prepare_data.rs](../tienda/tests/requests/prepare_data.rs) · [tienda/tests/workers/](../tienda/tests/workers/) · [tienda/tests/tasks/](../tienda/tests/tasks/) · [tienda/tests/models/](../tienda/tests/models/)
> Probar: `cd loco/tienda && cargo test`

<!-- nav -->
[← 45 · Seeds y fixtures](45-seeds-fixtures.md) · [Índice](../../README.md#hoja-de-ruta) · [47 · Workers y colas →](47-workers.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **test de petición** y en qué se diferencia de los tests de la lección 32;
- cómo escribir uno con **`request::<App, _, _>`**: enviar peticiones y comprobar la respuesta;
- qué base de datos y qué configuración usan los tests (**`config/test.yaml`**);
- cómo probar rutas protegidas: **iniciar sesión dentro del test**;
- cómo probar workers, tasks y modelos **sin HTTP** con `boot_test`;
- qué es un **snapshot test** (`insta`) y cómo se actualiza;
- por qué los tests llevan **`#[serial]`**.

Usa lo visto en las lecciones [32](../../samples/32-testing/README.md) (`#[test]`, `assert_eq!`), [37](../../samples/37-async-tokio/README.md) (async) y [45](45-seeds-fixtures.md) (fixtures).

---

## Conceptos desde cero

### 1. Probar la API entera: tests de petición

En la lección 32 probabas **funciones sueltas**: `assert_eq!(sumar(2, 3), 5)`. En una API, lo que importa es cómo responde **a una petición**: si `POST /api/productos` con datos malos devuelve 400, si sin token da 401...

Un **test de petición** (*request test*) arranca **la aplicación completa** (rutas, middlewares, base de datos), le envía una petición HTTP y comprueba la respuesta: código de estado, cuerpo, cabeceras. Es lo mismo que haces a mano con `curl`, pero automático y repetible.

**Analogía:** probar las piezas de un coche por separado (tests unitarios) frente a arrancarlo y dar una vuelta (test de petición). Necesitas los dos tipos.

| | Test unitario (lección 32) | Test de petición |
|---|---|---|
| Prueba | una función | la API desde fuera |
| Necesita | nada | la app arrancada y su base de datos |
| Velocidad | microsegundos | milisegundos |
| Encuentra | errores de lógica | rutas mal registradas, extractores, validación, auth, SQL... |

### 2. El primer test de petición

```rust
use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use tienda::app::App;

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
```

Paso a paso:
- **`#[tokio::test]`**: como `#[test]`, pero para funciones `async` (lección 37).
- **`#[serial]`**: ejecutar este test sin otros a la vez (sección 7).
- **`request::<App, _, _>(|request, ctx| async move { ... })`**: arranca tu `App` con la configuración de test y llama al closure con dos cosas:
  - **`request`**: un cliente para enviar peticiones (`get`, `post`, `put`, `delete`);
  - **`ctx`**: el mismo `AppContext` que reciben tus handlers (base de datos, cache, mailer...), para preparar datos o comprobar efectos.
- `r.status_code()`, `r.text()` y `r.json::<T>()` leen la respuesta.

Fíjate en `"entorno": "test"`: los tests no usan `config/development.yaml`, sino **`config/test.yaml`**.

**Enviar datos y encadenar peticiones** (el CRUD de la lección 42):

```rust
async fn l24_scaffold_crud_mascotas() {
    request::<App, _, _>(|request, _ctx| async move {
        let r = request.post("/api/mascotas")
            .json(&json!({"nombre": "Michi", "especie": "gato", "edad": 3}))
            .await;
        assert_eq!(r.status_code(), 201);
        let id = r.json::<Value>()["id"].as_i64().unwrap();

        assert_eq!(request.get(&format!("/api/mascotas/{id}")).await.json::<Value>()["nombre"], "Michi");
        assert_eq!(request.delete(&format!("/api/mascotas/{id}")).await.status_code(), 204);
        assert_eq!(request.get(&format!("/api/mascotas/{id}")).await.status_code(), 404);
    })
    .await;
}
```

`.json(&json!({...}))` envía un cuerpo JSON (y pone la cabecera `content-type`). El `id` se lee de la respuesta en vez de suponerlo.

**Comprobar el texto de un error** (la validación de la lección 43):

```rust
let r = request.post("/api/productos").json(&json!({"nombre": "x", "precio": -1, "stock": 1})).await;
assert_eq!(r.status_code(), 400);
let cuerpo = r.text();
assert!(cuerpo.contains("el nombre debe tener entre 2 y 60 caracteres"), "{cuerpo}");
```

El `"{cuerpo}"` final es el mensaje que se muestra si el `assert!` falla: así ves qué respondió de verdad.

### 3. Cuando un test falla

Este test espera un 201, pero el nombre `"x"` no pasa la validación:

```rust
let r = request.post("/api/productos").json(&json!({"nombre": "x", "precio": 5, "stock": 1})).await;
assert_eq!(r.status_code(), 201, "cuerpo: {}", r.text());
```

```text
test requests::tmp_l28::falla_a_proposito ... FAILED

---- requests::tmp_l28::falla_a_proposito stdout ----
thread 'requests::tmp_l28::falla_a_proposito' panicked at tests/requests/tmp_l28.rs:11:9:
assertion `left == right` failed: cuerpo: {"errors":{"nombre":[{"code":"length","message":"el nombre debe tener entre 2 y 60 caracteres","params":{"max":60,"min":2,"value":"x"}}]}}
  left: 400
 right: 201
```

- `left` es lo que obtuviste (400) y `right` lo que esperabas (201).
- Gracias a `"cuerpo: {}"` ves **por qué**: el error de validación.
- Después del mensaje sale una traza larga (*stack backtrace*); lo útil está arriba.

### 4. Rutas protegidas: iniciar sesión en el test

Para probar una ruta que pide `auth::JWT` (lección 44), el test tiene que conseguir un token. [`prepare_data.rs`](../tienda/tests/requests/prepare_data.rs) tiene dos funciones de ayuda:

- **`init_user_login(&request, &ctx)`**: registra un usuario `test@loco.com`, verifica su email, inicia sesión y devuelve el usuario y su token;
- **`auth_header(&token)`**: construye la cabecera `Authorization: Bearer <token>`.

```rust
async fn l26_jwt() {
    request::<App, _, _>(|request, ctx| async move {
        assert_eq!(request.get("/api/perfil/claims").await.status_code(), 401);   // sin token

        let usuario = init_user_login(&request, &ctx).await;
        let (k, v) = auth_header(&usuario.token);
        let r = request.get("/api/perfil/yo").add_header(k, v).await;              // con token
        assert_eq!(r.json::<Value>()["email"], "test@loco.com");
    })
    .await;
}
```

**Prueba siempre los dos casos**: que sin token se rechaza y que con token funciona. Un test que solo prueba el caso bueno no detectaría que alguien quitó la protección.

### 5. Sin HTTP: `boot_test` para workers, tasks y modelos

No todo se prueba con peticiones. Para un worker (lección 47), una task (lección 49) o un modelo, basta con **arrancar la app sin servidor** y usar el `AppContext`:

```rust
#[tokio::test]
#[serial]
async fn envia_email_si_hay_stock_bajo() {
    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap();          // fixtures: stocks 12, 2 y 0

    let args = WorkerArgs { umbral: 5, email: "jefe@tienda.com".into() };
    Worker::perform_later(&boot.app_context, args).await.unwrap();

    let entregas = boot.app_context.mailer.as_ref().unwrap().deliveries();
    assert_eq!(entregas.count, 1);
    let correo = &entregas.messages[0];
    assert!(correo.contains("Mouse inal"));                  // stock 2 < 5
    assert!(!correo.contains("Teclado"));                    // stock 12: no aparece
}
```

- **`boot_test::<App>()`** arranca la app con `config/test.yaml` y te da `boot.app_context`.
- **`seed::<App>(...)`** carga los fixtures (lección 45), así el test sabe exactamente qué productos hay.
- `perform_later` normalmente **encola** el trabajo para más tarde, pero en test se ejecuta **en el momento** (sección 6), y el test puede comprobar el resultado justo después.
- `mailer.deliveries()` devuelve los correos "enviados": en test **no se envían**, se guardan para que los compruebes.

### 6. Qué cambia en `config/test.yaml`

| Opción | En test | Por qué |
|---|---|---|
| base de datos | `tienda_test.sqlite` | los tests no tocan tus datos de desarrollo |
| `dangerously_recreate: true` | borra y vuelve a crear todas las tablas (con las migraciones) al arrancar cada test | cada test empieza desde cero |
| `workers.mode: ForegroundBlocking` | los trabajos se ejecutan en el momento | el test puede comprobar su efecto sin esperar |
| `mailer.stub: true` | los correos se guardan, no se envían | se pueden comprobar con `deliveries()` |

### 7. `#[serial]`: de uno en uno

`cargo test` ejecuta los tests **en paralelo** para ir más rápido (lección 32). Pero todos estos tests usan **la misma base de datos** de test: si uno vacía las tablas mientras otro está insertando, los dos fallan de forma aleatoria.

`#[serial]` (del crate `serial_test`) hace que los tests marcados se ejecuten **de uno en uno**. Ponlo en cada test que use la base de datos.

### 8. Snapshot tests

A veces la respuesta es larga y escribir un `assert_eq!` campo por campo es tedioso. Un **snapshot test** (test de instantánea) guarda la respuesta completa en un archivo la primera vez y, en las siguientes, comprueba que **no ha cambiado**. Se hace con el crate **`insta`**:

```rust
let r = request.get("/api/hola").await;
insta::assert_snapshot!(r.text());
```

**La primera vez** no hay instantánea guardada: el test falla y crea un archivo `.snap.new` con lo que obtuvo:

```text
stored new snapshot .../tests/requests/snapshots/r#mod__requests__tmp_l28__snapshot_hola.snap.new
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ Snapshot Summary ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
+new results
────────────┬───────────────────────────────────────────────────────────────────
          1 │+{"entorno":"test","mensaje":"¡Hola desde Loco!","puerto":5150}
────────────┴───────────────────────────────────────────────────────────────────
To update snapshots run `cargo insta review` or set `INSTA_UPDATE=always`
```

Lo revisas y, si es correcto, lo aceptas con `cargo insta review` (herramienta aparte: `cargo install cargo-insta`) o renombrando `.snap.new` a `.snap`. El `.snap` se guarda en el repositorio.

**Cuando la respuesta cambia**, el test falla y muestra la diferencia:

```text
-old snapshot
+new results
────────────┬───────────────────────────────────────────────────────────────────
    1       │-{"entorno":"test","mensaje":"¡Hola desde Loco!","puerto":3000}
          1 │+{"entorno":"test","mensaje":"¡Hola desde Loco!","puerto":5150}
```

Si el cambio es intencionado, aceptas la nueva instantánea; si no, has encontrado un error.

**Datos que cambian en cada ejecución** (tokens, fechas, `pid`) romperían el snapshot. Los tests de `auth.rs` los **sustituyen** antes de compararlos; por eso [`login_with_valid_password@auth_request.snap`](../tienda/tests/requests/snapshots/login_with_valid_password@auth_request.snap) guarda `"token":"TOKEN","pid":"PID"`:

```text
(
    200,
    "{\"token\":\"TOKEN\",\"pid\":\"PID\",\"name\":\"loco\",\"is_verified\":true}",
)
```

### 9. Ejecutar los tests

```bash
cargo test                       # todos
cargo test l25                   # solo los que tienen "l25" en el nombre
cargo test --test mod l26        # solo en tests/ (el binario de tests se llama `mod`)
cargo test -- --nocapture        # ver también los println! de los tests
```

```text
test requests::lecciones::l22_hola ... ok
test requests::lecciones::l24_scaffold_crud_mascotas ... ok
test requests::lecciones::l25_validacion ... ok
test requests::lecciones::l26_jwt ... ok
test requests::lecciones::l27_l34_seed_y_cache ... ok
...
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.76s
```

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Ejecutar `cargo test` y leer `l22_hola`, `l24_...` y `l25_...` en [lecciones.rs](../tienda/tests/requests/lecciones.rs) | Tests de petición (secciones 2 y 9) |
| 🟡 Intermedio | Leer `l26_jwt` y [prepare_data.rs](../tienda/tests/requests/prepare_data.rs); escribir un test para `/api/perfil/claims` | Login dentro del test (sección 4) |
| 🔴 Avanzado | Leer [tests/workers/reporte_stock.rs](../tienda/tests/workers/reporte_stock.rs), [tests/tasks/limpiar_mascotas.rs](../tienda/tests/tasks/limpiar_mascotas.rs) y los snapshots de [auth.rs](../tienda/tests/requests/auth.rs) | `boot_test`, el mailer de prueba y snapshots (secciones 5, 6 y 8) |

**Del código, lo que no se ha explicado arriba:**
- [`tests/mod.rs`](../tienda/tests/mod.rs) declara las carpetas (`mod requests; mod models; ...`): todos los tests de `tests/` se compilan en un único binario llamado `mod`.
- En `auth.rs`, `configure_insta!()` es una macro del propio archivo que ajusta cómo `insta` nombra los archivos `.snap`.
- La task se prueba con `run_task::<App>(ctx, nombre, &vars)`, el mismo camino que `cargo loco task` (lección 49).
- [`tests/models/productos.rs`](../tienda/tests/models/productos.rs) es el test que creó el generador: comprueba que la tabla y la entidad coinciden.

## Si vienes de NestJS

| NestJS (Jest + supertest) | Loco |
|---|---|
| `Test.createTestingModule(...).compile()` + `app.init()` | `request::<App, _, _>(...)` |
| `request(app.getHttpServer()).get('/x')` | `request.get("/x").await` |
| `.send({...})` | `.json(&json!({...}))` |
| `.set('Authorization', 'Bearer ...')` | `.add_header(k, v)` |
| `expect(res.status).toBe(200)` | `assert_eq!(r.status_code(), 200)` |
| `expect(x).toMatchSnapshot()` | `insta::assert_snapshot!(x)` |
| base de datos de test en `.env.test` | `config/test.yaml` |
| `--runInBand` | `#[serial]` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| Tests que fallan "a veces" | Se ejecutan en paralelo sobre la misma base de datos | `#[serial]` en todos los que usan la base de datos |
| Falla un snapshot nuevo | Es la primera vez: no hay `.snap` | Revisar el `.snap.new` y aceptarlo |
| Falla un snapshot por un token o una fecha | Datos distintos en cada ejecución | Sustituirlos antes de comparar, como en `auth.rs` |
| `401` en un test de ruta protegida | No se envió el token | `init_user_login` + `.add_header(auth_header(...))` |
| El test de un worker no ve el resultado | El modo no es `ForegroundBlocking` | Revisar `workers.mode` en `config/test.yaml` |

## Cómo funciona por dentro

**Sin puertos de red.** `request::<App, _, _>` construye el `Router` de axum de tu app y lo envuelve en un servidor de pruebas que le pasa las peticiones **en memoria**. No se abre el puerto 5150: puedes ejecutar los tests con el servidor de desarrollo arrancado.

**Cada test empieza limpio.** Con `dangerously_recreate: true`, al arrancar la app en cada test se borran todas las tablas y se vuelven a crear aplicando las migraciones (por eso las migraciones nunca faltan en los tests). Si solo estuviese `dangerously_truncate: true`, se vaciarían las tablas de `Hooks::truncate`. Por eso cada test prepara sus propios datos (con `seed` o con peticiones) y no depende de lo que hizo otro.

**`insta` compara texto.** `assert_snapshot!` convierte el valor en texto y lo compara con el archivo. Si no coincide, guarda el nuevo como `.snap.new` y falla. `cargo insta review` te enseña cada diferencia y te deja aceptarla o rechazarla.

## Resumen

- Un **test de petición** arranca la app completa y le envía peticiones: `request::<App, _, _>(|request, ctx| async move { ... })`.
- Se usa `#[tokio::test]` (async) y **`#[serial]`** (no en paralelo: comparten base de datos).
- Los tests usan **`config/test.yaml`**: su propia base de datos, trabajos que se ejecutan al momento y correos que se guardan en vez de enviarse.
- Para rutas protegidas: `init_user_login` + `auth_header`. Prueba con y sin token.
- **`boot_test::<App>()`** arranca la app sin HTTP para probar workers, tasks y modelos.
- Un **snapshot test** (`insta::assert_snapshot!`) guarda la salida y avisa si cambia.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Test de petición](../../glosario/46-testing/test-de-peticion.md) · [Snapshot test](../../glosario/46-testing/snapshot-test.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 45 · Seeds y fixtures](45-seeds-fixtures.md) · [Índice](../../README.md#hoja-de-ruta) · [47 · Workers y colas →](47-workers.md)
<!-- /nav -->
