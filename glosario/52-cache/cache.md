# Cache

> Lección [52 · Caché](../../loco/lecciones/52-cache.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **caché** es un almacén **rápido y temporal** donde se guardan resultados ya calculados (una consulta, un cálculo costoso) con una **clave**, para no repetir el trabajo la próxima vez. En Loco: `ctx.cache.get_or_insert("clave", async { cálculo })` devuelve lo guardado o, si no está, calcula, guarda y devuelve. Analogía: apuntar en la nevera el teléfono de la pizzería en vez de buscarlo cada vez.

## Ejemplos

```rust
const CACHE_LISTADO: &str = "productos:listado";

if let Some(lista) = ctx.cache.get::<Vec<productos::Model>>(CACHE_LISTADO).await? {
    return format::json(lista);                     // acierto: sin tocar la BD
}
let lista = productos::Entity::find().all(&ctx.db).await?;
ctx.cache.insert(CACHE_LISTADO, &lista).await?;     // fallo: calcular y guardar
format::json(lista)
```

## Para profundizar

Una caché almacena el resultado de operaciones costosas (consultas, cálculos, llamadas a APIs externas) en un medio de acceso más rápido para servir lecturas repetidas sin recalcularlas. El patrón más común es **cache-aside**: leer de la caché; si no está (*miss*), calcular, guardar y devolver.

- **En Loco**: `ctx.cache` con *drivers* en memoria (moka), Redis o nulo (desactivada). API: `get`, `insert`, `insert_with_expiry`, `get_or_insert`, `remove`, `clear`. Los valores se serializan con serde.
- **Métricas**: tasa de aciertos (*hit ratio*), latencia y memoria usada. Una caché con pocos aciertos solo añade complejidad.
- **Problemas típicos**: datos obsoletos (*stale data*), *cache stampede* (muchas peticiones recalculan a la vez la misma clave caducada) y claves sin espacio de nombres que colisionan entre funcionalidades.
- **Memoria local vs Redis**: la caché en memoria es más rápida, pero cada réplica tiene la suya; Redis es compartido y sobrevive a reinicios.
