# SQL

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**SQL** (*Structured Query Language*) es el **lenguaje para dar órdenes a una base de datos** relacional. Cinco órdenes cubren casi todo:

```sql
CREATE TABLE usuarios (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);
INSERT INTO usuarios (nombre) VALUES ('Ana');
SELECT id, nombre FROM usuarios WHERE id = 1;
UPDATE usuarios SET nombre = 'Ana María' WHERE id = 1;
DELETE FROM usuarios WHERE id = 1;
```

`CREATE TABLE` define una tabla, `INSERT` añade filas, `SELECT` las consulta, `UPDATE` las cambia y `DELETE` las borra. `WHERE` filtra a qué filas afecta. Los valores que vienen del usuario nunca se escriben dentro del texto: van como parámetros (`?`).

## Ejemplos

```sql
CREATE TABLE gatos (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL, edad INTEGER);
INSERT INTO gatos (nombre, edad) VALUES ('Michi', 3);
SELECT nombre FROM gatos WHERE edad > 2 ORDER BY nombre;
UPDATE gatos SET edad = 4 WHERE id = 1;
DELETE FROM gatos WHERE id = 1;
```

## Para profundizar

SQL (*Structured Query Language*) es el lenguaje declarativo para definir y manipular datos relacionales: describe **qué** datos se quieren, y el planificador del SGBD decide **cómo** obtenerlos.

- **Sublenguajes**: DDL (`CREATE`, `ALTER`, `DROP`: definen el esquema), DML (`SELECT`, `INSERT`, `UPDATE`, `DELETE`: manipulan datos) y TCL (`BEGIN`, `COMMIT`, `ROLLBACK`: controlan transacciones).
- **Conceptos clave**: `JOIN` (combinar tablas), `GROUP BY` con agregados, subconsultas, CTE (`WITH`) y `RETURNING` (devolver las filas afectadas, disponible en Postgres y SQLite).
- **Dialectos**: cada motor tiene extensiones y diferencias (tipos, marcadores de parámetro `?` o `$1`, funciones de fecha). Los ORM y `sqlx` abstraen solo una parte.
- **`NULL`**: lógica de tres valores. `NULL = NULL` no es verdadero; se usa `IS NULL`.
