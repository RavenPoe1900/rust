# 60 · OpenAPI con utoipa

> Código de la lección: [tienda/src/controllers/openapi.rs](../tienda/src/controllers/openapi.rs) · atributos `#[utoipa::path]` y `ToSchema` en [tienda/src/controllers/productos.rs](../tienda/src/controllers/productos.rs)
> Probar (con el servidor arrancado): `curl localhost:5150/api/openapi.json` y pegar el resultado en https://editor.swagger.io

<!-- nav -->
[← 59 · WebSockets (con axum)](59-websockets.md) · [Índice](../../README.md#hoja-de-ruta) · [61 · Proyecto final →](61-proyecto-final.md)
<!-- /nav -->

## Qué vas a aprender

- qué es **documentar una API** y qué es **OpenAPI** (y Swagger);
- cómo es un documento OpenAPI: **rutas**, **respuestas** y **esquemas**;
- cómo **utoipa** lo genera a partir del código: `#[derive(ToSchema)]`, `#[utoipa::path]` y `#[derive(OpenApi)]`;
- cómo añadir descripciones, ejemplos y límites (`#[schema(...)]`);
- qué **no** detecta solo (por ejemplo, las reglas de validación);
- cómo servir el documento desde la app y verlo como Swagger UI.

Usa lo visto en las lecciones [42](42-scaffold-crud.md) (DTOs), [43](43-validacion.md) (validación) y [27](../../samples/27-dyn-derive-traits-estandar/README.md) (derive y traits).

---

## Conceptos desde cero

### 1. Documentar una API

Quien use tu API (el equipo de frontend, otra empresa, tú dentro de seis meses) necesita saber **qué rutas hay**, **qué enviar** y **qué recibirá**. Explicarlo en un documento de texto tiene un problema: el código cambia y el documento se queda viejo.

**OpenAPI** es un **formato estándar** (en JSON o YAML) para describir una API HTTP de forma que lo entiendan **personas y programas**. A partir de él, otras herramientas pueden:
- mostrar una **página interactiva** para leer y probar la API (**Swagger UI**);
- **generar clientes** (por ejemplo, funciones TypeScript para el frontend) automáticamente;
- comprobar que las peticiones y respuestas cumplen el contrato.

**Swagger** era el nombre antiguo del formato; hoy se llama OpenAPI, y "Swagger" se usa sobre todo para las herramientas (Swagger UI, Swagger Editor).

**Analogía:** la carta de un restaurante. Dice qué platos hay, qué llevan y cuánto cuestan, sin tener que preguntar al cocinero. Si la carta la imprime la propia cocina cada mañana con lo que realmente prepara, nunca está desactualizada: eso es lo que hace utoipa.

### 2. Cómo es un documento OpenAPI

El documento real que genera la tienda (resumido):

```json
{
  "openapi": "3.1.0",
  "info": { "title": "Tienda API", "description": "API de ejemplo del curso de Rust + Loco", "version": "0.1.0" },
  "paths": {
    "/api/productos": {
      "get": {
        "summary": "Lista los productos (cacheado).",
        "responses": {
          "200": { "content": { "application/json": { "schema": {
            "type": "array", "items": { "$ref": "#/components/schemas/ProductoDto" } } } } }
        }
      },
      "post": {
        "summary": "Crea un producto (valida el cuerpo).",
        "requestBody": { "content": { "application/json": { "schema": { "$ref": "#/components/schemas/CrearProducto" } } }, "required": true },
        "responses": {
          "201": { "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ProductoDto" } } } },
          "400": { "description": "validación fallida" }
        }
      }
    }
  },
  "components": {
    "schemas": {
      "CrearProducto": {
        "type": "object",
        "required": ["nombre", "precio", "stock"],
        "properties": {
          "nombre": { "type": "string" },
          "precio": { "type": "integer", "format": "int64" },
          "stock":  { "type": "integer", "format": "int64" }
        }
      },
      "ProductoDto": { "...": "igual, con id" }
    }
  }
}
```

Tres partes:

| Parte | Qué describe |
|---|---|
| **`info`** | la API en general: título, descripción, versión |
| **`paths`** | cada **ruta** y **método**: qué cuerpo recibe (`requestBody`) y qué **respuestas** puede dar, por código de estado |
| **`components.schemas`** | la **forma** de cada tipo de dato (un **esquema**): sus campos, sus tipos y cuáles son obligatorios |

`"$ref": "#/components/schemas/ProductoDto"` significa "aquí va un `ProductoDto`, descrito más abajo": así cada tipo se describe una sola vez.

### 3. utoipa: el documento sale del código

Loco no trae OpenAPI integrado; este proyecto usa el crate **utoipa** (`utoipa = "6"` en `Cargo.toml`). utoipa genera el documento **al compilar**, a partir de tus tipos y de unas anotaciones. Tres piezas:

**1. `#[derive(ToSchema)]` en los DTOs** → los esquemas. utoipa lee los campos y sus tipos:

```rust
#[derive(Debug, Deserialize, Validate, utoipa::ToSchema)]
pub struct CrearProducto {
    pub nombre: String,      // → "type": "string"
    pub precio: i64,         // → "type": "integer", "format": "int64"
    pub stock: i64,
}
```

Los campos que no son `Option` salen en `required`.

**2. `#[utoipa::path(...)]` en los handlers** → las rutas. Lo que no se puede deducir del código (la ruta, el método, los códigos de estado) se declara aquí:

```rust
/// Lista los productos (cacheado).
#[utoipa::path(get, path = "/api/productos", responses((status = 200, body = Vec<ProductoDto>)))]
pub async fn listar(...) -> Result<Response> { ... }

/// Crea un producto (valida el cuerpo).
#[utoipa::path(post, path = "/api/productos", request_body = CrearProducto,
    responses((status = 201, body = ProductoDto), (status = 400, description = "validación fallida")))]
pub async fn crear(...) -> Result<Response> { ... }
```

El **comentario de documentación** `///` encima del handler se convierte en el `summary` de la ruta.

**3. `#[derive(OpenApi)]`** → el documento completo, que reúne rutas y esquemas. [`openapi.rs`](../tienda/src/controllers/openapi.rs):

```rust
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "Tienda API", description = "API de ejemplo del curso de Rust + Loco"),
    paths(productos::listar, productos::crear),
    components(schemas(productos::ProductoDto, productos::CrearProducto))
)]
pub struct ApiDoc;

async fn spec() -> Result<Response> {
    format::json(ApiDoc::openapi())          // el documento, como JSON
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api").add("/openapi.json", get(spec))
}
```

`ApiDoc::openapi()` devuelve el documento y la ruta `/api/openapi.json` lo sirve.

### 4. Más detalle en los esquemas

Este ejemplo (ejecutado) muestra cómo utoipa traduce varias cosas:

```rust
/// Una mascota de la tienda.
#[derive(Serialize, Deserialize, ToSchema)]
struct Mascota {
    /// Identificador único.
    id: i64,
    #[schema(min_length = 2, max_length = 30, example = "Michi")]
    nombre: String,
    especie: Especie,
    apodo: Option<String>,
    #[schema(minimum = 0, maximum = 40)]
    edad: u8,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum Especie { Perro, Gato, Pez }
```

```json
"Especie": { "type": "string", "enum": ["perro", "gato", "pez"] },
"Mascota": {
  "type": "object",
  "description": "Una mascota de la tienda.",
  "required": ["id", "nombre", "especie", "edad"],
  "properties": {
    "apodo":   { "type": ["string", "null"] },
    "edad":    { "type": "integer", "format": "int32", "maximum": 40, "minimum": 0 },
    "especie": { "$ref": "#/components/schemas/Especie" },
    "id":      { "type": "integer", "format": "int64", "description": "Identificador único." },
    "nombre":  { "type": "string", "example": "Michi", "maxLength": 30, "minLength": 2 }
  }
}
```

| En Rust | En OpenAPI |
|---|---|
| comentario `///` en el struct o en un campo | `description` |
| `Option<String>` | no está en `required` y admite `null` |
| un `enum` sin datos | `"enum": [...]`, respetando `#[serde(rename_all)]` |
| `#[schema(min_length, max_length)]` | `minLength`, `maxLength` |
| `#[schema(minimum, maximum)]` | `minimum`, `maximum` |
| `#[schema(example = ...)]` | `example` (Swagger UI lo usa para rellenar el formulario) |

### 5. Lo que utoipa no sabe

utoipa lee los **tipos**, no las reglas de `validator` (lección 43). `CrearProducto` tiene `#[validate(length(min = 2, max = 60))]` en `nombre`, pero el esquema generado dice solo `"type": "string"`: **las reglas de validación no aparecen**. Si quieres que el documento las muestre, hay que repetirlas con `#[schema(min_length = 2, max_length = 60)]` (y cuidar que coincidan).

Tampoco comprueba que `#[utoipa::path]` diga la verdad: si escribes `path = "/api/producto"` (sin `s`), el documento tendrá esa ruta aunque la real sea otra. Lo único que sí comprueba el compilador es que los tipos usados tengan esquema:

```rust
struct SinEsquema { x: i32 }        // sin #[derive(ToSchema)]

#[derive(OpenApi)]
#[openapi(components(schemas(SinEsquema)))]
struct Doc;
```

```text
error[E0277]: the trait bound `SinEsquema: ToSchema` is not satisfied
 --> examples/ej_leccion.rs:4:30
  |
4 | #[openapi(components(schemas(SinEsquema)))]
  |                              ^^^^^^^^^^ unsatisfied trait bound
```

Por eso conviene un **test** como `l42_openapi` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs), que comprueba que las rutas y los esquemas importantes están en el documento.

