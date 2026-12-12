# OpenAPI

> Lección [60 · OpenAPI con utoipa](../../loco/lecciones/60-openapi.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**OpenAPI** es un **formato estándar** (JSON o YAML) para describir una API HTTP: qué **rutas** hay, qué datos reciben y qué **respuestas** dan, y la forma (**esquema**) de cada tipo de dato. Lo entienden personas y programas: Swagger UI lo muestra como una página interactiva para probar la API, y otras herramientas generan clientes automáticamente. "Swagger" era su nombre antiguo.

## Ejemplos

```yaml
paths:
  /api/productos/{id}:
    get:
      parameters:
        - name: id
          in: path
          schema: { type: integer }
      responses:
        "200": { description: Producto encontrado }
        "404": { description: No existe }
```

## Para profundizar

La OpenAPI Specification (OAS, versiones 3.0 y 3.1) es un estándar, independiente del lenguaje, para describir APIs HTTP en JSON o YAML: rutas, operaciones, parámetros, cuerpos, respuestas, esquemas de datos (JSON Schema) y mecanismos de seguridad.

- **Usos**: documentación interactiva (Swagger UI, Redoc, Scalar), generación de clientes tipados (`openapi-generator`, `openapi-typescript`), validación de contratos, *mocks* y pruebas de contrato.
- **Enfoques**: *design-first* (se escribe la especificación y se implementa a partir de ella) o *code-first* (se genera desde el código, como hace utoipa). Lo importante es que la especificación nunca se desincronice de la implementación.
- **Componentes reutilizables**: `components/schemas`, `responses`, `parameters` y `securitySchemes` (Bearer, API key, OAuth2).
- **Versionado**: la especificación forma parte del contrato público. Comparar especificaciones entre versiones (`oasdiff`) permite detectar cambios incompatibles en el CI.
