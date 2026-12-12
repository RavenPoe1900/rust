# Inyección SQL

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

La **inyección SQL** es un ataque en el que un usuario escribe un texto que **cambia el significado de tu SQL**. Pasa cuando los valores se meten dentro del texto de la consulta:

```rust
format!("SELECT * FROM usuarios WHERE email = '{entrada}'")   // ❌
// si entrada es:  x' OR '1'='1
// queda:          SELECT * FROM usuarios WHERE email = 'x' OR '1'='1'   → devuelve TODOS
```

Con ella se pueden leer datos ajenos, saltarse un login o borrar tablas. Es de los ataques más comunes.

Se evita **siempre** con consultas parametrizadas (`?` + `.bind()`). sqlx 0.9 incluso rechaza al compilar el SQL construido con `format!`.

## Ejemplos

```rust
// MAL: si nombre = "x'; DROP TABLE gatos; --", se borra la tabla
let sql = format!("SELECT * FROM gatos WHERE nombre = '{nombre}'");

// BIEN: el valor viaja aparte y nunca se ejecuta como SQL
sqlx::query("SELECT * FROM gatos WHERE nombre = ?").bind(nombre);
```

## Para profundizar

La inyección SQL es una vulnerabilidad (OWASP A03, *Injection*) que aparece cuando datos no confiables se concatenan en el texto de una consulta, de modo que un atacante puede modificar su estructura: leer datos ajenos, saltarse la autenticación o borrar tablas.

- **Ejemplo clásico**: `' OR '1'='1` en un campo de login convierte la condición en siempre verdadera.
- **Defensas**: consultas parametrizadas (siempre); listas blancas para identificadores dinámicos; el principio de mínimo privilegio en el usuario de la base de datos.
- **En Rust**: el riesgo reaparece si se construye SQL con `format!`. `sqlx::query` con `.bind()`, `QueryBuilder::push_bind` y los ORM parametrizan por defecto.
- **Escapar a mano**: no es una defensa fiable.
