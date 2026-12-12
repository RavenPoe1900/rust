# 34 · JSON con serde

> Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p json` · Tests: `cargo test -p json`

<!-- nav -->
[← 33 · Programas de terminal (CLI) con clap](../33-cli/README.md) · [Índice](../../README.md#hoja-de-ruta) · [35 · Smart pointers →](../35-smart-pointers/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es **JSON** y por qué está en todas partes;
- qué significan **serializar** (struct → texto) y **deserializar** (texto → struct);
- cómo **serde** hace las dos cosas con un solo `#[derive]`;
- qué pasa cuando el JSON no tiene la forma esperada, y por qué eso es una ventaja;
- campos opcionales (`Option`), listas (`Vec`) y structs dentro de structs;
- cómo cambiar nombres y comportamientos con los atributos `#[serde(...)]`;
- `Value` y `json!`: trabajar con JSON sin struct.

Conviene haber leído las lecciones [18](../18-structs/README.md) (structs), [19](../19-enums/README.md) (`Option`), [21](../21-errores/README.md) (`Result`), [27](../27-dyn-derive-traits-estandar/README.md) (`#[derive]`) y [33](../33-cli/README.md) (dependencias).

---

## Conceptos desde cero

### 1. Qué es JSON

**JSON** (*JavaScript Object Notation*) es un **formato de texto** para guardar y enviar datos con estructura. Se parece mucho a un objeto de JavaScript:

```json
{
  "nombre": "Teclado",
  "precio": 49.9,
  "stock": 3,
  "colores": ["negro", "blanco"],
  "oferta": null
}
```

Tiene muy pocas piezas:

| JSON | Ejemplo | En Rust se suele convertir en |
|---|---|---|
| texto | `"Teclado"` | `String` |
| número | `49.9`, `3` | `f64`, `u32`, `i64`... |
| booleano | `true`, `false` | `bool` |
| nulo | `null` | `None` de un `Option` |
| lista | `["negro", "blanco"]` | `Vec<...>` |
| objeto | `{ "clave": valor, ... }` | un `struct` (o un `HashMap`) |

**Por qué importa:** es el idioma en el que se comunican casi todas las aplicaciones web. Cuando una app del móvil pide datos a un servidor, o el navegador envía un formulario a una API, lo más probable es que viajen en JSON. En las lecciones de Axum y Loco, todas las peticiones y respuestas serán JSON.

### 2. Serializar y deserializar

Dentro de tu programa los datos viven en structs. Fuera (en la red, en un archivo) viajan como texto. Hace falta convertir en los dos sentidos:

```text
             serializar
  struct  ─────────────────▶  texto JSON
          ◀─────────────────
             deserializar
```

- **Serializar**: convertir un valor de tu programa en texto (o bytes) para enviarlo o guardarlo.
- **Deserializar**: lo contrario, leer el texto y reconstruir el valor.

**Analogía:** es como desmontar un mueble para meterlo en una caja plana (serializar), enviarlo, y volver a montarlo al llegar (deserializar). Las instrucciones de montaje son la forma del struct.

En JS lo haces con `JSON.stringify` y `JSON.parse`. La diferencia es que `JSON.parse` acepta cualquier cosa y te devuelve un objeto sin comprobar; en Rust, deserializar **comprueba** que el texto tiene la forma de tu struct.

### 3. serde: un `derive` y listo

**serde** (de *SERialize* + *DEserialize*) es el crate que hace estas conversiones en Rust. Se usa junto con **serde_json**, que sabe leer y escribir el formato JSON concretamente. Las dependencias:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Con un `#[derive]` en el struct, serde escribe todo el código de conversión por ti (es una macro procedural, como `Parser` de clap en la lección 33):

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Producto {
    nombre: String,
    precio: f64,
    stock: u32,
}
```

- **`Serialize`** = este struct se puede convertir **en** JSON.
- **`Deserialize`** = este struct se puede crear **desde** JSON.

Puedes poner solo uno de los dos si solo necesitas una dirección.

### 4. Struct → JSON: `to_string`

```rust
let p = Producto { nombre: String::from("Teclado"), precio: 49.9, stock: 3 };

