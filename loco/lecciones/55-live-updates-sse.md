# 55 · Actualizaciones en vivo: Turbo Streams sobre SSE

> Código de la lección: `crear` en [tienda/src/controllers/productos.rs](../tienda/src/controllers/productos.rs) · `stream` en [tienda/src/controllers/tienda_web.rs](../tienda/src/controllers/tienda_web.rs) · la vista [tienda/assets/views/tienda/index.html](../tienda/assets/views/tienda/index.html)
> Probar: abre `http://localhost:5150/tienda` en el navegador y, en otra terminal,
> `curl -X POST localhost:5150/api/productos -H 'content-type: application/json' -d '{"nombre":"Altavoz","precio":3500,"stock":7}'`.
> El producto aparece en la página **sin recargar**.

<!-- nav -->
[← 54 · Vistas en el servidor con Tera](54-vistas-tera.md) · [Índice](../../README.md#hoja-de-ruta) · [56 · Autenticación con API key →](56-api-key.md)
<!-- /nav -->

## Qué vas a aprender

- por qué una página normal **no se entera** de los cambios y qué opciones hay;
- qué es **SSE** (*Server-Sent Events*): una respuesta HTTP que no termina;
- qué es **broadcast** (difusión): enviar un mensaje a todos los suscritos;
- qué son los **Turbo Streams**: pequeñas órdenes HTML ("añade esto a la lista") que la página aplica sola;
- cómo encajan en Loco: `Broadcaster`, `TurboStream` y `<turbo-stream-source>`;
- un **fallo de seguridad** real del código de la lección y cómo se arregla;
- la limitación de hacerlo en memoria con varios servidores.

Usa lo visto en las lecciones [54](54-vistas-tera.md) (vistas, escapado y XSS), [36](../../samples/36-concurrencia/README.md) (canales) y [37](../../samples/37-async-tokio/README.md) (async).

---

## Conceptos desde cero

### 1. El problema: la página no se entera

HTTP funciona por **pregunta-respuesta**: el navegador pide, el servidor responde y se acabó. Si después alguien crea un producto, la página `/tienda` que tienes abierta **no lo sabe**: el servidor no puede "llamar" al navegador. Habría que recargar.

Opciones para que la página se actualice:

| Técnica | Cómo | Inconveniente |
|---|---|---|
| **Recargar / preguntar cada X segundos** (*polling*) | el navegador pide `/api/productos` cada 5 s | muchas peticiones inútiles; retraso de hasta 5 s |
| **SSE** (esta lección) | una conexión que queda **abierta** y por la que el servidor envía avisos | solo de servidor a navegador |
| **WebSocket** (lección 59) | una conexión abierta en **los dos sentidos** | más complejo |

Para "avisar de novedades" basta con un sentido: SSE.

### 2. SSE: una respuesta que no termina

**SSE** (*Server-Sent Events*, eventos enviados por el servidor) es una respuesta HTTP normal con una particularidad: **no termina**. El servidor la deja abierta y escribe un mensaje cada vez que hay algo nuevo. Cada mensaje es una línea `data: ...` seguida de una línea en blanco.

**Analogía:** una radio. Sintonizas una emisora (abres la conexión) y te quedas escuchando; la emisora habla cuando tiene algo que decir. Tú no puedes hablarle por la radio.

Conexión real a `/tienda/stream` mientras se crea un producto:

```text
$ curl -N -D - localhost:5150/tienda/stream
HTTP/1.1 200 OK
content-type: text/event-stream          ← "esto es un flujo de eventos"
cache-control: no-cache

data: <turbo-stream action="append" target="lista-productos"><template><li id="producto_7">Altavoz37 · $3500</li></template></turbo-stream>

```

- `-N` le dice a `curl` que muestre los datos según llegan, sin esperar al final (que nunca llega).
- `content-type: text/event-stream` es lo que identifica una respuesta SSE.
- Cada cierto tiempo (15 s) el servidor envía además un comentario vacío para que la conexión no se corte por inactividad (*keep-alive*).

En el navegador, SSE viene incluido (`new EventSource("/tienda/stream")`) y **se reconecta solo** si se corta.

### 3. Broadcast: un mensaje para todos los suscritos

Si hay 50 navegadores con `/tienda` abierta, hay 50 conexiones SSE. Cuando se crea un producto, hay que avisar a las 50. **Broadcast** (difusión) es enviar **un mensaje a todos los que están escuchando** un canal.

Loco trae un **`Broadcaster`**, con canales por nombre. Este ejemplo (ejecutado) simula dos pestañas suscritas a `productos` y una a otro canal:

```rust
use loco_rs::controller::turbo::{Broadcaster, TurboStream};

let b = Broadcaster::new(16);
println!("suscriptores antes: {}", b.subscriber_count("productos"));
let mut pestaña1 = b.subscribe("productos");
let mut pestaña2 = b.subscribe("productos");
let mut otra = b.subscribe("pedidos");
println!("suscriptores después: {}", b.subscriber_count("productos"));

let n = b.broadcast("productos", TurboStream::remove("producto_3"));
println!("mensaje entregado a {n} receptores");
println!("pestaña1 recibe: {}", pestaña1.recv().await.unwrap());
println!("pestaña2 recibe: {}", pestaña2.recv().await.unwrap());
println!("el canal 'pedidos' recibe algo: {}", otra.try_recv().is_ok());

drop(pestaña1);
println!("tras cerrar una pestaña: {}", b.subscriber_count("productos"));
```

```text
suscriptores antes: 0
suscriptores después: 2
mensaje entregado a 2 receptores
pestaña1 recibe: <turbo-stream action="remove" target="producto_3"></turbo-stream>
pestaña2 recibe: <turbo-stream action="remove" target="producto_3"></turbo-stream>
el canal 'pedidos' recibe algo: false
tras cerrar una pestaña: 1
```

- **`subscribe(canal)`** devuelve un **receptor**: cada conexión SSE tiene el suyo.
- **`broadcast(canal, mensaje)`** lo entrega a **todos** los receptores de ese canal (y a ninguno de otros canales) y devuelve a cuántos.
- Cuando un receptor se destruye (`drop`; en la práctica, cuando el navegador cierra la pestaña), deja de contar.
- `Broadcaster::new(16)`: cada receptor guarda hasta 16 mensajes pendientes; si uno va muy lento y se acumulan más, pierde los más viejos.

### 4. Turbo Streams: órdenes HTML que la página aplica sola

Con SSE el navegador recibe mensajes, pero alguien tiene que **actualizar la página** con ellos. Lo normal sería escribir JavaScript. **Turbo** (una librería de JavaScript, de Hotwire) evita escribirlo: entiende unos mensajes en HTML llamados **Turbo Streams**, que son **órdenes** sobre la página:

```html
<turbo-stream action="append" target="lista-productos">
  <template><li id="producto_7">Altavoz · $3500</li></template>
</turbo-stream>
```

"**Añade** (`append`) este `<li>` al final del elemento con `id="lista-productos"`".

Loco los construye con `TurboStream` (salidas reales de `to_html()`):

```rust
TurboStream::append("lista", "<li>nuevo</li>")
TurboStream::replace("producto_3", "<li>Monitor (rebajado)</li>")
TurboStream::remove("producto_3")
```
```html
<turbo-stream action="append" target="lista"><template><li>nuevo</li></template></turbo-stream>
<turbo-stream action="replace" target="producto_3"><template><li>Monitor (rebajado)</li></template></turbo-stream>
<turbo-stream action="remove" target="producto_3"></turbo-stream>
```

| Acción | Qué hace con el elemento `target` |
|---|---|
| `append` / `prepend` | añade el contenido **al final** / **al principio** de su interior |
| `replace` | lo **sustituye** entero |
| `update` | sustituye **su interior** |
| `before` / `after` | inserta el contenido **antes** / **después** de él |
| `remove` | lo **borra** |

Por eso en la vista cada producto tiene un `id` (`producto_3`) y la lista otro (`lista-productos`): son los objetivos de las órdenes.

### 5. Las tres piezas juntas

**1. La página** se suscribe. En [`index.html`](../tienda/assets/views/tienda/index.html):

```html
<script type="module" src="https://cdn.jsdelivr.net/npm/@hotwired/turbo@8/dist/turbo.es2017-esm.js"></script>
...
<turbo-stream-source src="/tienda/stream"></turbo-stream-source>
<ul id="lista-productos"> ... </ul>
```

`<turbo-stream-source>` abre una conexión SSE a esa ruta y aplica automáticamente cada Turbo Stream que llegue.

**2. La ruta SSE**, en [`tienda_web.rs`](../tienda/src/controllers/tienda_web.rs):

```rust
async fn stream(State(ctx): State<AppContext>) -> Result<Response> {
    let b = Broadcaster::from_store(&ctx.shared_store)?;
    Ok(b.sse(STREAM).into_response())
}
```

`b.sse("productos")` suscribe esta conexión al canal y devuelve la respuesta SSE que no termina.

**3. El aviso**, en `crear` de [`productos.rs`](../tienda/src/controllers/productos.rs), justo después de guardar:

```rust
let html = format!("<li id=\"producto_{}\">{} · ${}</li>", nuevo.id, nuevo.nombre, nuevo.precio);
if let Ok(b) = Broadcaster::from_store(&ctx.shared_store) {
    b.broadcast(STREAM, TurboStream::append("lista-productos", html));
}
```

El `Broadcaster` es **uno solo** para toda la aplicación: se crea en `after_context` (`ctx.shared_store.insert(Broadcaster::new(64))`) y se recupera con `Broadcaster::from_store`. **`shared_store`** es un almacén del `AppContext` para guardar objetos compartidos por todos los handlers.

```text
navegador ──GET /tienda/stream──▶ stream(): b.sse("productos")  ┐
   ▲                                                           │ (conexión abierta)
   │ data: <turbo-stream action="append" ...>                  │
   └───────────────────────────────────────────────────────────┘
                                         ▲
curl POST /api/productos ──▶ crear(): b.broadcast("productos", TurboStream::append(...))
```

### 6. ¡Cuidado! El HTML hecho a mano no se escapa

En la lección 54 vimos que Tera **escapa** los datos para evitar XSS. Pero en `crear`, el HTML se construye con **`format!`**, que **no escapa nada**. La primera versión de la tienda tenía este fallo. Prueba real con esa versión, creando un producto con un nombre malicioso:

```text
$ curl -X POST localhost:5150/api/productos -H 'content-type: application/json' \
       -d '{"nombre":"<img src=x onerror=alert(1)>","precio":1,"stock":1}'
[201]

# lo que reciben todas las páginas abiertas:
data: <turbo-stream action="append" target="lista-productos"><template><li id="producto_8"><img src=x onerror=alert(1)> · $1</li></template></turbo-stream>
```

El `<img ... onerror=alert(1)>` llega **como HTML**: el navegador intenta cargar la imagen `x`, falla y **ejecuta** el `onerror`. En todas las pestañas abiertas en ese momento. Es un **XSS** como el de la lección 54, pero esta vez sin la protección de Tera. (El nombre `"<img...>"` además pasa la validación de la lección 43: tiene entre 2 y 60 caracteres.)

**Cómo arreglarlo** (cualquiera de las dos):
- **Renderizar el `<li>` con una vista Tera**, que escapa sola. `TurboStream` tiene un método para eso: `TurboStream::new(Action::Append, "lista-productos").render(&v, "tienda/_producto.html", data!({ "p": nuevo }))`. Para tener `v`, el handler `crear` tendría que pedir también el extractor `ViewEngine(v): ViewEngine<TeraView>` (lección 54).
- **Escapar el texto a mano** antes de meterlo en el `format!` (sustituir `&`, `<`, `>`, `"` y `'` por `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#39;`).

**Lo que hace ahora la tienda** (segunda opción). En `crear` el nombre pasa por una función `escapar_html` antes del `format!`:

```rust
let html = format!("<li id=\"producto_{}\">{} · ${}</li>", nuevo.id, escapar_html(&nuevo.nombre), nuevo.precio);

fn escapar_html(texto: &str) -> String {
    texto
        .replace('&', "&amp;")   // el & primero: si no, se escaparían los & que añaden las demás líneas
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
```

Con el mismo nombre malicioso, lo que se envía ahora es texto inofensivo, que el navegador **muestra** en vez de ejecutar:

```text
<li id="producto_8">&lt;img src=x onerror=alert(1)&gt; · $1</li>
```

La función tiene un test en el mismo archivo (`cargo test escapar_html`).

**Regla general:** nunca construyas HTML pegando datos de usuarios con `format!` sin escaparlos.

### 7. Limitación: solo un proceso

El `Broadcaster` vive **en la memoria del proceso**. Si la aplicación corre en **dos servidores** (o dos procesos), un producto creado en el servidor A solo avisa a los navegadores conectados a A; los de B no se enteran. Loco 1.4 no trae una versión que reparta los mensajes entre procesos; haría falta algo compartido, como Redis *pub/sub*, o PostgreSQL `LISTEN/NOTIFY`.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Abrir `/tienda`, crear un producto con `curl` y verlo aparecer | Las tres piezas funcionando (sección 5) |
| 🟡 Intermedio | Abrir el canal con `curl -N localhost:5150/tienda/stream` y crear un producto en otra terminal | SSE en crudo (sección 2) |
| 🔴 Avanzado | Cambiar el escapado a mano de `crear` por una vista Tera parcial; añadir un `TurboStream::remove` al borrar | Escapado y otras acciones (secciones 4 y 6) |

**Del código, lo que no se ha explicado arriba:**
- `if let Ok(b) = Broadcaster::from_store(...)`: si por algún motivo no hay `Broadcaster` (por ejemplo, en un test que no lo crea), simplemente no se avisa; crear el producto no debe fallar por eso.
- `STREAM` es la constante `"productos"`, compartida por `crear` y `stream` para no escribir el nombre del canal dos veces.
- Turbo se carga desde una CDN (`cdn.jsdelivr.net`); sin conexión a internet, la página se ve pero no se actualiza.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `@Sse('stream')` que devuelve un `Observable<MessageEvent>` | `b.sse(STREAM).into_response()` |
| `Subject` de RxJS para emitir | `Broadcaster::broadcast(canal, mensaje)` |
| actualizar el DOM a mano con JS (`EventSource.onmessage`) | Turbo Streams + `<turbo-stream-source>`, sin JS propio |
| Socket.IO rooms | canales con nombre del `Broadcaster` |
| `@socket.io/redis-adapter` para varios servidores | no incluido en Loco 1.4 |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| La página no se actualiza | Falta el `<script>` de Turbo o el `<turbo-stream-source>` | Revisar la vista |
| No pasa nada y no hay errores | El `target` del Turbo Stream no coincide con ningún `id` de la página | Usar el mismo `id` |
| `curl` a la ruta SSE no muestra nada hasta cortar | `curl` espera al final de la respuesta | `curl -N` |
| Un nombre con `<`, `>` rompe la página o ejecuta código | HTML construido con `format!` sin escapar | Renderizar con Tera o escapar (sección 6) |
| Unos usuarios ven las novedades y otros no | Varios servidores: el `Broadcaster` es por proceso | Un solo proceso, o un sistema compartido (Redis pub/sub) |
| `Error` en `Broadcaster::from_store` | No se insertó en `after_context` | `ctx.shared_store.insert(Broadcaster::new(64))` |

## Cómo funciona por dentro

**Un canal de tokio.** El `Broadcaster` usa `tokio::sync::broadcast` (un canal como los de la lección 36, pero async y con **un emisor y muchos receptores**). Cada mensaje se copia para cada receptor. Cada conexión SSE es una tarea que espera en su receptor y escribe `data: ...` en la respuesta cuando llega algo.

**SSE es HTTP normal.** No hay un protocolo nuevo: la respuesta se envía por trozos (*chunked*) y el navegador los va leyendo. Por eso atraviesa proxies y firewalls igual que cualquier petición.

**Turbo hace el trabajo del navegador.** La librería Turbo escucha los mensajes, encuentra el elemento con el `id` del `target` y aplica la acción con el contenido del `<template>`. Tu código del servidor solo decide **qué HTML** enviar y **dónde** ponerlo.

## Resumen

- HTTP no deja al servidor avisar al navegador; **SSE** lo resuelve con una respuesta que **no termina** (`content-type: text/event-stream`, mensajes `data: ...`).
- **Broadcast**: un mensaje a todos los suscritos a un canal. En Loco, **`Broadcaster`** (`subscribe`, `broadcast`, `sse`), creado en `after_context` y guardado en `shared_store`.
- **Turbo Streams**: órdenes HTML (`append`, `prepend`, `replace`, `update`, `remove`...) sobre un elemento por su `id`; la página las aplica sola con `<turbo-stream-source>`.
- **El HTML construido con `format!` no se escapa**: con datos de usuarios, renderiza con Tera o escapa a mano.
- El `Broadcaster` vive en memoria: con varios servidores, cada uno solo avisa a sus conexiones.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[SSE](../../glosario/55-live-updates-sse/sse.md) · [Turbo Streams](../../glosario/55-live-updates-sse/turbo-streams.md) · [Broadcast](../../glosario/55-live-updates-sse/broadcast.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 54 · Vistas en el servidor con Tera](54-vistas-tera.md) · [Índice](../../README.md#hoja-de-ruta) · [56 · Autenticación con API key →](56-api-key.md)
<!-- /nav -->
