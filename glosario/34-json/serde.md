# serde

> Lección [34 · JSON con serde](../../samples/34-json/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**serde** (de *SERialize* + *DEserialize*) es el crate de Rust para convertir datos a texto y desde texto. Con un `derive` en el struct, escribe todo el código de conversión por ti:

```rust
#[derive(Serialize, Deserialize)]
struct Producto {
    nombre: String,
    precio: f64,
}
```

serde describe la forma de los datos, y otros crates se encargan de cada formato: `serde_json` (JSON), `serde_yaml` (YAML), `toml`... El mismo `derive` sirve para todos. Axum y Loco lo usan para leer las peticiones y escribir las respuestas.

## Ejemplos

```rust
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Usuario {
    nombre_completo: String,       // en JSON: "nombreCompleto"
    #[serde(default)]
    activo: bool,                  // si falta, false
    #[serde(skip_serializing_if = "Option::is_none")]
    telefono: Option<String>,      // no aparece si es None
}
```

## Para profundizar

`serde` (*SERialize/DEserialize*) es el framework de serialización estándar de facto en Rust. Separa la descripción de los datos (traits `Serialize`/`Deserialize`, normalmente derivados) de los formatos concretos, implementados en crates independientes (`serde_json`, `serde_yaml`, `toml`, `bincode`, `rmp-serde`...).

- **Atributos de contenedor**: `rename_all = "camelCase"`, `deny_unknown_fields`, `tag = "..."`, `default`.
- **Atributos de campo**: `rename`, `default`, `skip`, `skip_serializing_if`, `flatten`, `with = "modulo"` (serialización personalizada, por ejemplo de fechas).
- **Ecosistema**: casi todos los crates relevantes (`chrono`, `uuid`, `url`, `sea-orm`, `axum`...) ofrecen soporte de serde, a menudo tras la *feature* `serde`.
- **Implementación manual**: para formatos poco habituales se implementan `Serialize` o `Visitor` a mano, aunque rara vez es necesario.