let texto = serde_json::to_string(&p).unwrap();
println!("{texto}");

println!("{}", serde_json::to_string_pretty(&p).unwrap());
```

```text
{"nombre":"Teclado","precio":49.9,"stock":3}
{
  "nombre": "Teclado",
  "precio": 49.9,
  "stock": 3
}
```

- `to_string` → JSON compacto, en una línea (lo que se envía por la red).
- `to_string_pretty` → JSON con saltos de línea y sangría (para leerlo una persona).

Los nombres de los campos del struct pasan a ser las claves del JSON. Las dos devuelven un `Result` (lección 21), porque en casos raros serializar puede fallar; por eso el `.unwrap()`.

Si olvidas el `derive`, no compila:

```text
error[E0277]: the trait bound `Producto: serde::Serialize` is not satisfied
    --> src/main.rs:4:35
     |
   4 |     let t = serde_json::to_string(&p).unwrap();
     |             --------------------- ^^ unsatisfied trait bound
```

### 5. JSON → struct: `from_str`

```rust
let entrada = r#"{"nombre": "Ratón", "precio": 19.5, "stock": 10}"#;

let r: Producto = serde_json::from_str(entrada).unwrap();
println!("{:?}", r);
println!("{} cuesta {}", r.nombre, r.precio);
```

```text
Producto { nombre: "Ratón", precio: 19.5, stock: 10 }
Ratón cuesta 19.5
```

- **`let r: Producto`**: hay que decir **en qué tipo** convertir. `from_str` puede crear cualquier tipo deserializable, y Rust lo sabe por la anotación (igual que con `collect` y `parse`).
- **`r#"..."#`** es un **texto crudo** (*raw string*): dentro no hace falta escapar las comillas. Sin él habría que escribir `"{\"nombre\": \"Ratón\", ...}"`.
- Después tienes un `Producto` normal: `r.nombre` es un `String` y `r.precio` un `f64`.

### 6. Deserializar es validar

Aquí está la gran diferencia con `JSON.parse`. Si el texto **no tiene la forma del struct**, `from_str` devuelve un `Err` que explica qué falla y dónde:

```rust
match serde_json::from_str::<Producto>(entrada) {
    Ok(p) => println!("ok: {:?}", p),
    Err(err) => println!("error: {err}"),
}
```

(`from_str::<Producto>` es otra forma de decir el tipo, con el *turbofish* de la lección 26.)

| Entrada | Resultado |
|---|---|
| falta `stock` | ``error: missing field `stock` at line 1 column 36`` |
| `"precio": "barato"` | `error: invalid type: string "barato", expected f64 at line 1 column 39` |
| `"stock": -1` | ``error: invalid value: integer `-1`, expected u32 at line 1 column 48`` |
| una coma de más al final | `error: trailing comma at line 1 column 50` |
| un campo extra `"color": "rojo"` | `ok`: los campos desconocidos se ignoran |

Fíjate en el tercero: `stock` es `u32`, que no admite negativos, y serde lo comprueba solo. **El tipo de cada campo es una regla.** Si `from_str` devuelve `Ok`, el struct es válido: no hace falta comprobar a mano que `precio` es un número.

En JS, `JSON.parse` aceptaría `"precio": "barato"` y el error saltaría mucho después, en otro sitio, al intentar sumar precios.

Las reglas de negocio ("el email debe tener @", "el nombre no puede estar vacío") no las comprueba serde. Se añaden aparte; en Loco se hace con el crate `validator` (lección 43).

### 7. Opcionales, listas y structs dentro de structs

Los tipos de Rust que ya conoces se traducen de forma natural:

```rust
#[derive(Serialize, Deserialize, Debug)]
struct Perfil {
    nombre: String,
    edad: u8,
    telefono: Option<String>,    // puede no estar, o ser null
    etiquetas: Vec<String>,      // una lista JSON
}
```

