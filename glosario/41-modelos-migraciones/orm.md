# ORM

> Lección [41 · Modelos y migraciones con SeaORM](../../loco/lecciones/41-modelos-migraciones.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **ORM** (*Object-Relational Mapping*) es una librería que traduce entre las **tablas** de la base de datos y los **structs** de tu código. Describes la tabla una vez con un struct, y el ORM escribe el SQL por ti: tú llamas a métodos como `find()` o `insert()` y él genera el `SELECT` o el `INSERT`.

Ventajas: menos código repetido y los nombres de columna se comprueban al compilar. Inconveniente: en consultas muy complejas, a veces es mejor escribir el SQL a mano.

## Ejemplos

```rust
// SQL a mano:  SELECT * FROM productos WHERE precio < 100
// Con el ORM:
let baratos = productos::Entity::find()
    .filter(productos::Column::Precio.lt(100))
    .all(&ctx.db)
    .await?;
```

## Para profundizar

Un ORM (*Object-Relational Mapper*) es una capa que establece la correspondencia entre las tablas relacionales y los tipos del lenguaje: genera SQL a partir de operaciones tipadas y convierte las filas en structs.

- **Ventajas**: consultas verificadas por el compilador, menos código repetitivo en el CRUD, portabilidad entre motores y gestión de relaciones.
- **Desventajas**: *impedance mismatch* (los modelos de objetos y relacional no encajan del todo), SQL generado poco eficiente en consultas complejas y el riesgo de **N+1 consultas** al recorrer relaciones de forma ingenua.
- **Criterio**: usar el ORM para el CRUD y las consultas simples, y SQL directo (que SeaORM permite con `Statement`/`FromQueryResult`) para informes y consultas críticas. Revisar el SQL generado con el log de consultas.