### 6. Verlo como Swagger UI

El JSON es para programas. Para leerlo cómodamente:
- **Sin instalar nada**: copiar la salida de `curl localhost:5150/api/openapi.json` y pegarla en **https://editor.swagger.io**. Se ve cada ruta, sus esquemas, y un formulario para probarla.
- **Desde la propia app**: el crate `utoipa-swagger-ui` sirve la página de Swagger UI en una ruta (por ejemplo `/docs`). No se añadió a este proyecto por espacio en disco.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | `curl localhost:5150/api/openapi.json` y pegarlo en editor.swagger.io | El documento y sus tres partes (secciones 1, 2 y 6) |
| 🟡 Intermedio | Leer `#[utoipa::path]` y `ToSchema` en [productos.rs](../tienda/src/controllers/productos.rs) y [openapi.rs](../tienda/src/controllers/openapi.rs) | Cómo se genera (sección 3) |
| 🔴 Avanzado | Añadir `#[schema(min_length = 2, max_length = 60)]` a `CrearProducto.nombre` y documentar las rutas de mascotas | Detalle de esquemas y lo que no se detecta (secciones 4 y 5) |

**Del código, lo que no se ha explicado arriba:**
- `"license": {"name": ""}` y `"version": "0.1.0"` los rellena utoipa con los datos de `Cargo.toml` del paquete.
- `"operationId": "listar"` es el nombre de la función; los generadores de clientes lo usan como nombre del método.
- `"tags": ["productos"]` agrupa las rutas en Swagger UI; utoipa usa el nombre del módulo.

