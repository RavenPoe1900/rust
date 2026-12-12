# 61 · Proyecto final

> Punto de partida: el proyecto [loco/tienda](../tienda/). Antes de empezar: `cd loco/tienda && cargo test` debe pasar entero.

<!-- nav -->
[← 60 · OpenAPI con utoipa](60-openapi.md) · [Índice](../../README.md#hoja-de-ruta)
<!-- /nav -->

## Qué vas a hacer

Convertir la tienda de ejemplo en una tienda con **categorías**, **pedidos** y **avisos**, usando lo aprendido en las lecciones 38–60. Está dividido en tres niveles. Cada tarea indica:

- **Qué**: lo que tiene que funcionar al terminar.
- **Lecciones**: dónde está lo que necesitas.
- **Pistas**: los comandos y piezas de código que vas a usar.
- **Cómo comprobarlo**: un `curl` o un test que demuestre que funciona.

Trabaja en este orden y ejecuta `cargo test` después de cada tarea: si algo se rompe, sabrás qué fue.

---

## 🟢 Nivel básico: categorías

### Tarea 1 · Crear las categorías

**Qué:** un recurso `categorias` con CRUD completo (`/api/categorias`).

**Lecciones:** [42 · scaffold](42-scaffold-crud.md), [41 · modelos y migraciones](41-modelos-migraciones.md).

**Pistas:**

```bash
cargo loco generate scaffold categoria nombre:string! --no-auth
```

Revisa los nombres generados (el generador pluraliza y singulariza en inglés, lección 42) y que las rutas estén registradas en `app.rs`.

**Cómo comprobarlo:**

```bash
curl -X POST localhost:5150/api/categorias -H 'content-type: application/json' -d '{"nombre":"Periféricos"}'
# → 201 con {"id":1,"nombre":"Periféricos",...}
curl localhost:5150/api/categorias
```

### Tarea 2 · Cada producto pertenece a una categoría

**Qué:** la tabla `productos` tiene una columna `categoria_id` que apunta a `categorias`.

**Lecciones:** [41](41-modelos-migraciones.md).

**Pistas:** una **migración nueva** (nunca edites una migración ya aplicada):

```bash
cargo loco generate migration AddCategoriaRefToProductos categoria:references
cargo loco db migrate
cargo loco db entities        # regenera _entities/ con la columna nueva
```

`references` crea una **clave foránea**: la base de datos no dejará poner un `categoria_id` que no exista. Piensa qué pasa con los productos que ya hay: si la columna es obligatoria, ¿qué valor tendrán? (Opciones: que sea opcional, `categoria_id: Option<i64>`, o crear antes una categoría "General" y asignarla.)

Añade `categoria_id` a `ProductoDto` y a `CrearProducto`.

**Cómo comprobarlo:** crear un producto con `"categoria_id": 1` funciona; con `"categoria_id": 999` la base de datos lo rechaza (`FOREIGN KEY constraint failed`). Decide qué código HTTP debe responder en ese caso (¿400? ¿422?) y haz que lo responda.

### Tarea 3 · Filtrar por categoría

**Qué:** `GET /api/productos?categoria=1` devuelve solo los productos de esa categoría; sin el parámetro, todos.

**Lecciones:** [38 · extractores](../../samples/38-api-axum/README.md) (`Query`), [41](41-modelos-migraciones.md) (`filter`), [52 · caché](52-cache.md).

**Pistas:**

```rust
#[derive(Deserialize)]
struct Filtro { categoria: Option<i64> }

async fn listar(State(ctx): State<AppContext>, Query(f): Query<Filtro>) -> Result<Response> {
    let mut consulta = Entity::find().order_by_asc(Column::Nombre);
    if let Some(c) = f.categoria {
        consulta = consulta.filter(Column::CategoriaId.eq(c));
    }
    // ...
}
```

**Cuidado con la caché:** `listar` guarda el resultado con la clave `productos:listado`. Si el filtro no cambia la clave, la segunda petición devolverá el listado de la primera, sea cual sea la categoría. Usa una clave por filtro (`format!("productos:listado:{c}")`) y piensa cómo invalidarlas todas al crear un producto.

**Cómo comprobarlo:** dos categorías con productos distintos; `?categoria=1` y `?categoria=2` devuelven listas distintas, también la segunda vez (con la caché ya llena).

### Tarea 4 · Fixtures y tests

**Qué:** datos de ejemplo de categorías y tests de las tareas 1–3.

**Lecciones:** [45 · fixtures](45-seeds-fixtures.md), [46 · testing](46-testing.md).

**Pistas:** `src/fixtures/categorias.yaml` con todas las columnas; registrarlo en `Hooks::seed` **antes** de los productos (los productos apuntan a categorías); añadir `categoria_id` a `productos.yaml`; añadir `categorias` a `Hooks::truncate`.

**Cómo comprobarlo:** un test con `seed::<App>(&ctx)` que pide `/api/productos?categoria=1` y comprueba cuántos devuelve. `cargo test` en verde.

---

## 🟡 Nivel intermedio: pedidos

### Tarea 5 · Modelos de pedido

**Qué:** dos tablas: `pedidos` (quién y cuándo) y `pedido_items` (qué productos y cuántos).

**Lecciones:** [41](41-modelos-migraciones.md), [44 · usuarios](44-auth-jwt.md).

**Pistas:**

```bash
cargo loco generate model pedido user:references estado:string!
cargo loco generate model pedido_item pedido:references producto:references cantidad:int! precio_unitario:int!
```

¿Por qué guardar `precio_unitario` en el item, si el producto ya tiene precio? Porque el precio del producto puede cambiar mañana, y el pedido debe recordar **cuánto costó en su momento**.

### Tarea 6 · Crear un pedido (protegido)

**Qué:** `POST /api/pedidos` con `{"items": [{"producto_id": 1, "cantidad": 2}, ...]}`. Solo para usuarios con sesión iniciada; el pedido queda a nombre de ese usuario.

**Lecciones:** [44 · JWT](44-auth-jwt.md), [43 · validación](43-validacion.md).

**Pistas:**
- El handler pide `auth: auth::JWTWithUser<users::Model>`; el dueño del pedido es `auth.user.id`. **Nunca** aceptes el `user_id` en el cuerpo: cualquiera podría crear pedidos a nombre de otro.
- El DTO, con validación: `#[validate(length(min = 1))] items: Vec<ItemPedido>` (al menos un item), y en cada item `#[validate(range(min = 1, max = 100))] cantidad`. Para validar los elementos de la lista, `#[validate(nested)]`.
- Extractor `JsonValidateWithMessage<CrearPedido>`.

**Cómo comprobarlo:** sin token → 401; con `items: []` → 400 con el mensaje; con datos correctos → 201.

### Tarea 7 · Descontar stock en una transacción

**Qué:** al crear el pedido, se descuenta el stock de cada producto. Si **algún** producto no tiene stock suficiente, el pedido **no** se crea y **no** se descuenta **nada**.

**Lecciones:** [39 · transacciones](../../samples/39-db-sqlx/README.md), [41](41-modelos-migraciones.md).

**Pistas:** todo dentro de una transacción de SeaORM:

```rust
use sea_orm::TransactionTrait;

let txn = ctx.db.begin().await?;
// 1. crear el pedido con &txn en vez de &ctx.db
// 2. por cada item: leer el producto, comprobar stock, guardar el item, restar stock
//    si no hay stock: return Err(...)  ← la transacción se deshace sola al soltarse sin commit
txn.commit().await?;
```

Si haces `return` con un error antes del `commit`, la transacción se **deshace** (*rollback*) automáticamente.

**Cómo comprobarlo:** un pedido con dos productos, uno de ellos con stock insuficiente → error, y el stock del **otro** producto **no ha cambiado**. Escríbelo como test: es exactamente el caso que más se rompe.

---

## 🔴 Nivel avanzado: la tienda completa

### Tarea 8 · Email de confirmación en segundo plano

**Lecciones:** [47 · workers](47-workers.md), [50 · mailers](50-mailers.md).

**Pistas:** un mailer `ConfirmacionPedido` con sus plantillas (lista de items con `{% for %}` y el total) y un worker que lo envía; el handler hace `perform_later` **después** del `commit` (si encolas antes y la transacción falla, enviarías la confirmación de un pedido que no existe).

**Cómo comprobarlo:** en un test (modo `ForegroundBlocking`), `ctx.mailer.deliveries().count == 1` tras crear un pedido. En desarrollo, con mailpit.

### Tarea 9 · Stock en vivo

**Lecciones:** [55 · Turbo Streams](55-live-updates-sse.md), [54 · vistas](54-vistas-tera.md).

**Pistas:** tras el `commit`, por cada producto afectado, `TurboStream::replace(format!("producto_{id}"), html)` con el `<li>` actualizado. **Renderiza el `<li>` con una vista Tera** para que el nombre se escape (la lección 55 explica por qué `format!` es peligroso aquí).

**Cómo comprobarlo:** con `/tienda` abierta, crear un pedido y ver cómo cambia el "(quedan N)" sin recargar.

### Tarea 10 · Imagen del producto

**Lecciones:** [51 · storage](51-storage.md), [53 · middlewares](53-middlewares.md).

**Pistas:** cambiar el driver a `storage::drivers::local::new()`; `POST /api/productos/{id}/imagen` guarda los bytes con un nombre **generado por ti** (`productos/{id}.png`), no el que envía el cliente; guardar la ruta en una columna nueva. Revisa `limit_payload` si las imágenes superan 2 MB.

### Tarea 11 · Documentar y programar

**Lecciones:** [60 · OpenAPI](60-openapi.md), [48 · scheduler](48-scheduler.md), [49 · tasks](49-tasks.md).

**Pistas:**
- `#[utoipa::path]` y `ToSchema` en todo lo nuevo; añadirlo a `ApiDoc`. Amplía el test `l42_openapi` para que compruebe `/api/pedidos`.
- Una task `reporte_ventas` (pedidos y total del día, con `dry:si` que solo imprime) y un trabajo en `scheduler.yaml` que la ejecute cada día a las 23:00 **en tu hora local** (recuerda: cron en UTC, 7 campos).

### Tarea 12 · Desplegar

**Lecciones:** [58 · deploy](58-deploy.md).

**Pistas:** construir la imagen, arrancarla con `LOCO_ENV=production`, `DATABASE_URL`, una `JWT_SECRET` nueva y `HOST`, y **`start`** al final del `docker run`. Repasar la lista de comprobación de la lección 58.

---

## Cómo saber que has terminado

- `cargo test` pasa, con al menos un test nuevo por tarea.
- Cada `curl` de "Cómo comprobarlo" responde lo esperado.
- Ningún secreto está escrito en el repositorio (`grep -r "secret" config/`).
- Puedes explicar, para cada pieza que añadiste, **por qué** está ahí: es lo que de verdad demuestra que lo has entendido.

## Glosario

Los términos que más vas a usar en este proyecto:

- [Scaffold](../../glosario/42-scaffold-crud/scaffold.md) · [CRUD](../../glosario/42-scaffold-crud/crud.md)
- [Modelo](../../glosario/41-modelos-migraciones/modelo.md) · [Entidad](../../glosario/41-modelos-migraciones/entidad.md)
- [DTO](../../glosario/43-validacion/dto.md) · [Validación](../../glosario/43-validacion/validacion.md)
- [JWT](../../glosario/44-auth-jwt/jwt.md) · [Autenticación](../../glosario/44-auth-jwt/autenticacion.md)
- [Fixture](../../glosario/45-seeds-fixtures/fixture.md) · [Seed](../../glosario/45-seeds-fixtures/seed.md)
- [Test de petición](../../glosario/46-testing/test-de-peticion.md)
- [Worker](../../glosario/47-workers/worker.md) · [Cola](../../glosario/47-workers/cola-queue.md)
- [Caché](../../glosario/52-cache/cache.md) · [Invalidación de caché](../../glosario/52-cache/invalidacion-de-cache.md)
- [Turbo Streams](../../glosario/55-live-updates-sse/turbo-streams.md)
- [Deploy](../../glosario/58-deploy/deploy.md)

Todos los términos: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 60 · OpenAPI con utoipa](60-openapi.md) · [Índice](../../README.md#hoja-de-ruta)
<!-- /nav -->
