# 52 · Caché

> Código de la lección: `listar` y `crear` en [tienda/src/controllers/productos.rs](../tienda/src/controllers/productos.rs) · `cache:` en [tienda/config/development.yaml](../tienda/config/development.yaml)
> Probar (con el servidor arrancado): `curl localhost:5150/api/productos` varias veces

<!-- nav -->
[← 51 · Storage y subida de archivos](51-storage.md) · [Índice](../../README.md#hoja-de-ruta) · [53 · Middlewares →](53-middlewares.md)
<!-- /nav -->

## Qué vas a aprender

- qué es una **caché** y qué problema resuelve;
- los métodos de **`ctx.cache`**: `insert`, `get`, `remove`, `get_or_insert`, con caducidad;
- el patrón **cache-aside** ("buscar en la caché; si no está, calcular y guardar");
- el problema difícil: **datos desactualizados** y cómo **invalidar** la caché;
- los **backends** (dónde se guarda la caché): `InMem`, `Redis`, `Database`;
- por qué los valores de la caché deben ser `Serialize` y `Deserialize`.

Usa lo visto en las lecciones [34](../../samples/34-json/README.md) (serde), [37](../../samples/37-async-tokio/README.md) (bloques `async`) y [41](41-modelos-migraciones.md) (consultas).

---

## Conceptos desde cero

### 1. ¿Qué es una caché?

Muchas peticiones piden **lo mismo una y otra vez**: el listado de productos, la configuración de la tienda, el número de usuarios. Si cada vez se consulta la base de datos (o se recalcula algo costoso), se repite trabajo que da siempre el mismo resultado.

Una **caché** es un almacén **rápido y temporal** donde se guardan resultados ya calculados, con una **clave** para encontrarlos. La próxima vez, en lugar de recalcular, se lee la copia guardada.

**Analogía:** el número de teléfono de tu pizzería favorita. La primera vez lo buscas en internet (lento); después lo apuntas en una nota en la nevera (la caché). Las siguientes veces miras la nota. Pero si la pizzería cambia de número, tu nota queda **desactualizada** y llamarás al número viejo: hay que tirar la nota y volver a buscarlo. Ese es el problema central de las cachés (sección 4).

### 2. Los métodos de `ctx.cache`

La caché de Loco funciona como un diccionario `clave → valor` (un `HashMap`, lección 8), pero con métodos async. Este programa los prueba todos (verificado, ejecutado con `cargo run --example`):

```rust
let cache = &ctx.cache;

cache.insert("saludo", &"hola".to_string()).await?;            // guardar
let v: Option<String> = cache.get("saludo").await?;            // leer
println!("get saludo      → {v:?}");
let n: Option<String> = cache.get("no-existe").await?;
println!("get no-existe   → {n:?}");
println!("contains_key    → {}", cache.contains_key("saludo").await?);
cache.remove("saludo").await?;                                 // borrar
println!("tras remove     → {:?}", cache.get::<String>("saludo").await?);
```

```text
get saludo      → Some("hola")
get no-existe   → None
contains_key    → true
tras remove     → None
```

- `get` devuelve `Option`: `Some(valor)` si está, `None` si no. **Hay que decirle el tipo** (`Option<String>` o `get::<String>`), porque necesita saber cómo leer lo guardado (sección 6).
- Los valores se pasan **por referencia** (`&valor`).

**Con caducidad.** `insert_with_expiry` guarda un valor que **desaparece solo** pasado un tiempo (*TTL*, *time to live*):

```rust
cache.insert_with_expiry("temporal", &1, Duration::from_millis(300)).await?;
println!("temporal ahora  → {:?}", cache.get::<i32>("temporal").await?);
tokio::time::sleep(Duration::from_millis(400)).await;
println!("temporal 400 ms → {:?}", cache.get::<i32>("temporal").await?);
```

```text
temporal ahora  → Some(1)
temporal 400 ms → None
```

Otros métodos: `clear` (vaciar toda la caché) y `get_or_insert_with_expiry`.

### 3. Cache-aside: `get_or_insert`

El uso típico es siempre el mismo: "¿está en la caché? Si sí, úsalo. Si no, calcúlalo, guárdalo y úsalo". A este patrón se le llama **cache-aside** (la caché "al lado" de la base de datos). `get_or_insert` lo hace en una sola llamada:

```rust
let mut consultas = 0;
for i in 1..=3 {
    let total: usize = cache.get_or_insert("total_productos", async {
        consultas += 1;
        Ok(Entity::find().count(&ctx.db).await? as usize)
    }).await?;
    println!("vuelta {i}: total = {total} (consultas a la BD: {consultas})");
}
```

```text
vuelta 1: total = 4 (consultas a la BD: 1)
vuelta 2: total = 4 (consultas a la BD: 1)
vuelta 3: total = 4 (consultas a la BD: 1)
```

- El segundo argumento es un **bloque `async`** (lección 37) con el cálculo. **Solo se ejecuta si la clave no está.**
- La primera vuelta consulta la base de datos y guarda el resultado; las otras dos lo leen de la caché. El contador lo demuestra: **una sola consulta**.

Así es `listar` en el proyecto:

```rust
pub const CACHE_LISTADO: &str = "productos:listado";

pub async fn listar(State(ctx): State<AppContext>) -> Result<Response> {
    let productos: Vec<ProductoDto> = ctx
        .cache
        .get_or_insert(CACHE_LISTADO, async {
            let filas = Entity::find().order_by_asc(Column::Nombre).all(&ctx.db).await?;
            Ok(filas.into_iter().map(ProductoDto::from).collect())
        })
        .await?;
    format::json(productos)
}
```

La clave se guarda en una **constante** (`CACHE_LISTADO`) para no escribirla dos veces con riesgo de equivocarse: la usan `listar` y `crear`. El nombre `productos:listado` sigue una costumbre: `recurso:qué`.

### 4. El problema difícil: datos desactualizados

La caché guarda una **copia**. Si los datos originales cambian, la copia **miente**. Esto es lo que ocurrió en el servidor real (cambiando el stock de la Webcam directamente en la base de datos, sin pasar por la API):

```text
$ curl localhost:5150/api/productos          # Webcam: stock 4 (se guarda en la caché)
[..., {"id":4,"nombre":"Webcam","precio":800,"stock":4}]

$ sqlite3 tienda_development.sqlite "update productos set stock=99 where nombre='Webcam'"

$ curl localhost:5150/api/productos          # ¡sigue diciendo 4! La base de datos dice 99.
[..., {"id":4,"nombre":"Webcam","precio":800,"stock":4}]

$ curl -X POST localhost:5150/api/productos ... -d '{"nombre":"Temporal34","precio":1,"stock":1}'
[201]                                         # crear invalida la caché

$ curl localhost:5150/api/productos          # ahora sí: 99
[..., {"id":4,"nombre":"Webcam","precio":800,"stock":99}]
```

**Invalidar** la caché es **borrar la copia cuando el original cambia**, para que la siguiente lectura vaya a la base de datos. En `crear`:

```rust
let nuevo = ActiveModel { ... }.insert(&ctx.db).await?;

// El listado cambió: invalidar la caché.
ctx.cache.remove(CACHE_LISTADO).await?;
```

**Regla:** cada código que **modifica** los datos debe invalidar las claves de caché que dependen de ellos. Si mañana añades "editar producto" o "borrar producto", tienen que hacer el mismo `remove`. Olvidarlo es el error más común con cachés: los usuarios ven datos viejos sin que nada falle.

Dos defensas más:
- **Caducidad** (`get_or_insert_with_expiry`): aunque olvides invalidar, la copia vieja dura como mucho ese tiempo.
- **Pasar siempre por la API**: el `UPDATE` hecho a mano en la base de datos no invalida nada (fue lo que provocó el problema de arriba).

### 5. ¿Dónde se guarda? Los backends

Se elige en la configuración:

```yaml
# config/development.yaml
cache:
  kind: InMem
```

| `kind` | Dónde | Ventaja | Inconveniente |
|---|---|---|---|
| (sin `cache:`) | **desactivada** (`Null`) | — | `get` siempre da `None`; `insert`, `remove` y por tanto `get_or_insert` **dan error** |
| **`InMem`** | memoria del proceso | rapidísima, sin nada que instalar | se pierde al reiniciar; cada servidor tiene la suya |
| **`Redis`** | un servidor Redis (feature `cache_redis`) | compartida por todos los servidores; sobrevive a reinicios | hay que tener Redis |
| **`Database`** | una tabla de tu base de datos | compartida, sin instalar nada más | más lenta que memoria o Redis |

**Con varios servidores, `InMem` no basta.** Si hay dos copias de la app, cada una tiene su caché: `crear` en el servidor A borra la caché de A, pero B sigue con el listado viejo. Con `Redis` o `Database`, todos comparten la misma caché y una invalidación vale para todos.

### 6. La caché guarda JSON

Lo que se mete en la caché se convierte a **JSON** (con serde, lección 34), y al leerlo se convierte de vuelta al tipo que pides. Por eso:
- los valores deben ser `Serialize` (para guardar) y `Deserialize` (para leer). `ProductoDto` deriva los dos;
- **el tipo que pides en `get` tiene que coincidir** con lo que se guardó:

```rust
cache.insert("numero", &42).await?;
cache.get::<String>("numero").await
```

```text
Err("Deserialization error: invalid type: integer `42`, expected a string at line 1 column 2")
```

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer `listar` en [productos.rs](../tienda/src/controllers/productos.rs) y llamar a `/api/productos` varias veces | `get_or_insert` (sección 3) |
| 🟡 Intermedio | Leer `crear` y el test `l27_l34_seed_y_cache` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs) | La invalidación y cómo se prueba (sección 4) |
| 🔴 Avanzado | Cambiar `get_or_insert` por `get_or_insert_with_expiry` con 30 segundos; repetir el experimento de la sección 4 | Caducidad como red de seguridad (secciones 2 y 4) |

