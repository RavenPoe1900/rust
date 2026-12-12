# Loco

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Loco** es un **framework web para Rust** inspirado en Ruby on Rails. Junta piezas que ya conoces y les da una estructura común:

- **Axum** para el servidor HTTP;
- **Tokio** para async;
- **SeaORM** (sobre sqlx) para la base de datos;
- **serde** para JSON y YAML;
- **clap** para su CLI (`cargo loco ...`).

Encima añade: estructura de carpetas, configuración por entornos, generadores de código, usuarios con login (JWT), trabajos en segundo plano, emails, almacenamiento de archivos y caché. Sigue la idea de **convención sobre configuración**.

## Ejemplos

```bash
cargo install loco
loco new                 # asistente: nombre, tipo de app, BD...
cargo loco start         # arranca el servidor en http://localhost:5150
```

## Para profundizar

Loco es un framework web *full-stack* para Rust inspirado en Ruby on Rails, orientado a la productividad: generadores de código, convenciones y componentes integrados. No reinventa la capa HTTP ni la de datos, sino que **integra** crates consolidados:

- **HTTP**: axum (sobre hyper y tower); los controllers son handlers de axum normales.
- **Persistencia**: SeaORM con migraciones (Postgres o SQLite).
- **Runtime**: tokio.
- **Integrado**: autenticación (JWT y API key), workers (Redis, Postgres o SQLite), scheduler, mailers, storage, cache, vistas con Tera, CLI de tareas y testing.

- **Binario `-cli`**: la aplicación se distribuye como un único binario con subcomandos (`start`, `db migrate`, `task`, `scheduler`...).
- **Escape hatch**: al ser axum por debajo, cualquier middleware o extractor del ecosistema tower/axum es compatible.