```rust
let a: Perfil = serde_json::from_str(r#"{"nombre":"Ana","edad":30,"telefono":"600123123","etiquetas":["vip"]}"#).unwrap();
let b: Perfil = serde_json::from_str(r#"{"nombre":"Luis","edad":25,"telefono":null,"etiquetas":[]}"#).unwrap();
let c: Perfil = serde_json::from_str(r#"{"nombre":"Eva","edad":41,"etiquetas":[]}"#).unwrap();
```

```text
Perfil { nombre: "Ana", edad: 30, telefono: Some("600123123"), etiquetas: ["vip"] }
Perfil { nombre: "Luis", edad: 25, telefono: None, etiquetas: [] }
Perfil { nombre: "Eva", edad: 41, telefono: None, etiquetas: [] }
```

Un campo **`Option`** acepta un valor (`Some`), `null` (`None`) o que no esté (`None`). Es la forma de decir "este campo es opcional".

Como `edad` es `u8` (0–255), un 300 se rechaza:

```text
error: invalid value: integer `300`, expected u8 at line 1 column 26
```

**Una lista de objetos** se deserializa en un `Vec` de structs:

```rust
let lista: Vec<Producto> = serde_json::from_str(r#"[
    {"nombre": "A", "precio": 1.0, "stock": 1},
    {"nombre": "B", "precio": 2.0, "stock": 0}
]"#).unwrap();
println!("{} productos, el segundo es {}", lista.len(), lista[1].nombre);
```

```text
2 productos, el segundo es B
```

**Objetos dentro de objetos** = structs dentro de structs (los dos con el `derive`):

```rust
#[derive(Serialize, Deserialize, Debug)]
struct Direccion {
    ciudad: String,
    calle: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Cliente {
    nombre: String,
    direccion: Direccion,
}

let cl: Cliente = serde_json::from_str(r#"{"nombre":"Ana","direccion":{"ciudad":"Madrid","calle":"Sol 1"}}"#).unwrap();
println!("{} vive en {}", cl.nombre, cl.direccion.ciudad);
```

```text
Ana vive en Madrid
```

### 8. Cambiar el comportamiento: `#[serde(...)]`

A veces el JSON no coincide exactamente con tu struct. El caso más habitual: en Rust los campos se escriben en `snake_case` (`cliente_id`), pero muchas APIs usan `camelCase` (`clienteId`). Los **atributos** `#[serde(...)]` ajustan la conversión sin cambiar el struct:

```rust
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]          // todos los campos en camelCase
struct Pedido {
    cliente_id: u32,
    fecha_entrega: String,
    #[serde(skip_serializing)]              // nunca se escribe en el JSON
    nota_interna: String,
}

let pe = Pedido { cliente_id: 7, fecha_entrega: "2026-12-24".into(), nota_interna: "cliente pesado".into() };
println!("{}", serde_json::to_string(&pe).unwrap());
```

```text
{"clienteId":7,"fechaEntrega":"2026-12-24"}
```

Los más usados:

| Atributo | Dónde | Qué hace |
|---|---|---|
| `#[serde(rename_all = "camelCase")]` | struct | cambia el estilo de todos los nombres |
| `#[serde(rename = "otro")]` | campo | cambia el nombre de un campo |
| `#[serde(default)]` | campo | si falta, usa el valor por defecto (`0`, `""`, `false`...) |
| `#[serde(skip_serializing_if = "Option::is_none")]` | campo | no escribe el campo si es `None` |
| `#[serde(skip)]` | campo | lo ignora en las dos direcciones |
| `#[serde(deny_unknown_fields)]` | struct | rechaza campos que no existan en el struct |

Con `deny_unknown_fields`, un campo extra deja de ignorarse:

```text
unknown field `color`, expected `nombre` at line 1 column 21
```

### 9. JSON sin struct: `Value` y `json!`

A veces no conoces la forma del JSON de antemano, o solo necesitas un dato suelto. Para eso está **`serde_json::Value`**, un enum que puede contener **cualquier** JSON:

