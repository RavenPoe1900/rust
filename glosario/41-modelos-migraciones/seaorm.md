# SeaORM

> Lección [41 · Modelos y migraciones con SeaORM](../../loco/lecciones/41-modelos-migraciones.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**SeaORM** es el ORM que usa Loco. Está construido sobre sqlx (lección 39): por debajo sigue enviando SQL, pero tú escribes Rust. Para cada tabla genera cuatro tipos: `Entity` (la tabla), `Model` (una fila leída), `ActiveModel` (una fila para crear o modificar) y `Column` (las columnas, para filtrar y ordenar).

## Ejemplos

```rust
let nuevo = productos::ActiveModel {
    nombre: Set("Teclado".into()),
    precio: Set(45),
    ..Default::default()
};
let guardado = nuevo.insert(&ctx.db).await?; // INSERT ... RETURNING
```

## Para profundizar

SeaORM es un ORM async y dinámico para Rust, construido sobre `sqlx` y el *query builder* `sea-query`. Soporta PostgreSQL, MySQL y SQLite.

- **Tipos centrales**: `Entity` (la tabla), `Model` (una fila leída, inmutable), `ActiveModel` (una fila a insertar o actualizar, donde cada campo es `Set(v)`, `NotSet` o `Unchanged(v)`), `Column` (columnas tipadas para filtros) y `Relation` (relaciones entre entidades).
- **Consultas**: `Entity::find().filter(Column::X.eq(v)).order_by_asc(...).paginate(db, n)`; relaciones con `find_also_related` / `find_with_related`; transacciones con `db.transaction(...)`.
- **Hooks de `ActiveModelBehavior`**: `before_save` / `after_save`, para lógica como normalizar datos o generar `pid`.
- **Generación**: `sea-orm-cli generate entity` (en Loco, `cargo loco db entities`) crea las entidades a partir del esquema real de la base de datos.
