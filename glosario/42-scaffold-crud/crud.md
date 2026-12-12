# CRUD

> Lección [42 · CRUD con scaffold](../../loco/lecciones/42-scaffold-crud.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**CRUD** son las iniciales en inglés de las cuatro operaciones básicas sobre datos: *Create* (crear), *Read* (leer), *Update* (modificar) y *Delete* (borrar). En una API se corresponden con los métodos HTTP `POST`, `GET`, `PUT`/`PATCH` y `DELETE`, sobre rutas como `/api/mascotas` (todas) y `/api/mascotas/1` (una).

## Ejemplos

```text
POST   /api/mascotas        → Create   (crear)
GET    /api/mascotas        → Read     (listar)
GET    /api/mascotas/{id}   → Read     (ver una)
PUT    /api/mascotas/{id}   → Update   (actualizar)
DELETE /api/mascotas/{id}   → Delete   (borrar)
```

## Para profundizar

CRUD (*Create, Read, Update, Delete*) son las cuatro operaciones fundamentales de la persistencia. En una API REST se corresponden con métodos HTTP sobre un recurso, siguiendo la semántica de la RFC 9110:

| Operación | HTTP | Éxito típico |
|---|---|---|
| Create | `POST /recursos` | `201 Created` y `Location` |
| Read (lista) | `GET /recursos` | `200` (paginada) |
| Read (uno) | `GET /recursos/{id}` | `200` / `404` |
| Update | `PUT` (completo) o `PATCH` (parcial) `/recursos/{id}` | `200` / `204` |
| Delete | `DELETE /recursos/{id}` | `204` |

- **Aspectos que el CRUD básico no cubre**: paginación, filtros y ordenación en los listados; concurrencia optimista (versión o `ETag`) en las actualizaciones; borrado lógico (*soft delete*); y autorización por recurso.
