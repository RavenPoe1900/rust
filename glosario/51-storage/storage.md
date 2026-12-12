# Storage

> Lección [51 · Storage y subida de archivos](../../loco/lecciones/51-storage.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **storage** (almacenamiento de archivos) es donde se guardan los archivos que suben los usuarios: fotos, PDF, etc. En Loco se usa siempre igual, con `ctx.storage.upload(&ruta, &bytes)` y `ctx.storage.download(&ruta)`, y lo que cambia es el **driver**: memoria, disco local o la nube (S3, Azure, Google Cloud). El driver se elige en `after_context`, sin tocar los controllers.

## Ejemplos

```rust
use std::path::Path;

let ruta = Path::new("avatares/42.png");
ctx.storage.upload(ruta, &bytes).await?;
let contenido: Vec<u8> = ctx.storage.download(ruta).await?;
ctx.storage.delete(ruta).await?;
```

## Para profundizar

La capa de *storage* es una abstracción sobre almacenamiento de objetos o archivos que ofrece una API uniforme (`upload`, `download`, `delete`, `rename`, `exists`) con implementaciones intercambiables: disco local, memoria, AWS S3, GCS o Azure Blob (vía el crate `object_store`).

- **En Loco**: se configura en `Hooks::after_context` y se usa a través de `ctx.storage`. Admite estrategias compuestas: *mirror* (escribir en varios destinos) y *backup* (un destino principal y otros secundarios).
- **Por qué no usar el disco local en producción**: los contenedores son efímeros y las réplicas no comparten disco. Un almacenamiento de objetos externo es lo habitual.
- **Buenas prácticas en subidas**: limitar el tamaño (`DefaultBodyLimit`), validar el tipo real por contenido (*magic bytes*) y no solo por la extensión, generar nombres propios (UUID) y servir los archivos privados mediante URLs firmadas temporales.
