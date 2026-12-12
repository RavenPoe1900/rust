# Migración

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **migración** es un **archivo con los cambios de la estructura de la base de datos**: crear una tabla, añadir una columna, crear un índice... Cada una tiene un número o fecha, y se aplican en orden.

```text
migrations/
├── 20260101_crear_usuarios.sql     CREATE TABLE usuarios (...)
└── 20260215_agregar_telefono.sql   ALTER TABLE usuarios ADD COLUMN telefono TEXT
```

Sirven para que la estructura de la base de datos esté **en el código**, con su historial, y que cualquier copia (tu ordenador, el de un compañero, producción) se pueda poner al día con un comando. La base de datos guarda qué migraciones ya aplicó. Loco las escribe en Rust y las aplica con `cargo loco db migrate` (lección 41).

## Ejemplos

```text
migrations/
  20250101120000_crear_gatos.sql      ← CREATE TABLE gatos (...)
  20250115090000_agregar_raza.sql     ← ALTER TABLE gatos ADD COLUMN raza TEXT
```

```rust
sqlx::migrate!("./migrations").run(&pool).await?; // aplica las pendientes
```

## Para profundizar

Una migración es un cambio versionado e incremental del esquema de la base de datos (y a veces de los datos) que se guarda junto al código. Un registro en la propia BD (`_sqlx_migrations`, `seaql_migrations`) indica cuáles se han aplicado, para ejecutar solo las pendientes y en orden.

- **Reproducibilidad**: cualquier entorno puede reconstruir el esquema desde cero aplicando la secuencia completa.
- **Reglas**: una migración aplicada **nunca** se edita (sqlx verifica su *checksum*); los cambios se hacen con una migración nueva.
- **Reversibilidad**: las migraciones *down* permiten deshacer, aunque en producción se suele avanzar con una nueva migración correctora.
- **Despliegues sin parada**: los cambios incompatibles se hacen en varios pasos (*expand/contract*): añadir la columna nueva, migrar los datos, adaptar el código y, por último, eliminar la columna vieja.
