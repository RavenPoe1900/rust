# Seed

> Lección [45 · Seeds y fixtures](../../loco/lecciones/45-seeds-fixtures.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **seed** (sembrar) es la acción de **cargar los datos de ejemplo** en la base de datos. En Loco se indica en `Hooks::seed` qué fixture va a qué tabla, y se ejecuta con `cargo loco db seed` (`--reset` vacía antes las tablas). Las migraciones crean la estructura; el seed rellena los datos.

## Ejemplos

```bash
cargo loco db seed            # carga src/fixtures/*.yaml
cargo loco db seed --reset    # vacía las tablas y vuelve a cargar
```

```rust
// src/app.rs
async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
    db::seed::<productos::ActiveModel>(&ctx.db, &base.join("productos.yaml").display().to_string()).await?;
    Ok(())
}
```

## Para profundizar

Un *seed* es el proceso que puebla la base de datos con un conjunto conocido de datos iniciales: datos de referencia (países, roles), datos de demostración para desarrollo o el estado inicial determinista de los tests.

- **En Loco**: el hook `Hooks::seed` define qué fixtures se cargan y en qué orden (respetando las claves foráneas). `cargo loco db seed` lo ejecuta; `--reset` vacía antes las tablas con `Hooks::truncate`; `--dump` exporta la base de datos actual a YAML.
- **Idempotencia**: un seed debe poder ejecutarse varias veces sin duplicar datos, o ir precedido de un `truncate`.
- **Secuencias**: tras insertar IDs explícitos en Postgres hay que reajustar las secuencias (`setval`), o los siguientes `INSERT` fallarán por duplicado.
- **Producción**: los datos de referencia de producción conviene tratarlos como migraciones de datos versionadas, no como seeds.