**Del código, lo que no se ha explicado arriba:**
- El test comprueba la caché directamente: `ctx.cache.get::<Vec<ProductoDto>>("productos:listado")` es `Some` después de listar y `None` después de crear.
- En `crear`, después de invalidar, se avisa a las páginas abiertas por Turbo Streams (lección 55).

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `CacheModule.register()` + `@Inject(CACHE_MANAGER)` | `ctx.cache`, incluido |
| `cache.get(key)` / `cache.set(key, value, ttl)` | `ctx.cache.get::<T>(key)` / `insert_with_expiry(key, &v, dur)` |
| `cache.del(key)` | `ctx.cache.remove(key)` |
| `cache.wrap(key, fn)` | `ctx.cache.get_or_insert(key, async { ... })` |
| `@CacheInterceptor` | no hay: se cachea explícitamente en el handler |
| `cache-manager-redis-store` | `kind: Redis` + feature `cache_redis` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| La API devuelve datos viejos | No se invalidó la caché al modificar | `ctx.cache.remove(clave)` en cada escritura; caducidad como respaldo |
| `Deserialization error: invalid type ...` | Se lee con un tipo distinto del que se guardó | Usar el mismo tipo en `insert` y en `get` |
| `the trait Serialize is not implemented` | El valor no deriva serde | `#[derive(Serialize, Deserialize)]` |
| Un servidor ve datos nuevos y otro viejos | `InMem` con varios servidores | `Redis` o `Database` |
| Errores 500 en `listar` o `crear` sin haber cambiado nada | No hay sección `cache:` (backend `Null`): `insert` y `remove` fallan | Añadir `cache: kind: InMem` |
| Claves que chocan entre sí | Dos usos distintos con la misma clave | Nombres con prefijo: `productos:listado`, `usuarios:total` |

