# SQLite

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**SQLite** es una base de datos que **no necesita servidor**: es una librería que guarda toda la base de datos **en un único archivo**, o en memoria. No hay nada que instalar ni arrancar.

```rust
SqlitePoolOptions::new().connect("sqlite::memory:").await?;   // en memoria
SqlitePoolOptions::new().connect("sqlite://datos.db").await?; // en un archivo
```

Es ideal para aprender, para tests y para aplicaciones pequeñas; la usan los navegadores y los móviles. Para servidores con mucho tráfico se suele usar PostgreSQL. Con `sqlite::memory:`, cada conexión tiene su propia base de datos, así que se limita el pool a una conexión.

## Ejemplos

```rust
let pool = sqlx::SqlitePool::connect("sqlite://gatos.db?mode=rwc").await?; // archivo
let pool = sqlx::SqlitePool::connect("sqlite::memory:").await?;           // en memoria
```

## Para profundizar

SQLite es un motor SQL **embebido**: una librería que se enlaza dentro del proceso y almacena toda la base de datos en un solo archivo, sin servidor ni red. Es transaccional (ACID) y es el motor de bases de datos más desplegado del mundo.

- **Concurrencia**: muchos lectores pero **un solo escritor** a la vez. El modo WAL (`PRAGMA journal_mode=WAL`) permite leer mientras se escribe.
- **Tipado dinámico**: las columnas tienen *afinidad* de tipo, no un tipo estricto (salvo en tablas `STRICT`). `sqlx` aplica el tipado en el lado de Rust.
- **Usos**: desarrollo local, tests (`sqlite::memory:`), aplicaciones de escritorio o móviles y servicios con una sola instancia y carga moderada.
- **Limitaciones**: no sirve para varios servidores escribiendo sobre la misma base de datos, y tiene menos tipos y funciones que PostgreSQL.