```rust
let v: serde_json::Value = serde_json::from_str(
    r#"{"usuario": {"nombre": "Ana", "roles": ["admin", "editor"]}}"#
).unwrap();

println!("{}", v["usuario"]["nombre"]);
println!("{}", v["usuario"]["roles"][0]);
println!("{}", v["usuario"]["email"]);           // no existe
println!("{:?}", v["usuario"]["nombre"].as_str()); // sacar el texto
```

```text
"Ana"
"admin"
null
Some("Ana")
```

- Se accede con `["clave"]` en objetos y `[posición]` en listas.
- Si algo no existe, devuelve `null` en vez de hacer panic.
- Para sacar el valor con su tipo: `as_str()`, `as_i64()`, `as_bool()`... que devuelven `Option`.

Y la macro **`json!`** crea un `Value` escribiendo JSON directamente en el código:

```rust
let nuevo = serde_json::json!({ "ok": true, "total": 2, "items": ["a", "b"] });
println!("{nuevo}");
```

```text
{"items":["a","b"],"ok":true,"total":2}
```

**Regla práctica:** usa structs siempre que sepas la forma de los datos (comprobación de tipos, autocompletado, errores claros). Usa `Value` solo para JSON de forma variable o para respuestas rápidas.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p json`:

```text
── básico ──
{"id":1,"nombre":"Ana","activo":true}
{
  "id": 1,
  "nombre": "Ana",
  "activo": true
}
Usuario { id: 1, nombre: "Ana", activo: true }
── intermedio ──
CrearPedidoDto {
    cliente_id: 7,
    productos: [
        Linea {
            sku: "A1",
            cantidad: 2,
        },
    ],
    cupon: None,
    moneda: "USD",
    urgente: false,
}
{"clienteId":7,"productos":[{"sku":"A1","cantidad":2}],"moneda":"USD","esUrgente":false}
error: invalid type: string "siete", expected u32 at line 1 column 22
── avanzado ──
[{"tipo":"efectivo"},{"tipo":"tarjeta","ultimos4":"4242"},{"tipo":"transferencia","banco":"X","referencia":"R1"}]
flatten: {"titulo":"Plan","creado_por":"ana","version":2}
a.b[1] = 20
no existe = null
{"a":{"b":[10,20]},"nuevo":{"lista":[1,2,3],"ok":true}}
Usuario { id: 9, nombre: "Leo", activo: false }
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `Usuario`, `basico()` | `to_string`, `to_string_pretty` y `from_str` (secciones 3–5) |
| 🟡 Intermedio | `CrearPedidoDto`, `Linea`, `intermedio()` | `rename_all`, `rename`, `Option` con `skip_serializing_if`, `default`, un error con línea y columna (secciones 6–8) |
| 🔴 Avanzado | `MetodoPago`, `Documento`, `avanzado()` | Enums en JSON, `flatten`, `Value` y `json!`, `from_value` (sección 9) |

**Del código, lo que no se ha explicado arriba:**
- **DTO** (*Data Transfer Object*): un struct cuyo único trabajo es representar los datos que llegan o salen (aquí, el JSON para crear un pedido). Es el mismo concepto que en NestJS.
- `#[serde(default = "moneda_por_defecto")]`: si falta `moneda`, llama a esa función para obtener el valor (`"USD"`).
- `{pedido:#?}`: `{:#?}` es `{:?}` con saltos de línea y sangría, para structs grandes.
- **Enums en JSON**: `#[serde(tag = "tipo")]` escribe la variante en un campo `"tipo"`, junto a sus datos: `{"tipo":"tarjeta","ultimos4":"4242"}`. Es lo que en TypeScript se llama una *unión discriminada*. Sin `tag`, serde usa otra forma: `{"Tarjeta":{"ultimos4":"4242"}}`.
- `#[serde(flatten)]` mete los campos de `Auditoria` al mismo nivel que `titulo`, en vez de dentro de un objeto `"auditoria": {...}`.
- `serde_json::from_value(...)` convierte un `Value` en un struct, cuando ya sabes su forma.
- `fn main() -> serde_json::Result<()>`: `main` devuelve `Result` (lección 21) para poder usar `?` con las funciones de serde.

