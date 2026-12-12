# 51 · Storage y subida de archivos

> Código de la lección: [tienda/src/controllers/archivos.rs](../tienda/src/controllers/archivos.rs) · `after_context` en [tienda/src/app.rs](../tienda/src/app.rs)
> Probar (con el servidor arrancado):
> `curl -X POST localhost:5150/api/archivos/nota.txt --data-binary 'hola'` y `curl localhost:5150/api/archivos/nota.txt`

<!-- nav -->
[← 50 · Mailers](50-mailers.md) · [Índice](../../README.md#hoja-de-ruta) · [52 · Caché →](52-cache.md)
<!-- /nav -->

## Qué vas a aprender

- dónde se guardan los **archivos** que suben los usuarios y por qué no en la base de datos;
- qué es **`ctx.storage`** y qué es un **driver** de almacenamiento (memoria, disco, S3...);
- cómo **subir** y **descargar** archivos: `upload` y `download`;
- cómo recibir los bytes de una petición con el extractor **`Bytes`**;
- qué es el ataque de **path traversal** y cómo se evita;
- cómo elegir el driver en **`after_context`**.

Usa lo visto en las lecciones [38](../../samples/38-api-axum/README.md) (extractores), [35](../../samples/35-smart-pointers/README.md) (`Box<dyn Trait>`) y [40](40-primer-proyecto.md) (`AppContext`).

---

## Conceptos desde cero

### 1. ¿Dónde se guardan los archivos?

Fotos de perfil, facturas en PDF, imágenes de productos... Los archivos que suben los usuarios **no suelen guardarse en la base de datos**: son grandes, la harían lenta y cara de copiar. Se guardan en un **almacenamiento de archivos**, y en la base de datos solo la **ruta** (`subidas/foto-42.png`).

Opciones de almacenamiento:

| Dónde | Ventaja | Inconveniente |
|---|---|---|
| **memoria** | rapidísimo, nada que configurar | se pierde al reiniciar; solo para pruebas |
| **disco local** (una carpeta del servidor) | sencillo | si tienes varios servidores, cada uno ve solo sus archivos; si se pierde la máquina, se pierden |
| **en la nube** (Amazon S3, Google Cloud Storage, Azure Blob) | ilimitado, duradero, compartido por todos los servidores | hay que configurar credenciales; cuesta dinero |

Lo normal es usar memoria en los tests, disco en desarrollo y la nube en producción. Lo ideal es **no tener que cambiar el código** al pasar de uno a otro.

### 2. `ctx.storage`: una sola interfaz, varios drivers

Loco ofrece **`ctx.storage`**: un objeto con métodos como `upload` y `download` que funcionan igual estén los archivos donde estén. Lo que cambia es el **driver**: la pieza que sabe hablar con un almacenamiento concreto.

**Analogía:** un enchufe. Tus aparatos (tu código) se conectan siempre al mismo enchufe (`ctx.storage`); detrás de la pared, la electricidad puede venir de la red, de placas solares o de un generador (los drivers). Cambiar la fuente no obliga a cambiar los aparatos.

| Driver | Se crea con | Feature de Cargo |
|---|---|---|
| memoria | `storage::drivers::mem::new()` | — |
| disco local | `storage::drivers::local::new()` o `local::new_with_prefix("carpeta")` | — |
| Amazon S3 | `storage::drivers::aws::new("bucket", "region")` | `storage_aws_s3` |
| Azure | `storage::drivers::azure::...` | `storage_azure` |
| Google Cloud | `storage::drivers::gcp::...` | `storage_gcp` |
| nulo (no guarda nada) | `storage::drivers::null::new()` | — |

Los drivers de la nube necesitan activar su **feature** en `Cargo.toml` (lección 40) para no compilar código que no usas.

### 3. Elegir el driver: `after_context`

El driver se elige **una vez**, al arrancar, en el hook `after_context` de [`app.rs`](../tienda/src/app.rs). Este hook recibe el `AppContext` recién creado y te deja modificarlo antes de que la app empiece:

```rust
async fn after_context(ctx: AppContext) -> Result<AppContext> {
    // `mem` = en memoria (se pierde al reiniciar).
    let ctx = ctx
        .into_builder()
        .storage(Storage::single(storage::drivers::mem::new()).into())
        .build();
    ctx.shared_store.insert(Broadcaster::new(64));   // lección 55
    Ok(ctx)
}
```

- **`Storage::single(driver)`**: un almacenamiento con **un** driver. (Existen configuraciones con varios, por ejemplo para copiar cada archivo a dos sitios.)
- **`ctx.into_builder().storage(...).build()`**: crea un `AppContext` nuevo igual al anterior pero con otro `storage`. Se hace así porque `AppContext` no permite construirlo campo a campo desde fuera (es `#[non_exhaustive]`).

Para guardar en disco bastaría con cambiar **una línea**:

```rust
.storage(Storage::single(storage::drivers::local::new()).into())
```

El controller no cambia.

### 4. Subir y descargar

[`controllers/archivos.rs`](../tienda/src/controllers/archivos.rs):

```rust
async fn subir(State(ctx): State<AppContext>, Path(nombre): Path<String>, cuerpo: Bytes) -> Result<Response> {
    let ruta = nombre_seguro(&nombre)?;                 // sección 5
    ctx.storage.upload(&ruta, &cuerpo).await?;
    Ok((StatusCode::CREATED, Json(json!({ "guardado": nombre, "bytes": cuerpo.len() }))).into_response())
}

async fn bajar(State(ctx): State<AppContext>, Path(nombre): Path<String>) -> Result<Response> {
    let ruta = nombre_seguro(&nombre)?;
    let contenido: Vec<u8> = ctx.storage.download(&ruta).await.map_err(|_| Error::NotFound)?;
    Ok(contenido.into_response())
}
```

- **`cuerpo: Bytes`** es un extractor de axum: el **cuerpo de la petición tal cual**, como bytes, sin interpretarlo como JSON. Sirve para cualquier archivo (texto, imagen, PDF).
- **`ctx.storage.upload(&ruta, &bytes)`** guarda los bytes en esa ruta. Si ya existía, **lo sustituye**.
- **`ctx.storage.download(&ruta)`** los lee. Con el tipo indicado (`Vec<u8>` = bytes; también podría ser `String`) sabe en qué convertirlos. Si no existe, da error, que aquí se convierte en **404**.
- `Vec<u8>` se puede devolver directamente como respuesta: axum lo envía como bytes.

Las pruebas reales:

```text
$ curl -X POST localhost:5150/api/archivos/nota.txt --data-binary 'hola'
{"bytes":4,"guardado":"nota.txt"}   [201]

$ curl localhost:5150/api/archivos/nota.txt
hola   [200]

$ curl -X POST localhost:5150/api/archivos/foto.png --data-binary @imagen.png
{"bytes":6864,"guardado":"foto.png"}   [201]

$ curl localhost:5150/api/archivos/no-existe.txt
{"error":"not_found","description":"Resource was not found"}   [404]

$ curl -X POST localhost:5150/api/archivos/nota.txt --data-binary 'otra cosa'
{"bytes":9,"guardado":"nota.txt"}   [201]
$ curl localhost:5150/api/archivos/nota.txt
otra cosa
```

- `--data-binary` envía los datos exactamente como son; con `@archivo` envía el contenido de un archivo.
- La segunda subida de `nota.txt` **sustituyó** a la primera.
- La descarga sale con `content-type: application/octet-stream` ("bytes sin tipo"): el navegador la descargará en vez de mostrarla. Para mostrar una imagen habría que indicar el tipo (`image/png`) en la respuesta.

Otros métodos de `ctx.storage`: `delete`, `exists`, `rename`, `copy`, `list` y, en los drivers de la nube, `presign_get`/`presign_put` (enlaces temporales para que el navegador suba o descargue directamente sin pasar por tu servidor).

### 5. Path traversal: el nombre de archivo es peligroso

El nombre del archivo viene **del cliente**, en la URL. Si se usara tal cual para construir la ruta, alguien podría enviar `../../etc/passwd`. Esto es lo que hace `PathBuf::join` en Rust:

```rust
use std::path::PathBuf;

fn main() {
    for nombre in ["nota.txt", "../../etc/passwd", "/etc/passwd"] {
        let ruta = PathBuf::from("subidas").join(nombre);
        println!("{nombre:20} → {}", ruta.display());
    }
}
```

```text
nota.txt             → subidas/nota.txt
../../etc/passwd     → subidas/../../etc/passwd
/etc/passwd          → /etc/passwd
```

- `..` significa "la carpeta de arriba": `subidas/../../etc/passwd` **sale** de `subidas` y llega a `/etc/passwd`.
- Peor aún: si el nombre empieza por `/`, `join` **descarta** `subidas` y usa la ruta completa.

Con el driver de disco, eso permitiría **leer o sobrescribir cualquier archivo** del servidor (contraseñas, configuración, el propio programa). A este ataque se le llama **path traversal** ("recorrer rutas").

**La defensa: aceptar solo nombres simples.** Mejor decir qué se permite que intentar listar todo lo peligroso:

```rust
fn nombre_seguro(nombre: &str) -> Result<PathBuf> {
    let valido = !nombre.is_empty()
        && nombre.len() <= 100
        && nombre.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !nombre.starts_with('.');
    if valido {
        Ok(PathBuf::from("subidas").join(nombre))
    } else {
        Err(Error::BadRequest("nombre de archivo inválido".into()))
    }
}
```

Solo letras y números ASCII, `.`, `-` y `_`; nada de `/`; y no puede empezar por `.` (eso descarta `..` y archivos ocultos como `.env`).

```text
$ curl -X POST "localhost:5150/api/archivos/..%2F..%2Fetc%2Fpasswd" --data-binary x
{"error":"Bad Request","description":"nombre de archivo inválido"}   [400]

$ curl -X POST localhost:5150/api/archivos/.env --data-binary x
{"error":"Bad Request","description":"nombre de archivo inválido"}   [400]

$ curl -X POST "localhost:5150/api/archivos/mi%20foto.png" --data-binary x
{"error":"Bad Request","description":"nombre de archivo inválido"}   [400]
```

`%2F` es `/` codificado en la URL, y `%20` un espacio. Axum los descodifica antes de dárselos al handler, así que `nombre_seguro` recibe `../../etc/passwd` y lo rechaza. El tercero es inofensivo pero también se rechaza: es el precio de una regla estricta.

Una alternativa aún más segura: **no usar el nombre del cliente** y generar uno propio (un UUID), guardando el nombre original en la base de datos.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Subir y descargar `nota.txt` con los `curl` | `upload`, `download` y el extractor `Bytes` (sección 4) |
| 🟡 Intermedio | Leer `after_context` en [app.rs](../tienda/src/app.rs); cambiar `mem` por `local`, reiniciar y buscar el archivo en el disco | Los drivers (secciones 2 y 3) |
| 🔴 Avanzado | Leer `nombre_seguro` en [archivos.rs](../tienda/src/controllers/archivos.rs) y probar nombres maliciosos | Path traversal (sección 5) |

**Del código, lo que no se ha explicado arriba:**
- Con el driver `mem`, **reiniciar el servidor borra todos los archivos**: por eso es solo para desarrollo y pruebas.
- `matches!(c, '.' | '-' | '_')` es una macro que devuelve `true` si el valor encaja con el patrón (lección 7): una forma corta de `c == '.' || c == '-' || c == '_'`.
- Para subir archivos desde un **formulario HTML** (`<input type="file">`) el navegador usa el formato `multipart/form-data`; en axum se recibe con el extractor `Multipart` en vez de `Bytes`.
- El test `l33_storage` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs) prueba la subida, la descarga y el rechazo de `..`.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `@UseInterceptors(FileInterceptor('file'))` + `multer` | extractor `Bytes` (cuerpo crudo) o `Multipart` (formularios) |
| `multer.diskStorage(...)` / `multer-s3` | `storage::drivers::local` / `storage::drivers::aws` |
| `@aws-sdk/client-s3` a mano | `ctx.storage.upload/download`, igual para todos los drivers |
| configuración en un módulo | `after_context` en `app.rs` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| Los archivos desaparecen al reiniciar | Driver `mem` | `local` o un driver de la nube |
| `404` al descargar un archivo recién subido | Se subió con otro nombre, o el servidor se reinició con `mem` | Revisar el nombre; usar otro driver |
| Un usuario puede leer archivos del sistema | El nombre del cliente se usa sin validar | Validar (lista de caracteres permitidos) o generar el nombre |
| `400 nombre de archivo inválido` con un nombre normal | Tiene espacios, acentos u otros caracteres no permitidos | Renombrarlo, o generar el nombre en el servidor |
| Error de compilación al usar `drivers::aws` | Falta la feature | `features = ["storage_aws_s3"]` en `Cargo.toml` |
| El navegador descarga la imagen en vez de mostrarla | La respuesta sale como `application/octet-stream` | Poner la cabecera `content-type` adecuada |

