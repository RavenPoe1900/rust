# Serialización

> Lección [34 · JSON con serde](../../samples/34-json/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Serializar** es convertir un valor de tu programa (un struct, una lista...) en **texto o bytes** para enviarlo por la red o guardarlo en un archivo. Es como desmontar un mueble para meterlo en una caja.

```rust
let texto = serde_json::to_string(&producto).unwrap();
// {"nombre":"Teclado","precio":49.9,"stock":3}
```

El struct necesita `#[derive(Serialize)]`. En JS es `JSON.stringify`.

## Ejemplos

```rust
#[derive(serde::Serialize)]
struct Gato { nombre: String, edad: u8 }

let g = Gato { nombre: "Michi".into(), edad: 3 };
let json = serde_json::to_string(&g)?; // {"nombre":"Michi","edad":3}
```

## Para profundizar

La serialización convierte un valor en memoria en una representación externa (JSON, YAML, MessagePack, bincode...) que se puede almacenar o transmitir. Con `serde`, un tipo describe **cómo** se recorren sus datos (`Serialize`) y cada formato decide **cómo** se escriben.

- **Modelo de datos intermedio**: `serde` define unos 29 tipos abstractos (struct, seq, map, enum...). Cualquier tipo `Serialize` funciona con cualquier formato, sin código específico.
- **Enums**: por defecto se *etiquetan externamente* (`{"Variante": {...}}`); se ajusta con `#[serde(tag = "type")]`, `untagged` o `tag + content`.
- **Rendimiento**: se genera código especializado al compilar, sin reflexión. `serde_json::to_writer` escribe directamente en un `io::Write` sin crear un `String` intermedio.
