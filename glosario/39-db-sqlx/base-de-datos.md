# Base de datos

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **base de datos** es un programa especializado en **guardar datos de forma permanente** y **encontrarlos rápido**. Tu aplicación le envía órdenes ("guarda este usuario", "dame los pedidos de hoy") y ella los guarda en disco sin que se corrompan.

Las más comunes son **relacionales**: guardan los datos en **tablas**, como hojas de cálculo, donde cada **fila** es un registro y cada **columna** un dato con su tipo. Se les habla en **SQL**.

Ejemplos: PostgreSQL, MySQL y SQLite. Sin base de datos, al apagar el servidor se perdería todo lo que estaba en memoria.

## Ejemplos

```text
tabla gatos
┌────┬────────┬──────┐
│ id │ nombre │ edad │
├────┼────────┼──────┤
│ 1  │ Michi  │ 3    │
│ 2  │ Tom    │ 5    │
└────┴────────┴──────┘
```

## Para profundizar

Un sistema de gestión de bases de datos (SGBD) almacena datos de forma persistente y ofrece acceso concurrente, consultas declarativas y garantías de integridad. Los relacionales (PostgreSQL, MySQL, SQLite) organizan los datos en tablas con esquema y relaciones mediante claves.

- **ACID**: Atomicidad (una transacción se aplica entera o no se aplica), Consistencia (se respetan las restricciones), Aislamiento (las transacciones concurrentes no se interfieren, según el nivel configurado) y Durabilidad (lo confirmado sobrevive a caídas).
- **Integridad en la BD**: `PRIMARY KEY`, `FOREIGN KEY`, `UNIQUE`, `NOT NULL` y `CHECK` garantizan reglas incluso si hay errores en el código de la aplicación.
- **Índices**: estructuras (normalmente árboles B) que aceleran búsquedas a costa de escrituras más lentas y espacio adicional. `EXPLAIN` muestra si una consulta los usa.