## Si vienes de NestJS

| `@nestjs/swagger` | utoipa |
|---|---|
| `@ApiProperty()` en cada campo | `#[derive(ToSchema)]` en el struct (lee todos los campos) |
| `@ApiProperty({ minLength: 2, example: 'Michi' })` | `#[schema(min_length = 2, example = "Michi")]` |
| `@ApiResponse({ status: 201, type: ProductoDto })` | `responses((status = 201, body = ProductoDto))` |
| `@ApiBody({ type: CrearProducto })` | `request_body = CrearProducto` |
| `SwaggerModule.createDocument(app, config)` | `#[derive(OpenApi)]` + `ApiDoc::openapi()` |
| `SwaggerModule.setup('docs', app, doc)` | `utoipa-swagger-ui` |
| generado al arrancar, leyendo decoradores | generado **al compilar**, con macros |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `the trait bound X: ToSchema is not satisfied` | Un tipo usado en el documento no deriva `ToSchema` | `#[derive(utoipa::ToSchema)]` |
| Una ruta no aparece en el documento | No está en `paths(...)` de `#[openapi]` | Añadirla |
| Un esquema no aparece | No está en `components(schemas(...))` ni lo usa ninguna ruta listada | Añadirlo |
| El documento dice una ruta que no existe | `path = "..."` mal escrito en `#[utoipa::path]` | Corregirlo; un test lo detecta |
| Las reglas de validación no salen en el esquema | utoipa no lee `#[validate]` | Repetirlas con `#[schema(...)]` |
| Un campo opcional sale como obligatorio | No es `Option<T>` | Usar `Option<T>` |

## Cómo funciona por dentro

**Macros que leen tu código.** `#[derive(ToSchema)]` es una macro de procedimiento (como `Serialize`): al compilar, recorre los campos del struct y escribe por ti el código que construye su esquema. `#[utoipa::path]` genera, junto al handler, un tipo oculto con la descripción de la ruta. `#[derive(OpenApi)]` junta todo en una función `openapi()`.

**Siempre en sintonía con los tipos.** Como el esquema se genera desde el struct, si añades un campo a `ProductoDto` el documento cambia en la siguiente compilación, sin tocar nada más. Lo que se escribe a mano en `#[utoipa::path]` (rutas, códigos) sí puede quedarse desactualizado: ahí ayudan los tests.

**Un documento en memoria.** `ApiDoc::openapi()` construye la estructura del documento en memoria (sin leer archivos) y `format::json` la serializa. Es barato, aunque podría guardarse en un `static` si se pidiera muy a menudo.

## Resumen

- **OpenAPI** es un formato estándar para describir una API: **rutas** (`paths`), **respuestas** y **esquemas** de datos (`components.schemas`). Swagger UI lo muestra como una página interactiva.
- **utoipa** lo genera **al compilar** desde el código:
  - **`#[derive(ToSchema)]`** en los DTOs → esquemas;
  - **`#[utoipa::path(método, path = ..., request_body = ..., responses(...))]`** en los handlers → rutas;
  - **`#[derive(OpenApi)]`** con `paths(...)` y `components(schemas(...))` → el documento, servido en `/api/openapi.json`.
- Comentarios `///` → descripciones; `Option` → no obligatorio; `#[schema(...)]` → límites y ejemplos.
- utoipa **no** lee las reglas de `#[validate]` ni comprueba que las rutas declaradas existan: repítelas con `#[schema]` y usa un test.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[OpenAPI](../../glosario/60-openapi/openapi.md) · [utoipa](../../glosario/60-openapi/utoipa.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 59 · WebSockets (con axum)](59-websockets.md) · [Índice](../../README.md#hoja-de-ruta) · [61 · Proyecto final →](61-proyecto-final.md)
<!-- /nav -->
