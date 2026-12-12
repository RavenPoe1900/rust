# DTO

> Lección [43 · Validación de peticiones](../../loco/lecciones/43-validacion.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **DTO** (*Data Transfer Object*) es un struct que define **qué datos entran o salen por la API**, separado del modelo de la base de datos. Suele haber uno de salida (`ProductoDto`: lo que se publica) y uno de entrada por operación (`CrearProducto`: lo que se acepta al crear). Así no se publican campos internos por accidente y cada operación acepta solo lo que debe.

## Ejemplos

```rust
#[derive(Deserialize)]
pub struct CrearProducto {      // lo que el cliente puede mandar
    pub nombre: String,
    pub precio: i32,
}
// el modelo tiene además id, created_at, updated_at... que el cliente no toca
```

## Para profundizar

Un DTO (*Data Transfer Object*) es un tipo cuya única responsabilidad es definir la forma de los datos que cruzan una frontera del sistema (la petición o la respuesta de una API), desacoplado del modelo de persistencia.

- **Seguridad (*mass assignment*)**: al deserializar en un DTO en lugar de en el modelo, el cliente no puede establecer campos no previstos (`id`, `role`, `created_at`).
- **Estabilidad del contrato**: el esquema de la base de datos puede evolucionar sin romper la API, y viceversa.
- **Separación entrada/salida**: DTOs distintos para crear, actualizar (con campos `Option` para cambios parciales) y responder (sin datos sensibles como `password_hash`).
- **En Rust**: structs con `Deserialize` (entrada) o `Serialize` (salida), a menudo con `Validate` y `ToSchema` (OpenAPI).
