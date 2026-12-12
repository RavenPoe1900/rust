# Entidad

> Lección [41 · Modelos y migraciones con SeaORM](../../loco/lecciones/41-modelos-migraciones.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

En SeaORM, la **entidad** es la descripción de una tabla en código: un struct `Model` con un campo por columna, marcado con `#[derive(DeriveEntityModel)]`. A partir de él, SeaORM genera `Entity` (la tabla, desde donde empiezan las consultas), `Column` y `ActiveModel`.

Analogía: si la tabla es un archivador, `Entity` es el archivador y cada `Model` es una ficha que has sacado para leerla.

## Ejemplos

```bash
cargo loco generate migration AddStockToProductos stock:int
cargo loco db migrate      # aplica la migración
cargo loco db entities     # regenera src/models/_entities/
```

## Para profundizar

Una entidad en SeaORM es la descripción de una tabla en código Rust: el tipo `Entity` (que implementa `EntityTrait`), el struct `Model` con un campo por columna, el enum `Column`, la `PrimaryKey` y el enum `Relation`. Se genera mediante macros *derive* (`DeriveEntityModel`).

- **Fuente de verdad**: el esquema real de la base de datos, que definen las migraciones. El flujo es *migración → `db migrate` → `db entities`*.
- **No se edita a mano**: cualquier cambio en `_entities/` se pierde al regenerar. Las extensiones van en `src/models/<tabla>.rs`.
- **Tipos**: la correspondencia SQL → Rust depende del motor (`TEXT` → `String`, `INTEGER` → `i32`, `TIMESTAMP WITH TIME ZONE` → `DateTimeWithTimeZone`). Las columnas que admiten `NULL` se generan como `Option<T>`.