## Cómo funciona por dentro

**Un trait, varios backends.** Como el storage (lección 51), la caché es un trait (`CacheDriver`) con una implementación por backend. `ctx.cache` llama al trait; la configuración decide qué implementación se crea al arrancar.

**Serializar es el precio de poder compartir.** Guardar JSON en vez del valor de Rust tal cual cuesta un poco de tiempo, pero permite usar el mismo código con Redis o una tabla, que solo entienden texto o bytes, y compartir la caché entre procesos.

**`get_or_insert` no evita del todo el trabajo duplicado.** Si llegan 100 peticiones a la vez justo después de invalidar, varias pueden encontrar la caché vacía y consultar la base de datos al mismo tiempo (*cache stampede*). Con pocas peticiones no importa; con mucho tráfico se usan bloqueos o se recalcula la caché antes de que caduque.

## Resumen

- Una **caché** guarda resultados ya calculados, con una clave, para no repetir trabajo.
- `ctx.cache`: **`insert`**, **`get::<T>`** (devuelve `Option`), **`remove`**, **`insert_with_expiry`** (caduca sola), **`get_or_insert`** (cache-aside en una llamada).
- La caché guarda una **copia**: si el original cambia, hay que **invalidarla** (`remove`) en cada escritura. La caducidad es la red de seguridad.
- Backends: **`InMem`** (un proceso), **`Redis`** y **`Database`** (compartidos). Sin configurar, está desactivada y escribir en ella da error.
- Los valores se guardan como **JSON**: deben ser `Serialize + Deserialize`, y se leen con el mismo tipo con que se guardaron.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Cache](../../glosario/52-cache/cache.md) · [Invalidación de cache](../../glosario/52-cache/invalidacion-de-cache.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 51 · Storage y subida de archivos](51-storage.md) · [Índice](../../README.md#hoja-de-ruta) · [53 · Middlewares →](53-middlewares.md)
<!-- /nav -->
