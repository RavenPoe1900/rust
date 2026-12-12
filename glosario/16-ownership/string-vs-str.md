# String vs &str

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Son los dos tipos de texto de Rust:

- **`String`**: texto **propio**, guardado en el heap. Se puede **modificar** y hacer crecer (`push_str`, `push`). Se libera cuando su dueño sale de su ámbito. Se crea con `String::from("...")`, `format!(...)` o `.to_string()`.
- **`&str`**: una **vista de solo lectura** a un texto que vive en otro sitio: escrito en el código (`"hola"`) o dentro de un `String`. No es dueño de nada.

Regla práctica: las funciones que solo **leen** texto reciben `&str`; las que **crean** texto nuevo devuelven `String`.

## Ejemplos

```rust
let literal: &str = "hola";              // vista a texto dentro del binario
let mut propio: String = String::from("hola");
propio.push_str(" mundo");               // String se puede modificar

fn saludar(nombre: &str) -> String {     // acepta &str y &String
    format!("Hola, {nombre}")
}
saludar(&propio);
saludar("Ana");
```

## Para profundizar

`String` y `&str` son dos tipos para texto UTF-8 válido que se diferencian en la **propiedad**:

- **`String`**: buffer propio y redimensionable en el heap (puntero, longitud y capacidad; 24 bytes en 64 bits). Se puede modificar y se libera al hacer drop. Es un `Vec<u8>` con la garantía de contener UTF-8 válido.
- **`&str`**: *fat pointer* prestado (puntero y longitud; 16 bytes) a una secuencia UTF-8 que vive en otro sitio: en el binario (literales, `&'static str`), dentro de un `String` o en cualquier buffer.
- **Conversión**: `&String` se convierte automáticamente en `&str` (*deref coercion*); en sentido contrario hay que reservar memoria (`.to_string()`, `String::from`, `.to_owned()`).
- **Diseño de APIs**: recibir `&str` (o `impl AsRef<str>`), devolver `String` cuando se crea texto nuevo, y `Cow<'_, str>` cuando a veces se presta y a veces se crea.
