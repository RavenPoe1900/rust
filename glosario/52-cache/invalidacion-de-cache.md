# Invalidación de cache

> Lección [52 · Caché](../../loco/lecciones/52-cache.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Invalidar** una caché es **borrar la copia guardada cuando los datos originales cambian**, para que la siguiente lectura vaya a la fuente y no devuelva datos viejos. En Loco: `ctx.cache.remove(clave)` en cada código que modifica esos datos. Olvidarlo es el error más común con cachés; poner caducidad (`get_or_insert_with_expiry`) limita el daño.

## Ejemplos

```rust
async fn crear(State(ctx): State<AppContext>, Json(p): Json<CrearProducto>) -> Result<Response> {
    let nuevo = /* insertar en BD */;
    ctx.cache.remove(CACHE_LISTADO).await?;   // el listado ya no es válido
    format::json(nuevo)
}
```

## Para profundizar

La invalidación de caché es el proceso de eliminar o actualizar entradas cuando cambia el dato de origen, para mantener la coherencia. Es notoriamente difícil (*"There are only two hard things in Computer Science: cache invalidation and naming things"*).

- **Estrategias**: **TTL** (expiración por tiempo: simple, con obsolescencia acotada), **invalidación explícita** (borrar las claves afectadas en cada escritura: precisa, pero exige identificar todas las claves dependientes), **write-through** (actualizar la caché y la BD a la vez) y **claves versionadas** (incluir una versión en la clave e incrementarla al modificar).
- **Condiciones de carrera**: una lectura lenta puede reinsertar un valor obsoleto justo después de una invalidación. Combinar la invalidación explícita con un TTL acota el daño.
- **Varias réplicas**: con cachés en memoria por proceso, invalidar en una réplica no afecta a las demás. Se necesita una caché compartida (Redis) o un canal de invalidación (*pub/sub*).
