# Vista

> Lección [54 · Vistas en el servidor con Tera](../../loco/lecciones/54-vistas-tera.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **vista** es una plantilla HTML con huecos (en Loco, con Tera) que el servidor rellena con datos para producir una página. En Loco viven en `assets/views/` y se usan desde un handler con `format::render().view(&v, "tienda/index.html", data!({ "productos": productos }))`.

## Ejemplos

```rust
async fn listado(
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let productos = productos::Entity::find().all(&ctx.db).await?;
    format::render().view(&v, "productos/list.html", data!({ "productos": productos }))
}
```

## Para profundizar

En el patrón MVC, la vista es la capa de presentación: una plantilla que transforma datos del dominio en HTML. En Loco, las vistas son plantillas Tera en `assets/views/` que un handler renderiza con `format::render().view(&v, "ruta.html", data!({...}))`.

- **Contexto**: solo se pasan a la vista los datos que necesita (idealmente estructuras de presentación, no entidades completas), para evitar exponer campos sensibles.
- **Composición**: layout base (`base.html`) con bloques, parciales reutilizables y macros para componentes.
- **Desarrollo**: en modo debug las plantillas se recargan desde disco sin recompilar; en release pueden incrustarse en el binario.
- **Seguridad**: escapado automático de HTML, protección CSRF en formularios y CSP.
