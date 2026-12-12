# 47 · Workers y colas

> Código de la lección: [tienda/src/workers/reporte_stock.rs](../tienda/src/workers/reporte_stock.rs) · [tienda/src/controllers/reportes.rs](../tienda/src/controllers/reportes.rs) · `connect_workers` en [tienda/src/app.rs](../tienda/src/app.rs)
> Probar (con el servidor arrancado):
> `curl -X POST localhost:5150/api/reportes/stock -H 'content-type: application/json' -d '{"umbral":5,"email":"jefe@tienda.com"}'`

<!-- nav -->
[← 46 · Testing en Loco](46-testing.md) · [Índice](../../README.md#hoja-de-ruta) · [48 · Scheduler (tareas programadas) →](48-scheduler.md)
<!-- /nav -->

## Qué vas a aprender

- por qué algunas tareas **no deben hacerse dentro de la petición**;
- qué es un **trabajo** (*job*), un **worker** y una **cola** (*queue*);
- cómo se crea un worker en Loco: `BackgroundWorker`, `WorkerArgs` y `perform`;
- cómo se **encola** un trabajo desde un handler con `perform_later` y por qué se responde **202**;
- los tres **modos** de ejecución (`BackgroundAsync`, `BackgroundQueue`, `ForegroundBlocking`) y cuándo usar cada uno;
- qué pasa cuando un trabajo **falla**: errores, reintentos e idempotencia.

Usa lo visto en las lecciones [37](../../samples/37-async-tokio/README.md) (async, `tokio::spawn`), [34](../../samples/34-json/README.md) (serde) y [25](../../samples/25-traits/README.md) (traits).

---

## Conceptos desde cero

### 1. El problema: tareas lentas dentro de la petición

Imagina que `POST /api/reportes/stock` buscase los productos con poco stock y enviase un email antes de responder. Enviar un email puede tardar segundos (conectar con el servidor de correo, esperar su respuesta) o fallar. Mientras tanto:

- el cliente espera sin saber qué pasa, y puede cansarse y reintentar (y enviarías dos emails);
- si el servidor de correo está caído, el cliente recibe un error aunque su petición fuese correcta;
- esa conexión ocupa recursos del servidor todo ese tiempo.

La solución: **apuntar la tarea para hacerla después** y responder enseguida "recibido, lo hago en un momento".

**Analogía:** en un restaurante, el camarero no se mete en la cocina a preparar tu plato. Apunta la comanda, la deja en la cocina y vuelve a atender. Los cocineros preparan los platos en orden.

| Restaurante | Software |
|---|---|
| la comanda (qué plato, para qué mesa) | el **trabajo** (*job*) y sus argumentos |
| el soporte donde se cuelgan las comandas | la **cola** (*queue*) |
| el cocinero | el **worker** |
| el camarero | el handler, que encola y responde |

### 2. Un worker en Loco

Un worker se genera con:

```bash
cargo loco generate worker reporte_stock
```

Crea [`src/workers/reporte_stock.rs`](../tienda/src/workers/reporte_stock.rs) y un test. Tiene tres partes.

**Los argumentos del trabajo**: los datos que necesita, en un struct.

```rust
#[derive(Deserialize, Debug, Serialize)]
pub struct WorkerArgs {
    pub umbral: i64,
    pub email: String,
}
```

Deben ser `Serialize` y `Deserialize` (lección 34): en algunos modos se guardan como JSON hasta que el worker los recoge (sección 5).

**El worker**: un struct que guarda el `AppContext`, para tener acceso a la base de datos, al mailer...

```rust
pub struct Worker {
    pub ctx: AppContext,
}
```

**El trait `BackgroundWorker`**, con el trabajo en sí:

```rust
#[async_trait]
impl BackgroundWorker<WorkerArgs> for Worker {
    // cómo se construye el worker a partir del contexto
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    // el nombre con que se identifica este tipo de trabajo en la cola
    fn class_name() -> String {
        "ReporteStock".to_string()
    }

    // EL TRABAJO: lo que se ejecuta en segundo plano
    async fn perform(&self, args: WorkerArgs) -> Result<()> {
        let bajos = Entity::find()
            .filter(Column::Stock.lt(args.umbral))
            .all(&self.ctx.db)
            .await?;
        tracing::info!(cantidad = bajos.len(), umbral = args.umbral, "reporte de stock");
        if bajos.is_empty() {
            return Ok(());
        }
        let lista: Vec<String> = bajos.iter()
            .map(|p| format!("{} (stock: {})", p.nombre, p.stock))
            .collect();
        AvisoStock::stock_bajo(&self.ctx, &args.email, &lista).await
    }
}
```

- `BackgroundWorker<WorkerArgs>`: el trait es **genérico** sobre el tipo de argumentos (lección 26). Encolar este worker con otros argumentos no compila.
- `#[async_trait]` permite escribir `async fn` dentro del `impl` de este trait.
- `perform` es código normal: consulta con SeaORM (lección 41) y envía un email (lección 50). Devuelve `Result`: `Ok(())` si salió bien, `Err` si falló.

**Registrar el worker** en `Hooks::connect_workers` de [`app.rs`](../tienda/src/app.rs), para que Loco sepa qué worker atiende cada tipo de trabajo:

```rust
async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
    queue.register(crate::workers::reporte_stock::Worker::build(ctx)).await?;
    queue.register(DownloadWorker::build(ctx)).await?;
    Ok(())
}
```

### 3. Encolar desde un handler: `perform_later` y el 202

[`controllers/reportes.rs`](../tienda/src/controllers/reportes.rs):

```rust
async fn pedir(State(ctx): State<AppContext>, Json(p): Json<PedirReporte>) -> Result<Response> {
    Worker::perform_later(&ctx, WorkerArgs { umbral: p.umbral, email: p.email }).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "estado": "encolado" }))).into_response())
}
```

- **`Worker::perform_later(&ctx, args)`**: "haz este trabajo más tarde". Deja el trabajo encargado y vuelve **enseguida**, sin esperar a que termine.
- **`202 Accepted`**: el código HTTP para "petición aceptada, pero aún no procesada". Es más honesto que un 200: el email todavía no se ha enviado.

Lo que pasa de verdad (la respuesta y el log del servidor):

```text
$ curl -X POST localhost:5150/api/reportes/stock -H 'content-type: application/json' \
       -d '{"umbral":5,"email":"jefe@tienda.com"}'
{"estado":"encolado"}   [202]  en 0.0027 s
```

```text
17:31:55.915935Z DEBUG tower_http::trace::on_response: finished processing request latency=0 ms status=202 ...
17:31:55.917783Z  INFO tienda::workers::reporte_stock: reporte de stock cantidad=3 umbral=5
17:31:55.920957Z ERROR loco_rs::mailer: mailer error err="Error sending email (smtp): 'Connection error: Connection refused (os error 111)'"
17:31:55.921046Z ERROR loco_rs::bgworker: worker failed to perform job err="Error sending email (smtp): 'Connection error: Connection refused (os error 111)'"
```

Fíjate en el orden:
1. La petición **termina** (`status=202`, `latency=0 ms`).
2. **Después**, el worker se ejecuta: encuentra 3 productos con stock menor que 5.
3. El envío del email **falla**: en este equipo no hay un servidor de correo escuchando (`Connection refused`).

El cliente ya recibió su 202 y no se entera del fallo: **el error solo queda en el log**. Esto es lo normal en los trabajos en segundo plano, y por eso hay que vigilar los logs y, en producción, usar reintentos (sección 6). En la lección 50 se configura un servidor de correo de pruebas para que el envío funcione.

### 4. Los tres modos

Dónde y cuándo se ejecuta el trabajo se elige en la configuración, **sin tocar el código**:

```yaml
# config/development.yaml
workers:
  mode: BackgroundAsync
```

| Modo | Qué hace `perform_later` | Si el servidor se reinicia | Úsalo en |
|---|---|---|---|
| **`BackgroundAsync`** | lanza el trabajo con `tokio::spawn` **en el mismo proceso** | los trabajos en curso **se pierden** | desarrollo, tareas que pueden perderse |
| **`BackgroundQueue`** | guarda el trabajo en una **cola persistente** (Redis, PostgreSQL o SQLite); otro proceso lo recoge | los trabajos **siguen en la cola** | producción |
| **`ForegroundBlocking`** | ejecuta `perform` **en el momento** y espera a que termine | — | tests (lección 46) |

Es literalmente esto, en el código de Loco (simplificado):

```rust
match ctx.config.workers.mode {
    WorkerMode::BackgroundQueue    => cola.enqueue(Self::class_name(), args).await?,
    WorkerMode::ForegroundBlocking => Self::build(ctx).perform(args).await?,
    WorkerMode::BackgroundAsync    => {
        tokio::spawn(async move {
            if let Err(err) = Self::build(&ctx).perform(args).await {
                tracing::error!(err = err.to_string(), "worker failed to perform job");
            }
        });
    }
}
```

El `tracing::error!` del último caso es exactamente la línea `worker failed to perform job` que vimos en el log.

### 5. `BackgroundQueue`: la cola de verdad

En producción, los trabajos se guardan en una **cola persistente** y uno o varios procesos **worker** los van sacando y ejecutando:

```text
  servidor (handlers)                cola (Redis / Postgres / SQLite)              proceso worker
  ───────────────────                ───────────────────────────────               ──────────────
  perform_later(args) ──enqueue──▶  { "class": "ReporteStock",       ──dequeue──▶  Worker::perform(args)
                                       "args": {"umbral":5,
                                                "email":"jefe@..."} }
```

- Los argumentos viajan como **JSON**: por eso `WorkerArgs` es `Serialize + Deserialize`, y por eso se pasan **datos** (un número, un email, un id) y no conexiones ni referencias, que no se pueden convertir en texto.
- `class_name()` ("ReporteStock") es lo que permite al proceso worker saber qué worker registrado ejecuta cada trabajo.

Se configura el proveedor de la cola en `workers.queue` y se arrancan los procesos:

```bash
cargo loco start                   # solo el servidor web (encola)
cargo loco start --worker          # solo un proceso worker (procesa la cola)
cargo loco start --server-and-worker   # los dos en el mismo proceso
```

Separarlos permite tener, por ejemplo, 2 servidores web y 5 workers si hay mucho trabajo pendiente.

Con la cola en PostgreSQL o SQLite, `cargo loco jobs` permite gestionar los trabajos: `retry` (reintentar los fallidos), `cancel`, `tidy` (borrar los terminados), `purge`, `dump`...

### 6. Cuando un trabajo falla

Si `perform` devuelve `Err`:
- en `BackgroundAsync`: se escribe en el log y **se pierde**;
- en `BackgroundQueue`: el trabajo se marca como **fallido** en la cola, y se puede reintentar.

Para que se **reintente solo**, el worker puede indicar cuántas veces y cuánto esperar:

```rust
impl BackgroundWorker<WorkerArgs> for Worker {
    fn max_retries() -> u32 { 3 }                                       // por defecto 0
    fn retry_backoff() -> std::time::Duration { Duration::from_secs(5) } // 5 s, 10 s, 20 s...
    // ...
}
```

Cada reintento espera el doble que el anterior, hasta un máximo de una hora. Funciona en modo `BackgroundQueue` con PostgreSQL o SQLite.

**Idempotencia.** Si un trabajo puede ejecutarse **más de una vez** (por un reintento, o porque el proceso murió a mitad), tiene que dar el mismo resultado que si se ejecutase una sola vez. Por ejemplo, "poner el stock a 10" es idempotente; "sumar 10 al stock" no lo es (con un reintento sumaría 20). Diseña los trabajos para que repetirlos no cause daños.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Lanzar el `curl` y mirar el log del servidor | 202 inmediato y el worker ejecutándose después (sección 3) |
| 🟡 Intermedio | Leer [workers/reporte_stock.rs](../tienda/src/workers/reporte_stock.rs) y `connect_workers` en [app.rs](../tienda/src/app.rs) | `WorkerArgs`, `perform` y el registro (sección 2) |
| 🔴 Avanzado | Cambiar `workers.mode` a `ForegroundBlocking`, reiniciar y repetir el `curl`; leer el test [tests/workers/reporte_stock.rs](../tienda/tests/workers/reporte_stock.rs) | La diferencia entre modos (secciones 4 y 5) |

**Del código, lo que no se ha explicado arriba:**
- `DownloadWorker` es otro worker del proyecto, que se registra igual.
- `tracing::info!(cantidad = ..., umbral = ..., "...")` escribe una línea de log con campos con nombre; es lo que aparece como `cantidad=3 umbral=5`.
- `AvisoStock::stock_bajo` es el mailer de la lección 50.
- Con `ForegroundBlocking`, el `curl` tardaría lo que tarde el email y, si falla, el cliente recibiría el error: el trabajo ya no está "en segundo plano".

## Si vienes de NestJS

| NestJS (BullMQ) | Loco |
|---|---|
| `@Processor('reportes')` + `@Process()` | `impl BackgroundWorker<Args> for Worker` + `perform` |
| `queue.add('stock', datos)` | `Worker::perform_later(&ctx, args)` |
| `BullModule.registerQueue(...)` | `queue.register(Worker::build(ctx))` en `connect_workers` |
| Redis obligatorio | Redis, PostgreSQL o SQLite (o sin cola: `BackgroundAsync`) |
| `attempts: 3, backoff: {...}` | `fn max_retries()` + `fn retry_backoff()` |
| un proceso aparte con el worker | `cargo loco start --worker` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| El trabajo no hace nada y no hay errores | El worker no está registrado en `connect_workers` | Añadir `queue.register(...)` |
| `the trait Serialize is not implemented for WorkerArgs` | Falta el derive | `#[derive(Serialize, Deserialize)]` |
| El cliente no ve el error del trabajo | Es lo esperado: el trabajo corre después de responder | Mirar los logs; reintentos en producción |
| Trabajos perdidos al reiniciar | Modo `BackgroundAsync` | `BackgroundQueue` en producción |
| `QueueProviderMissing` | Modo `BackgroundQueue` sin `workers.queue` configurado | Configurar el proveedor de la cola |
| Los trabajos se encolan pero nadie los procesa | No hay ningún proceso worker | `cargo loco start --worker` (o `--server-and-worker`) |
| Emails duplicados tras un reintento | El trabajo no es idempotente | Diseñarlo para que repetirlo sea seguro |

## Cómo funciona por dentro

**`BackgroundAsync` es `tokio::spawn`.** El trabajo se convierte en una tarea más del runtime de tokio (lección 37), en el mismo proceso que el servidor. Es rápido y no necesita nada más, pero vive en memoria: si el proceso termina, la tarea desaparece.

**`BackgroundQueue` separa quién pide y quién hace.** El servidor solo escribe una fila (o una entrada en Redis) con el nombre del trabajo y sus argumentos en JSON. El proceso worker consulta la cola, saca el siguiente trabajo, busca el worker registrado con ese `class_name`, deserializa los argumentos en su `WorkerArgs` y llama a `perform`. Como la cola es persistente, sobrevive a reinicios y permite repartir el trabajo entre varias máquinas.

**El tipo protege la llamada.** `perform_later` es un método del trait `BackgroundWorker<A>`, así que `Worker::perform_later(&ctx, args)` solo compila si `args` es exactamente `WorkerArgs`. No puedes encolar un trabajo con los datos equivocados.

## Resumen

- Las tareas lentas o que pueden fallar (emails, informes, llamadas a otras APIs) se hacen **en segundo plano**: el handler las encola y responde **202** enseguida.
- Un **job** es un trabajo con sus argumentos; una **cola** guarda los pendientes; un **worker** los ejecuta.
- En Loco: `WorkerArgs` (Serialize + Deserialize) + `impl BackgroundWorker<WorkerArgs>` con **`perform`** + registro en **`connect_workers`**.
- Se encola con **`Worker::perform_later(&ctx, args)`**.
- Modos en `workers.mode`: **`BackgroundAsync`** (desarrollo), **`BackgroundQueue`** (producción, con `cargo loco start --worker`), **`ForegroundBlocking`** (tests).
- Un fallo en segundo plano **no llega al cliente**: queda en el log. Usa reintentos y diseña trabajos **idempotentes**.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Worker](../../glosario/47-workers/worker.md) · [Job (trabajo)](../../glosario/47-workers/job-trabajo.md) · [Cola (queue)](../../glosario/47-workers/cola-queue.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 46 · Testing en Loco](46-testing.md) · [Índice](../../README.md#hoja-de-ruta) · [48 · Scheduler (tareas programadas) →](48-scheduler.md)
<!-- /nav -->
