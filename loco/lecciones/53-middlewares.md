# 53 · Middlewares

> Código de la lección: `server.middlewares` en [tienda/config/development.yaml](../tienda/config/development.yaml)
> Probar (con el servidor arrancado): `cargo loco middleware --config` y `curl -sI localhost:5150/api/hola`

<!-- nav -->
[← 52 · Caché](52-cache.md) · [Índice](../../README.md#hoja-de-ruta) · [54 · Vistas en el servidor con Tera →](54-vistas-tera.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **middleware** y por qué se dice que forman una "cebolla";
- qué middlewares trae Loco y cómo se **activan desde YAML**, sin código;
- **CORS**: qué es, por qué el navegador bloquea peticiones a otro dominio y cómo se permite;
- **cabeceras de seguridad** (`secure_headers`) y qué protege cada una;
- **timeout** y **límite de tamaño**: protegerse de peticiones lentas o enormes;
- el **request id** para seguir una petición en los logs;
- cómo escribir **un middleware propio** con `axum::middleware::from_fn`.

Usa lo visto en las lecciones [38](../../samples/38-api-axum/README.md) (handlers, cabeceras, códigos de estado) y [40](40-primer-proyecto.md) (configuración por entorno).

---

## Conceptos desde cero

### 1. ¿Qué es un middleware?

Hay cosas que tienen que pasar en **todas** (o casi todas) las peticiones, sea cual sea la ruta: anotarlas en el log, añadir cabeceras de seguridad, cortar las que tardan demasiado, rechazar las demasiado grandes. Repetir ese código en cada handler sería un desastre.

Un **middleware** es código que se ejecuta **alrededor** de los handlers: ve la petición **antes** de que llegue al handler y la respuesta **después** de que salga. Puede:
- **dejarla pasar** (y quizá anotar algo, o añadir una cabecera a la respuesta);
- **modificarla**;
- **cortarla** y responder él mismo (por ejemplo, 413 si es demasiado grande), sin que el handler llegue a ejecutarse.

**Analogía:** el control de un aeropuerto. Antes de llegar a la puerta de embarque (el handler) pasas por facturación, seguridad y control de pasaportes (middlewares). Cualquiera puede pararte. A la vuelta, pasas por aduanas en orden inverso.

Por eso se habla de una **cebolla**: cada middleware es una capa que envuelve a las de dentro.

```text
petición ──▶ [ logger ─▶ [ cors ─▶ [ timeout ─▶ [ handler ] ] ] ]
respuesta ◀── [ logger ◀─ [ cors ◀─ [ timeout ◀─ [         ] ] ] ]
```

### 2. Los middlewares de Loco: se activan en YAML

Loco trae una colección de middlewares ya hechos. Se activan y configuran en `server.middlewares` de la configuración, **sin escribir código**. `cargo loco middleware --config` muestra cuáles hay y su estado (salida real):

```text
limit_payload          {"body_limit":"2000000"}
cors                   {"allow_credentials":false,"allow_headers":["*"],"allow_methods":["*"],"allow_origins":["http://localhost:3000"],"enable":true,...}
catch_panic            {"enable":true}
etag                   {"enable":true}
timeout_request        {"enable":true,"timeout":5000}
static                 {"enable":true,"fallback":"assets/static/404.html","folder":{"path":"assets/static","uri":"/static"},...}
secure_headers         {"enable":true,"overrides":null,"preset":"github"}
forgery_protection     {"cookie":"loco_csrf","enable":true,...}
logger                 {"config":{"enable":true},"environment":"development"}
request_id             {"enable":true}
fallback               {"code":404,"enable":true,"file":null,"not_found":null}
powered_by             {"ident":"loco.rs"}
remote_ip              (disabled)
compression            (disabled)
spa                    (disabled)
respond_to             (disabled)
```

| Middleware | Qué hace |
|---|---|
| `logger` | escribe una línea de log por cada petición (método, ruta, estado, tiempo) |
| `request_id` | da a cada petición un identificador único (sección 6) |
| `catch_panic` | si un handler hace `panic!`, responde 500 en vez de cortar la conexión |
| `limit_payload` | rechaza cuerpos más grandes que el límite (2 MB por defecto) (sección 5) |
| `timeout_request` | corta las peticiones que tardan demasiado (sección 5) |
| `cors` | permite que páginas de otros dominios llamen a la API (sección 3) |
| `secure_headers` | añade cabeceras de seguridad a las respuestas (sección 4) |
| `static` | sirve archivos de una carpeta (`assets/static` en `/static`) |
| `fallback` | qué responder cuando ninguna ruta coincide (404) |
| `etag` | si la respuesta lleva una "huella" (`ETag`) y el navegador ya la tiene, responde 304 sin cuerpo |
| `powered_by` | añade `x-powered-by: loco.rs` |
| `forgery_protection` | protección CSRF para formularios con cookies |
| `compression` | comprime las respuestas (gzip...) — desactivado aquí |

Este proyecto tiene en [`config/development.yaml`](../tienda/config/development.yaml):

```yaml
server:
  middlewares:
    cors:                 # permitir que un frontend en otro dominio llame a la API
      enable: true
      allow_origins: ["http://localhost:3000"]
    timeout_request:      # cortar peticiones que tarden más de 5 s
      enable: true
      timeout: 5000
    secure_headers:       # cabeceras de seguridad
      enable: true
      preset: github
```

Como es configuración, cada entorno (desarrollo, test, producción) puede tener la suya, y **cambiarla no necesita recompilar**.

### 3. CORS: peticiones desde otro dominio

Un **origen** es la combinación protocolo + dominio + puerto: `http://localhost:3000` y `http://localhost:5150` son **orígenes distintos** (cambia el puerto).

Por seguridad, el **navegador** no deja que el JavaScript de una página lea respuestas de **otro origen** salvo que ese otro servidor lo permita expresamente. Sin esa regla, cualquier web que visitases podría hacer peticiones a tu banco con tus cookies y leer la respuesta.

**CORS** (*Cross-Origin Resource Sharing*) es el mecanismo con el que **el servidor dice qué orígenes pueden leerle**. Si tu frontend (React en `localhost:3000`) llama a tu API (Loco en `localhost:5150`), la API tiene que permitirlo.

Para peticiones "no simples" (por ejemplo, un `POST` con JSON), el navegador pregunta antes con una petición **`OPTIONS`** (*preflight*, "comprobación previa"). Respuestas reales de este servidor:

```text
# desde el origen permitido
$ curl -X OPTIONS localhost:5150/api/hola -H 'Origin: http://localhost:3000' -H 'Access-Control-Request-Method: POST' -D -
HTTP/1.1 200 OK
access-control-allow-methods: *
access-control-allow-headers: *
access-control-allow-origin: http://localhost:3000      ← "sí, puedes"

# desde otro origen
$ curl -X OPTIONS localhost:5150/api/hola -H 'Origin: http://malo.com' -H 'Access-Control-Request-Method: POST' -D -
HTTP/1.1 200 OK
access-control-allow-methods: *
access-control-allow-headers: *
                                                         ← falta access-control-allow-origin: el navegador bloquea
```

**CORS solo lo aplica el navegador.** `curl`, Postman u otro servidor no hacen caso: CORS **no** es una protección de tu API contra cualquiera, sino una protección de los usuarios del navegador. Para proteger la API está la autenticación (lección 44).

Si no configuras `cors`, el navegador bloqueará tu frontend y verás en la consola: *"has been blocked by CORS policy: No 'Access-Control-Allow-Origin' header is present"*.

### 4. Cabeceras de seguridad

`secure_headers` añade cabeceras que le piden al navegador que active protecciones. Las reales de `curl -sI localhost:5150/api/hola`:

```text
content-security-policy: default-src 'self' https:; font-src 'self' https: data:; img-src 'self' https: data:; object-src 'none'; script-src https:; style-src 'self' https: 'unsafe-inline'
strict-transport-security: max-age=631138519
x-content-type-options: nosniff
x-download-options: noopen
x-frame-options: sameorigin
x-permitted-cross-domain-policies: none
x-xss-protection: 0
```

| Cabecera | Le dice al navegador | Protege contra |
|---|---|---|
| `content-security-policy` | de dónde puede cargar scripts, estilos, imágenes | inyección de scripts (XSS) |
| `strict-transport-security` | usa siempre HTTPS con este sitio (durante ~20 años) | que alguien intercepte la conexión forzando HTTP |
| `x-content-type-options: nosniff` | no adivines el tipo del archivo; usa el `content-type` | que un "texto" se ejecute como script |
| `x-frame-options: sameorigin` | solo mi propio sitio puede meterme en un `<iframe>` | *clickjacking*: una web que te muestra mi página invisible encima de un botón suyo |
| `x-xss-protection: 0` | desactiva un filtro antiguo de los navegadores | ese filtro causaba más problemas que soluciones |

`preset: github` es un conjunto de valores ya elegidos (los que usa GitHub). **Hace falta `enable: true`**: con solo `preset:` no se activa.

### 5. Timeout y límite de tamaño

**Timeout.** Si un handler tarda demasiado (una consulta lenta, un servicio externo que no responde), la conexión queda ocupada y el cliente esperando. `timeout_request` corta la petición pasado el tiempo y responde **`408 Request Timeout`**:

```yaml
timeout_request:
  enable: true
  timeout: 5000      # milisegundos
```

**Límite de tamaño.** Sin límite, alguien podría enviar un cuerpo de varios GB y agotar la memoria del servidor. `limit_payload` (2 MB por defecto) lo corta con **`413`**. Prueba real, enviando 3 MB al endpoint de archivos de la lección 51:

```text
$ head -c 3000000 /dev/zero | curl -X POST localhost:5150/api/archivos/grande.bin --data-binary @-
Failed to buffer the request body: length limit exceeded   [413]
```

El handler ni se ejecutó. Si necesitas subir archivos más grandes, sube el límite (`limit_payload: body_limit: 10mb`).

### 6. Request id: seguir una petición

`request_id` asigna a cada petición un identificador único y lo devuelve en la cabecera `x-request-id`. Ese mismo id aparece en **todas** las líneas de log de esa petición, así que si un usuario te dice "me dio error", con su id encuentras exactamente qué pasó:

```text
$ curl -sI localhost:5150/api/hola | grep request-id
x-request-id: 00c05edf-84b6-4fa3-8f6d-adfe23e7dfcd
```

Si la petición ya trae uno (por ejemplo, de otro servicio que te llama), lo conserva:

```text
$ curl -sI localhost:5150/api/hola -H 'x-request-id: mi-id-123' | grep request-id
x-request-id: mi-id-123
```

### 7. Un middleware propio

Cuando necesitas algo que Loco no trae, axum permite escribir un middleware como una función `async` que recibe la petición y `next` (el resto de la cebolla):

```rust
use axum::{extract::Request, http::StatusCode, middleware::{self, Next}, response::Response, routing::get, Router};
use std::time::Instant;

// Mide cuánto tarda cada petición
async fn cronometro(req: Request, next: Next) -> Response {
    let inicio = Instant::now();
    let ruta = req.uri().path().to_string();
    let resp = next.run(req).await;                 // ← aquí se ejecuta todo lo de dentro
    println!("{ruta} → {} en {:?}", resp.status(), inicio.elapsed());
    resp
}

// Corta la petición si falta una cabecera
async fn exige_clave(req: Request, next: Next) -> Result<Response, StatusCode> {
    if req.headers().get("x-clave").map(|v| v == "secreta") != Some(true) {
        println!("  rechazada: sin x-clave");
        return Err(StatusCode::UNAUTHORIZED);       // no llama a next: el handler no corre
    }
    Ok(next.run(req).await)
}

let app = Router::new()
    .route("/hola", get(|| async { println!("  handler ejecutado"); "hola" }))
    .layer(middleware::from_fn(exige_clave))
    .layer(middleware::from_fn(cronometro));
```

Con una petición con la cabecera y otra sin ella (salida real):

```text
-- con clave
  handler ejecutado
/hola → 200 OK en 89.141µs
-- sin clave
  rechazada: sin x-clave
/hola → 401 Unauthorized en 62.054µs
```

- Lo que va **antes** de `next.run(req).await` ocurre a la ida; lo que va **después**, a la vuelta.
- **El último `.layer` es la capa más externa.** `cronometro` envuelve a `exige_clave`: por eso mide también las peticiones rechazadas.
- En Loco, una capa así se añade al `Router` en el hook `after_routes` de `app.rs`, o a las rutas de un controller.

Para autenticación no hace falta un middleware: en Loco se usa un **extractor** (`auth::JWT`, lección 44), que es más explícito (el handler lo pide) y no se puede olvidar.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | `cargo loco middleware --config` y `curl -sI localhost:5150/api/hola` | La lista de middlewares y las cabeceras que añaden (secciones 2 y 4) |
| 🟡 Intermedio | Repetir el *preflight* de la sección 3 con tu origen; cambiar `allow_origins` y reiniciar | CORS (sección 3) |
| 🔴 Avanzado | Copiar el `cronometro` de la sección 7 y añadirlo en `after_routes` de [app.rs](../tienda/src/app.rs) | Middlewares propios (sección 7) |

**Del código, lo que no se ha explicado arriba:**
- `static` sirve los archivos de `assets/static/` bajo `/static/...` (por ejemplo `/static/image.png`); `fallback: assets/static/404.html` es la página que se muestra para rutas inexistentes. Por eso `curl localhost:5150/api/nada` devuelve una página HTML con estado 404.
- `forgery_protection` protege formularios HTML que usan cookies contra CSRF (que otra web envíe un formulario a tu sitio en tu nombre). Las peticiones con token `Bearer` no usan cookies y no se ven afectadas.
- El middleware `etag` no calcula la huella del JSON de la API: solo actúa si la respuesta ya trae una cabecera `ETag`.

## Si vienes de NestJS

| NestJS / Express | Loco |
|---|---|
| `app.use(middleware)` | `server.middlewares` en YAML, o `.layer(...)` |
| `app.enableCors({ origin })` | `cors: { enable: true, allow_origins: [...] }` |
| `helmet()` | `secure_headers: { enable: true, preset: github }` |
| `express.json({ limit: '2mb' })` | `limit_payload: { body_limit: 2mb }` |
| `TimeoutInterceptor` | `timeout_request: { enable: true, timeout: 5000 }` |
| `express.static('public')` | `static: { folder: { uri, path } }` |
| `(req, res, next) => {...}` | `async fn m(req: Request, next: Next) -> Response` + `middleware::from_fn` |
| `NestMiddleware` / interceptores | capas `tower` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `blocked by CORS policy` en la consola del navegador | El origen del frontend no está en `allow_origins` | Añadirlo (protocolo + dominio + puerto exactos) |
| CORS funciona con `curl` pero no en el navegador | `curl` ignora CORS; el navegador no | Probar el *preflight* con `-X OPTIONS -H 'Origin: ...'` |
| Las cabeceras de seguridad no aparecen | `secure_headers` sin `enable: true` | Añadir `enable: true` |
| `413` al subir un archivo | Supera `limit_payload` (2 MB) | Subir `body_limit` |
| `408` en peticiones lentas | Superan `timeout_request` | Optimizar, mover el trabajo a un worker (lección 47) o subir el límite |
| Un middleware propio no se ejecuta en el orden esperado | El último `.layer` es el más externo | Cambiar el orden de los `.layer` |
| Rutas inexistentes devuelven HTML | `fallback` sirve `404.html` | Cambiar `fallback` si la API debe responder JSON |

## Cómo funciona por dentro

**Capas de `tower`.** axum se construye sobre `tower`, una librería en la que todo es un **servicio**: algo que recibe una petición y devuelve (en el futuro) una respuesta. Un middleware es una **capa** (`Layer`): una función que toma un servicio y devuelve otro que lo envuelve. `.layer(x)` sobre un `Router` lo envuelve en una capa más.

**Loco construye la pila al arrancar.** Lee `server.middlewares`, crea la capa de cada middleware activado y las aplica al `Router` en un orden fijo (por ejemplo, el logger y el request id por fuera, para que vean todas las peticiones). Como se decide al arrancar, cambiar el YAML solo necesita reiniciar.

**El navegador hace cumplir CORS.** El servidor solo **declara** qué permite con las cabeceras `access-control-allow-*`. Es el navegador el que, al no encontrar el permiso, bloquea la respuesta para el JavaScript de la página. Por eso un error de CORS se ve en la consola del navegador, no en los logs del servidor.

## Resumen

- Un **middleware** se ejecuta **alrededor** de los handlers: puede dejar pasar, modificar o cortar. Forman una **cebolla**.
- Loco trae muchos ya hechos y se activan en **`server.middlewares`** del YAML: `cargo loco middleware --config` los lista.
- **CORS**: el servidor declara qué **orígenes** pueden leerle; el navegador lo hace cumplir. Configura `allow_origins` con la dirección de tu frontend.
- **`secure_headers`** añade cabeceras que activan protecciones del navegador (necesita `enable: true`).
- **`timeout_request`** (408) y **`limit_payload`** (413) protegen de peticiones lentas o enormes.
- **`request_id`** permite seguir una petición en los logs.
- Middleware propio: `async fn(req, next)` + **`axum::middleware::from_fn`**. El último `.layer` es el más externo.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[CORS](../../glosario/53-middlewares/cors.md) · [Cabeceras de seguridad](../../glosario/53-middlewares/cabeceras-de-seguridad.md) · [Timeout](../../glosario/53-middlewares/timeout.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 52 · Caché](52-cache.md) · [Índice](../../README.md#hoja-de-ruta) · [54 · Vistas en el servidor con Tera →](54-vistas-tera.md)
<!-- /nav -->