## Cómo funciona por dentro

**Un trait con varias implementaciones.** Cada driver implementa el trait `StoreDriver` (con métodos como `upload`, `get`, `delete`). `Storage` guarda el driver como `Box<dyn StoreDriver>` (lección 35), así que tu código llama a los métodos del trait sin saber qué hay debajo. Cambiar de proveedor es cambiar qué struct se mete en la caja.

**Por qué `into_builder`.** `AppContext` está marcado `#[non_exhaustive]`: desde fuera de Loco no se puede crear con la sintaxis `AppContext { campo: ..., ..ctx }`, porque Loco podría añadir campos en el futuro sin romper tu código. Por eso ofrece un *builder* (constructor paso a paso): `into_builder()` lo abre, `.storage(...)` cambia un campo y `.build()` lo cierra.

**`Bytes` lee todo el cuerpo en memoria.** Es sencillo, pero un archivo de 2 GB ocuparía 2 GB de memoria. Para archivos grandes se usan *streams* (leer y escribir por trozos) o los enlaces prefirmados (`presign_put`), con los que el navegador sube el archivo directamente a S3.

## Resumen

- Los archivos de los usuarios se guardan en un **almacenamiento de archivos**, no en la base de datos; en la base de datos va solo la ruta.
- **`ctx.storage`** ofrece los mismos métodos (`upload`, `download`, `delete`, `exists`...) para cualquier **driver**: `mem`, `local`, S3, Azure, GCP.
- El driver se elige en **`after_context`** con `ctx.into_builder().storage(Storage::single(driver).into()).build()`. Cambiarlo no toca los controllers.
- El extractor **`Bytes`** da el cuerpo de la petición como bytes.
- **Path traversal**: un nombre como `../../etc/passwd` puede salir de la carpeta. Acepta solo nombres simples o genera tú el nombre.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Storage](../../glosario/51-storage/storage.md) · [Path traversal](../../glosario/51-storage/path-traversal.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 50 · Mailers](50-mailers.md) · [Índice](../../README.md#hoja-de-ruta) · [52 · Caché →](52-cache.md)
<!-- /nav -->
