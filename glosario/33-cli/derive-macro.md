# Derive macro

> Lección [33 · Programas de terminal (CLI) con clap](../../samples/33-cli/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`#[derive(...)]` encima de un struct o enum le pide al compilador que **escriba código por ti**. Ya lo usaste con `#[derive(Debug, Clone, PartialEq)]`, que implementa esos traits automáticamente.

Los crates también pueden crear sus propios derive. `#[derive(Parser)]` de clap lee tu struct (nombres, tipos y comentarios `///`) y genera todo el código para leer los argumentos de la terminal y mostrar la ayuda:

```rust
#[derive(Parser)]
struct Args {
    /// Nombre de la persona
    nombre: String,
}
```

Funcionan porque son **macros procedurales**: pequeños programas que se ejecutan mientras se compila tu código. Verás muchos más: `Serialize` y `Deserialize` de serde, o los de Loco.

## Ejemplos

```rust
#[derive(clap::Parser, serde::Serialize, Debug)]
struct Config { puerto: u16 }
// clap genera el parseo de argumentos, serde la conversión a JSON
```

## Para profundizar

Una *derive macro* es una macro procedural que se invoca con `#[derive(Nombre)]` sobre un struct o enum. Recibe la definición del tipo como `TokenStream` y genera código adicional, normalmente la implementación de un trait. Puede declarar **atributos auxiliares** (`#[arg(...)]`, `#[serde(...)]`) para configurar la generación.

- **Ejecución**: en tiempo de compilación. El código generado se compila como si lo hubieras escrito tú, sin reflexión en ejecución.
- **Implementación**: vive en un crate especial (`proc-macro = true`) y suele apoyarse en `syn` (parseo) y `quote` (generación).
- **Inspección**: `cargo expand` (crate `cargo-expand`) muestra el código resultante, útil para depurar errores que apuntan a código generado.
- **Coste**: aumentan el tiempo de compilación; por eso muchos crates las ofrecen tras una *feature* (`serde/derive`, `clap/derive`).
