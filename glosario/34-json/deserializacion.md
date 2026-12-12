# Deserialización

> Lección [34 · JSON con serde](../../samples/34-json/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Deserializar** es lo contrario de serializar: **leer texto** (por ejemplo JSON) y reconstruir con él un valor de tu programa.

```rust
let p: Producto = serde_json::from_str(r#"{"nombre":"Ratón","precio":19.5,"stock":10}"#).unwrap();
```

En Rust, deserializar también **comprueba** que el texto tiene la forma del struct: si falta un campo o un valor es de otro tipo, devuelve un error con la línea y la columna (``missing field `stock` ``, `expected u32`). En JS, `JSON.parse` acepta cualquier cosa sin comprobar.

El struct necesita `#[derive(Deserialize)]`.

## Ejemplos

```rust
#[derive(serde::Deserialize, Debug)]
struct Gato { nombre: String, edad: u8 }

let g: Gato = serde_json::from_str(r#"{"nombre":"Michi","edad":3}"#)?;
let mal: Result<Gato, _> = serde_json::from_str(r#"{"nombre":"Michi"}"#);
// Err: missing field `edad`
```

## Para profundizar

La deserialización construye un valor tipado a partir de una representación externa, **validando** a la vez que los datos tienen la forma esperada. Es el equivalente a parsear y validar en un solo paso.

- **Errores precisos**: un campo ausente, un tipo incorrecto o una variante desconocida producen un `Err` con la línea, la columna y la ruta del problema.
- **Campos desconocidos**: se ignoran por defecto; `#[serde(deny_unknown_fields)]` los rechaza.
- **Zero-copy**: con lifetimes (`struct T<'a> { nombre: &'a str }` o `Cow<'a, str>`) se puede apuntar directamente al buffer de entrada, sin copiar.
- **Datos sin esquema**: `serde_json::Value` representa JSON arbitrario cuando no se conoce la estructura, a costa de perder el tipado.
- **Seguridad**: en datos no confiables, conviene limitar el tamaño de la entrada; el tipado estricto impide inyectar campos no previstos.
