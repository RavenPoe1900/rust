# Modelo

> Lección [41 · Modelos y migraciones con SeaORM](../../loco/lecciones/41-modelos-migraciones.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **modelo** es la representación en tu código de **un tipo de dato de la aplicación** que se guarda en una tabla: un producto, un usuario, un pedido. Incluye su forma (qué campos tiene) y su lógica (métodos, validaciones, buscadores).

En Loco, la forma está en `src/models/_entities/productos.rs` (generado, no se toca) y tu lógica en `src/models/productos.rs`.

## Ejemplos

```rust
// src/models/productos.rs — tu código
impl Model {
    pub async fn buscar_por_nombre(db: &DatabaseConnection, nombre: &str) -> ModelResult<Self> {
        Entity::find()
            .filter(productos::Column::Nombre.eq(nombre))
            .one(db).await?
            .ok_or_else(|| ModelError::EntityNotFound)
    }
}
```

## Para profundizar

En Loco, el modelo es la capa de dominio y acceso a datos de una tabla. Se compone de dos partes con responsabilidades separadas:

- **`src/models/_entities/<tabla>.rs`**: código **generado** (Entity, Model, Column, Relation) que refleja el esquema. Se sobrescribe en cada regeneración.
- **`src/models/<tabla>.rs`**: código **propio**, con métodos sobre `Model` y `ActiveModel`, consultas con nombre (`find_by_email`), validaciones e implementación de `ActiveModelBehavior` (hooks antes y después de guardar).

- **Patrón**: *Active Record* (como en Rails): la lógica de persistencia y de negocio de la entidad vive junto a ella.
- **Errores**: los métodos devuelven `ModelResult<T>` con `ModelError` (`EntityNotFound`, `EntityAlreadyExists`, `Validation`...), que se convierte en una respuesta HTTP adecuada.
