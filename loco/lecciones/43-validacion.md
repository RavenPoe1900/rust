# 43 · Validación de peticiones

> Código de la lección: [tienda/src/controllers/productos.rs](../tienda/src/controllers/productos.rs) (`CrearProducto` y el handler `crear`)
> Probar (con el servidor arrancado):
> `curl -X POST localhost:5150/api/productos -H 'content-type: application/json' -d '{"nombre":"x","precio":-1,"stock":1}'`

<!-- nav -->
[← 42 · CRUD con scaffold](42-scaffold-crud.md) · [Índice](../../README.md#hoja-de-ruta) · [44 · Autenticación con JWT →](44-auth-jwt.md)
<!-- /nav -->

## Qué vas a aprender

- qué es **validar** y por qué no basta con que el JSON tenga la forma correcta;
- cómo poner **reglas** en un DTO con `#[derive(Validate)]` y `#[validate(...)]`;
- las reglas más usadas: `length`, `range`, `email`, `url`, `custom`;
- cómo validar **a mano** con `.validate()` y leer los errores;
- los extractores de Loco que validan solos: **`JsonValidateWithMessage`** y compañía;
- la diferencia entre un **400** (datos que no cumplen las reglas) y un **422** (JSON que no encaja).

Usa lo visto en las lecciones [34](../../samples/34-json/README.md) (serde), [38](../../samples/38-api-axum/README.md) (extractores) y [42](42-scaffold-crud.md) (DTOs de entrada).

---

## Conceptos desde cero

### 1. Deserializar no es validar

En la lección 42, el scaffold aceptaba este JSON sin quejarse:

```json
{"nombre": "x", "precio": -1, "stock": 99999}
```

Tiene la **forma** correcta: tres campos con los tipos que pide el struct. serde lo convierte sin problema. Pero los **valores** no tienen sentido: un nombre de una letra, un precio negativo, un stock imposible.

**Validar** es comprobar que los datos cumplen las **reglas del negocio** antes de usarlos. Son dos pasos distintos:

| Paso | Qué comprueba | Lo hace | Si falla |
|---|---|---|---|
| **Deserializar** | la **forma**: campos que existen, tipos correctos | serde | `422` |
| **Validar** | los **valores**: longitudes, rangos, formatos | `validator` | `400` |

**Analogía:** un formulario en papel. Deserializar es comprobar que cada casilla tiene algo escrito en el formato pedido (en "edad" hay un número). Validar es comprobar que tiene sentido (la edad no es 250).

**Regla de oro:** **todo lo que llega del exterior se valida en el servidor.** Aunque el frontend ya valide, cualquiera puede enviar peticiones con `curl` saltándose el frontend.

### 2. Reglas en el struct: `#[derive(Validate)]`

El crate **`validator`** permite escribir las reglas **encima de cada campo**. Es el DTO de crear producto:

```rust
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CrearProducto {
    #[validate(length(min = 2, max = 60, message = "el nombre debe tener entre 2 y 60 caracteres"))]
    pub nombre: String,
    #[validate(range(min = 0, message = "el precio no puede ser negativo"))]
    pub precio: i64,
    #[validate(range(min = 0, max = 10000, message = "el stock debe estar entre 0 y 10000"))]
    pub stock: i64,
}
```

- **`#[derive(Validate)]`** genera un método `.validate()` para el struct (igual que `#[derive(Debug)]` genera el código para imprimirlo).
- Cada **`#[validate(...)]`** es una regla para el campo de debajo.
- **`message = "..."`** es el texto que verá quien hizo la petición. Si no lo pones, el error solo lleva un código (`"length"`, `"range"`).

### 3. Las reglas más usadas

| Regla | Para | Ejemplo | Falla si... |
|---|---|---|---|
| `length(min, max)` | texto (`String`) o listas (`Vec`) | `length(min = 2, max = 60)` | tiene menos de 2 o más de 60 caracteres/elementos |
| `range(min, max)` | números | `range(min = 18, max = 120)` | el número está fuera del rango |
| `email` | texto | `email` | no tiene forma de email |
| `url` | texto | `url` | no es una URL |
| `custom(function = "...")` | cualquier cosa | `custom(function = "sin_espacios")` | tu función devuelve error |
| `nested` | un struct dentro de otro | `nested` | el struct interior no es válido |

Puedes poner `min` solo, `max` solo o los dos. Si el campo es `Option<...>`, la regla se aplica **solo si viene** (`None` es válido).

**Una regla propia** con `custom`: una función que recibe el valor y devuelve `Ok(())` o un `ValidationError`.

```rust
use validator::ValidationError;

fn sin_espacios(u: &str) -> Result<(), ValidationError> {
    if u.contains(' ') {
        return Err(ValidationError::new("sin_espacios")
            .with_message("el usuario no puede tener espacios".into()));
    }
    Ok(())
}
```

`ValidationError::new("sin_espacios")` le pone un **código** (para programas) y `with_message` un **mensaje** (para personas).

### 4. Validar a mano con `.validate()`

`.validate()` devuelve `Ok(())` si todo cumple, o `Err(errores)` con **todos** los fallos (no solo el primero). Este ejemplo, fuera de Loco, junta todas las reglas anteriores:

```rust
#[derive(Debug, Deserialize, Validate)]
struct Registro {
    #[validate(length(min = 2, message = "nombre demasiado corto"))]
    nombre: String,
    #[validate(email(message = "email no válido"))]
    email: String,
    #[validate(range(min = 18, max = 120))]
    edad: u32,
    #[validate(custom(function = "sin_espacios"))]
    usuario: String,
    #[validate(length(min = 1, max = 3))]
    etiquetas: Vec<String>,
    #[validate(url)]
    web: Option<String>,
}

fn main() {
    let ok = Registro {
        nombre: "Ana".into(), email: "ana@correo.com".into(), edad: 30,
        usuario: "ana".into(), etiquetas: vec!["a".into()], web: None,
    };
    println!("ok → {:?}", ok.validate());

    let mal = Registro {
        nombre: "A".into(), email: "ana-arroba".into(), edad: 15,
        usuario: "ana p".into(), etiquetas: vec![], web: Some("no es url".into()),
    };
    if let Err(e) = mal.validate() {
        for (campo, errores) in e.field_errors() {
            for err in errores {
                println!("{campo}: {} ({})", err.message.as_deref().unwrap_or("-"), err.code);
            }
        }
    }
}
```

```text
ok → Ok(())
nombre: nombre demasiado corto (length)
web: - (url)
etiquetas: - (length)
edad: - (range)
email: email no válido (email)
usuario: el usuario no puede tener espacios (sin_espacios)
```

- `field_errors()` agrupa los errores **por campo**: cada campo puede tener varios.
- `err.message` es `Option`: los campos sin `message = "..."` muestran `-` aquí.
- El **orden** de los campos puede variar de una ejecución a otra (se guardan en un `HashMap`).

### 5. En Loco: un extractor que valida solo

Llamar a `.validate()` en cada handler sería fácil de olvidar. Loco tiene **extractores** que deserializan **y** validan antes de llamar al handler:

```rust
pub async fn crear(
    State(ctx): State<AppContext>,
    JsonValidateWithMessage(dto): JsonValidateWithMessage<CrearProducto>,
) -> Result<Response> {
    // aquí `dto` YA es válido
    let nuevo = ActiveModel {
        nombre: Set(dto.nombre),
        precio: Set(dto.precio),
        stock: Set(dto.stock),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await?;
    // ...
}
```

Comparado con la lección 42, solo cambia `Json<...>` por **`JsonValidateWithMessage<...>`**. Lo que ocurre con cada petición:

```text
petición ──▶ 1. ¿el JSON encaja en CrearProducto? ── no ──▶ 422 {"error":"Bad Request"}
                     │ sí
                     ▼
             2. ¿dto.validate() es Ok? ────────────── no ──▶ 400 {"errors": {...por campo...}}
                     │ sí
                     ▼
             3. se ejecuta tu handler con `dto` válido
```

Las respuestas reales:

```text
$ curl -X POST localhost:5150/api/productos -H 'content-type: application/json' \
       -d '{"nombre":"x","precio":-1,"stock":1}'
{"errors":{
  "nombre":[{"code":"length","message":"el nombre debe tener entre 2 y 60 caracteres","params":{"max":60,"min":2,"value":"x"}}],
  "precio":[{"code":"range","message":"el precio no puede ser negativo","params":{"min":0,"value":-1}}]
}}   [400]

$ curl ... -d '{"nombre":"x","precio":5,"stock":99999}'
{"errors":{
  "nombre":[{"code":"length", ...}],
  "stock":[{"code":"range","message":"el stock debe estar entre 0 y 10000","params":{"max":10000,"min":0,"value":99999}}]
}}   [400]

$ curl ... -d '{"nombre":"Mouse","precio":"caro","stock":1}'
{"error":"Bad Request"}   [422]

$ curl ... -d '{"precio":5,"stock":1}'
{"error":"Bad Request"}   [422]
```

Los dos primeros pasan la deserialización y fallan en las reglas: **400** con **todos** los errores, agrupados por campo, con su mensaje y los parámetros de la regla (`min`, `max`, el valor recibido). Un frontend puede mostrar cada mensaje junto a su casilla. Los dos últimos fallan antes (un tipo equivocado y un campo que falta): **422** genérico.

### 6. La familia de extractores

| Extractor | Lee los datos de... | Si la validación falla |
|---|---|---|
| **`JsonValidateWithMessage<T>`** | el cuerpo JSON | `400` con los errores por campo |
| `JsonValidate<T>` | el cuerpo JSON | `400 {"error":"Bad Request"}`, sin detalle |
| `FormValidateWithMessage<T>` / `FormValidate<T>` | un formulario HTML | igual que los de JSON |
| `QueryValidateWithMessage<T>` / `QueryValidate<T>` | la URL (`?page=...`) | igual que los de JSON |

La versión **sin detalle** sirve cuando no quieres revelar qué regla falló (por ejemplo, en un login no quieres decir "la contraseña es demasiado corta"). Para una API normal, usa la versión **`WithMessage`**: es la que permite al cliente corregir los datos.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer `CrearProducto` en [controllers/productos.rs](../tienda/src/controllers/productos.rs) y lanzar el `curl` con datos malos | `#[derive(Validate)]`, `length`, `range` y la respuesta 400 (secciones 2 y 5) |
| 🟡 Intermedio | Cambiar los `message = "..."` o añadir una regla, y volver a probar | Mensajes propios y el resto de reglas (sección 3) |
| 🔴 Avanzado | Cambiar `JsonValidateWithMessage` por `JsonValidate` en `crear` y comparar la respuesta | Errores con y sin detalle (sección 6) |

**Del código, lo que no se ha explicado arriba:**
- `CrearProducto` también deriva `utoipa::ToSchema`, que lo describe en la documentación OpenAPI (lección 60).
- El resto de `crear` (borrar el cache, avisar por Turbo Streams) se explica en las lecciones 52 y 55.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `class-validator` | crate `validator` |
| `@Length(2, 60)` | `#[validate(length(min = 2, max = 60))]` |
| `@Min(0) @Max(10000)` | `#[validate(range(min = 0, max = 10000))]` |
| `@IsEmail()` / `@IsUrl()` | `#[validate(email)]` / `#[validate(url)]` |
| `@ValidateNested()` | `#[validate(nested)]` |
| `@IsOptional()` | un campo `Option<T>` |
| `ValidationPipe` global | el extractor `JsonValidateWithMessage<T>` en cada handler |
| error 400 con `message: [...]` | 400 con `{"errors": {"campo": [...]}}` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| Se guardan datos absurdos (precio `-1`) | El handler usa `Json<T>` en vez de un extractor que valida | `JsonValidateWithMessage<T>` |
| `Unknown field: lenght. Did you mean length?` (al compilar) | Regla mal escrita | Corregir el nombre (el compilador lo sugiere) |
| `no method named validate found for struct X` | Falta `#[derive(Validate)]` | Añadirlo (y `use validator::Validate;`) |
| El error no trae `message` | No se puso `message = "..."` en la regla | Añadirlo; si no, solo llega el `code` |
| `422` en vez de `400` | El JSON no encaja (tipo equivocado o falta un campo): ni siquiera se llegó a validar | Revisar los tipos del JSON |
| `400 {"error":"Bad Request"}` sin detalle | Se usa `JsonValidate` | Cambiar a `JsonValidateWithMessage` |

```text
error: Unknown field: `lenght`. Did you mean `length`?
 --> examples/ej_leccion.rs:4:16
  |
4 |     #[validate(lenght(min = 2))]
  |                ^^^^^^
```

```text
error[E0599]: no method named `validate` found for struct `B` in the current scope
 --> examples/ej_leccion.rs:3:57
  |
2 | struct B { nombre: String }
  | -------- method `validate` not found for this struct
```

## Cómo funciona por dentro

**`#[derive(Validate)]` es una macro de procedimiento.** Al compilar, lee los atributos `#[validate(...)]` y escribe por ti un método `validate()` con un `if` por regla, que va acumulando los errores en un mapa `campo → lista de errores`. No hay nada que se compruebe "por reflexión" en tiempo de ejecución: es código normal generado. Por eso una regla mal escrita es un error de compilación.

**El extractor hace dos pasos antes de tu handler.** Un extractor de axum (lección 38) es un tipo que sabe construirse a partir de la petición. `JsonValidateWithMessage<T>` primero deserializa el cuerpo con serde y después llama a `validate()`. Si cualquiera de los dos falla, devuelve el error como respuesta y **tu handler no se ejecuta**. Si se ejecuta, el DTO **ya es válido**: el tipo lo garantiza.

**Validar en la entrada, no en la base de datos.** La base de datos también puede rechazar datos (`NOT NULL`, lección 41), pero sus errores son técnicos y llegan tarde. Validar en el DTO da mensajes claros y evita trabajo inútil.

## Resumen

- **Deserializar** comprueba la forma (serde, 422); **validar** comprueba los valores (`validator`, 400).
- **Todo lo que llega de fuera se valida en el servidor.**
- `#[derive(Validate)]` + `#[validate(length(...))]`, `range`, `email`, `url`, `custom`, `nested`; `message = "..."` para el texto del error.
- `.validate()` devuelve **todos** los errores, agrupados por campo.
- En Loco, **`JsonValidateWithMessage<T>`** deserializa y valida antes del handler; si falla, responde 400 con el detalle por campo.
- Hay versiones para formularios (`FormValidate...`) y para la URL (`QueryValidate...`), con o sin detalle.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[DTO](../../glosario/43-validacion/dto.md) · [Validación](../../glosario/43-validacion/validacion.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 42 · CRUD con scaffold](42-scaffold-crud.md) · [Índice](../../README.md#hoja-de-ruta) · [44 · Autenticación con JWT →](44-auth-jwt.md)
<!-- /nav -->
