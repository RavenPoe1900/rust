# Scaffold

> Lección [42 · CRUD con scaffold](../../loco/lecciones/42-scaffold-crud.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **scaffold** (andamio) es un generador que crea de una vez todo lo necesario para un recurso: migración, modelo, DTOs, controller con las rutas CRUD y tests. En Loco: `cargo loco generate scaffold mascota nombre:string! --no-auth`. Es el `nest g resource` de NestJS. El código generado es normal: se puede modificar libremente.

## Ejemplos

```bash
cargo loco generate scaffold mascota nombre:string especie:string edad:int --api
# crea: migración, model, controller con 5 rutas, tests y lo registra en app.rs
```

## Para profundizar

El scaffold es el generador de más alto nivel: a partir de un nombre de recurso y una lista de campos genera **toda la pila vertical**: la migración, el modelo, el controller con las operaciones CRUD, los tests y su registro en la aplicación.

- **Variantes en Loco**: `--api` (JSON), `--html` (vistas Tera) y `--htmx`.
- **Propósito**: acelerar el arranque de recursos convencionales y enseñar la estructura idiomática del framework.
- **Limitaciones**: el código generado no incluye autorización, validaciones de negocio, paginación ni filtrado avanzado; hay que añadirlos.
- **Flujo recomendado**: generar → revisar el diff → aplicar la migración (`db migrate`) → ejecutar los tests → adaptar.
