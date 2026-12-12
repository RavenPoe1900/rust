# JSON

> Lección [34 · JSON con serde](../../samples/34-json/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**JSON** (*JavaScript Object Notation*) es un **formato de texto** para guardar y enviar datos con estructura. Es el idioma con el que se comunican casi todas las aplicaciones web: APIs, apps móviles, navegadores.

```json
{ "nombre": "Teclado", "precio": 49.9, "colores": ["negro"], "oferta": null }
```

Tiene objetos (`{ }`), listas (`[ ]`), textos, números, booleanos y `null`. En Rust, un objeto JSON se suele convertir en un `struct`, una lista en un `Vec`, y `null` en el `None` de un `Option`.

## Ejemplos

```json
{
  "nombre": "Michi",
  "edad": 3,
  "vacunas": ["rabia", "triple"],
  "chip": null
}
```

## Para profundizar

JSON (*JavaScript Object Notation*, RFC 8259) es un formato de texto para datos estructurados con seis tipos: objeto, array, string, número, booleano y `null`. Es el formato dominante en APIs HTTP.

- **Correspondencia con Rust**: objeto ↔ struct o `HashMap<String, T>`; array ↔ `Vec<T>`; `null` ↔ `None`; número ↔ `i64`/`u64`/`f64`.
- **Limitaciones**: no tiene fechas (se usan strings ISO 8601), ni binarios (base64), ni enteros de más de 2^53 con garantías en JavaScript (los IDs grandes conviene enviarlos como string), ni comentarios.
- **En Rust**: `serde_json::to_string`/`from_str`, la macro `json!({...})` para construir valores ad hoc y `serde_json::Value` para datos dinámicos.
