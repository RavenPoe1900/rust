# Fixture

> Lección [45 · Seeds y fixtures](../../loco/lecciones/45-seeds-fixtures.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **fixture** es un archivo con **datos de ejemplo fijos** para cargar en la base de datos: en Loco, un YAML por tabla en `src/fixtures/`, donde cada elemento de la lista es una fila con todas sus columnas. Sirve para que todos (personas y tests) partan siempre de los mismos datos.

## Ejemplos

```yaml
# src/fixtures/productos.yaml
- id: 1
  nombre: Teclado
  precio: 45
- id: 2
  nombre: Ratón
  precio: 20
```

## Para profundizar

Un *fixture* es un archivo declarativo con datos de prueba que representa filas de una tabla. En Loco son archivos YAML en `src/fixtures/<tabla>.yaml`, con una lista de mapas cuyas claves coinciden con las columnas.

- **Carga**: `db::seed::<entidad::ActiveModel>(db, ruta)` deserializa cada entrada con serde en el `ActiveModel` y la inserta. Si una columna no existe o el tipo no coincide, falla con un error descriptivo.
- **Determinismo**: los IDs fijos permiten que los tests hagan referencia a registros conocidos (`/api/productos/1`).
- **Mantenimiento**: deben evolucionar con el esquema; una migración que añade una columna `NOT NULL` sin valor por defecto rompe los fixtures existentes.
