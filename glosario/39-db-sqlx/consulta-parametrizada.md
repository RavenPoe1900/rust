# Consulta parametrizada

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **consulta parametrizada** es SQL con **huecos** (`?`) para los valores, que se rellenan aparte con `.bind()`:

```rust
sqlx::query("SELECT * FROM usuarios WHERE email = ?")
    .bind(email_del_formulario)
    .fetch_optional(&pool)
    .await?;
```

El SQL y los valores viajan **por separado** a la base de datos, así que un valor nunca puede cambiar el significado de la consulta. Es la protección contra la **inyección SQL**. Regla: todo valor que venga del usuario va con `.bind()`, nunca dentro del texto con `format!`.

## Ejemplos

```rust
let gatos = sqlx::query_as::<_, Gato>("SELECT * FROM gatos WHERE edad > ? AND nombre = ?")
    .bind(2)
    .bind(nombre_del_usuario)
    .fetch_all(&pool)
    .await?;
```

## Para profundizar

Una consulta parametrizada (*prepared statement*) envía al servidor el texto SQL con marcadores de posición (`?` en SQLite y MySQL, `$1` en Postgres) y, **por separado**, los valores de los parámetros. El motor nunca interpreta los valores como código SQL.

- **Seguridad**: es la defensa principal contra la inyección SQL, porque los datos no pueden alterar la estructura de la consulta.
- **Rendimiento**: el plan de ejecución se puede preparar una vez y reutilizar; `sqlx` mantiene en caché las sentencias preparadas por conexión.
- **Comprobación al compilar**: las macros `sqlx::query!`/`query_as!` validan el SQL y los tipos contra una base de datos real (o la caché offline de `cargo sqlx prepare`) durante la compilación.
- **Límite**: los marcadores solo sustituyen **valores**, no identificadores (nombres de tablas o columnas) ni palabras clave. Para ordenaciones dinámicas se usa una lista blanca o `QueryBuilder`.