## Si vienes de JS/NestJS

| JS / NestJS | Rust (serde) |
|---|---|
| `JSON.stringify(obj)` | `serde_json::to_string(&valor)` |
| `JSON.stringify(obj, null, 2)` | `serde_json::to_string_pretty(&valor)` |
| `JSON.parse(texto)` (sin comprobar nada) | `serde_json::from_str::<Tipo>(texto)` (comprueba la forma) |
| clase DTO + `class-transformer` | `struct` + `#[derive(Deserialize)]` |
| `@Expose({ name: "x" })` | `#[serde(rename = "x")]` |
| `@IsOptional()` | `Option<T>` |
| `@Exclude()` | `#[serde(skip)]` |
| `any` | `serde_json::Value` |

## Errores comunes

| Error | Causa | Solución |
|---|---|---|
| `the trait bound X: Serialize is not satisfied` | Falta el derive | `#[derive(Serialize, Deserialize)]` |
| `cannot find derive macro Serialize` | Falta la *feature* `derive` de serde | `serde = { version = "1", features = ["derive"] }` |
| `type annotations needed` en `from_str` | No se sabe en qué tipo convertir | `let x: Tipo = ...` o `from_str::<Tipo>(...)` |
| `missing field ...` | El JSON no trae un campo obligatorio | Hacerlo `Option<T>` o añadir `#[serde(default)]` |
| `invalid type: string ..., expected u32` | El valor tiene otro tipo | Corregir el JSON, o cambiar el tipo del campo |
| Un campo siempre llega vacío o `None` | El nombre no coincide (`clienteId` frente a `cliente_id`) | `#[serde(rename_all = "camelCase")]` o `rename` |

## Cómo funciona Rust por dentro

**serde separa el *qué* del *cómo*.** `Serialize` y `Deserialize` describen **qué** forma tiene tu tipo (un struct con estos campos, una lista...). Cada formato es un crate aparte que sabe **cómo** escribirlo: `serde_json` para JSON, `serde_yaml` para YAML, `toml` para TOML. Por eso el mismo `derive` sirve para todos: Loco lo usa para leer su configuración en YAML.

**Todo se genera al compilar.** El `derive` escribe código específico para tu struct mientras se compila. Rust no tiene *reflexión* (mirar la forma de un objeto mientras el programa corre, como hace JS), así que todo está decidido antes de ejecutar. Por eso serde_json es de los lectores de JSON más rápidos que existen.

**Deserializar crea datos válidos.** Como cada campo tiene un tipo y la conversión lo comprueba, si `from_str` devuelve `Ok` el struct cumple todas esas reglas. Es la misma idea que clap en la lección 33: validar en la frontera, y dentro del programa trabajar con datos que ya son correctos.

## Resumen

- **JSON** es un formato de texto para datos con estructura: objetos, listas, textos, números, booleanos y `null`.
- **Serializar** = struct → texto; **deserializar** = texto → struct.
- **serde** + **serde_json**: `#[derive(Serialize, Deserialize)]` en el struct y listo.
- `to_string` / `to_string_pretty` para escribir; `from_str` (diciendo el tipo) para leer.
- Deserializar **comprueba** la forma y los tipos; los errores dicen qué falla y en qué línea y columna.
- `Option` = campo opcional o `null`; `Vec` = lista; un struct dentro de otro = objeto dentro de objeto.
- `#[serde(...)]` cambia nombres (`rename_all`, `rename`), valores por defecto (`default`) y qué se escribe (`skip`).
- `Value` y `json!` para JSON sin struct; usa structs siempre que conozcas la forma.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Serialización](../../glosario/34-json/serializacion.md) · [Deserialización](../../glosario/34-json/deserializacion.md) · [serde](../../glosario/34-json/serde.md) · [JSON](../../glosario/34-json/json.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 33 · Programas de terminal (CLI) con clap](../33-cli/README.md) · [Índice](../../README.md#hoja-de-ruta) · [35 · Smart pointers →](../35-smart-pointers/README.md)
<!-- /nav -->
