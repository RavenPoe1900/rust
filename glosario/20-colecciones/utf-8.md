# UTF-8

> Lección [20 · Colecciones: Vec, String, HashMap](../../samples/20-colecciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**UTF-8** es la forma en que Rust guarda el texto: cada carácter ocupa entre **1 y 4 bytes**. Las letras sin acento ocupan 1; `ñ` o `á`, 2; un emoji, 4.

Consecuencias prácticas:
- `"año".len()` es **4** (bytes), no 3; para contar caracteres se usa `.chars().count()`.
- `texto[0]` **no compila**, porque un byte puede ser medio carácter; se usa `.chars()`.
- Al cortar un texto (`&texto[0..2]`), las posiciones son en bytes y no pueden caer en mitad de un carácter.

## Ejemplos

```rust
let s = "año";
println!("{}", s.len());              // 4 bytes, no 3
println!("{}", s.chars().count());    // 3 caracteres
let primera = s.chars().next();       // Some('a')
// let c = s[0];  → ERROR: the type `str` cannot be indexed by `{integer}`
```

## Para profundizar

UTF-8 es una codificación de Unicode de longitud variable: cada *code point* ocupa de 1 a 4 bytes. `String` y `str` garantizan en el sistema de tipos que su contenido es siempre UTF-8 válido.

- **Indexación**: `s[i]` no compila porque el índice de un byte no corresponde a un carácter. Los *slices* `&s[a..b]` usan posiciones en **bytes** y hacen panic si no caen en una frontera de carácter.
- **Tres niveles**: `s.bytes()` (bytes `u8`), `s.chars()` (`char`, *Unicode scalar values*) y grafemas, es decir, lo que el usuario percibe como un carácter (por ejemplo, un emoji con modificadores). Los grafemas requieren el crate `unicode-segmentation`.
- **`len()`** devuelve bytes, no caracteres; contar caracteres (`chars().count()`) cuesta O(n).
- **Datos no UTF-8**: para rutas o datos del sistema operativo existen `OsString`/`OsStr` y `PathBuf`; para bytes arbitrarios, `Vec<u8>`. `String::from_utf8` valida, y `from_utf8_lossy` sustituye los bytes inválidos.
