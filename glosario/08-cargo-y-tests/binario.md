# Binario

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **binario** es el programa ejecutable que se obtiene al compilar: el archivo que haces doble clic o lanzas desde la terminal.

En Rust, un proyecto genera un binario cuando tiene un archivo `src/main.rs` con una función `main`. El resultado queda en `target/debug/` (o `target/release/` si compilas con `--release`).

Lo contrario de un binario es una **librería** (`src/lib.rs`): código que no se ejecuta solo, sino que otros programas usan.

## Ejemplos

```rust
// src/main.rs
fn main() {
    println!("Hola, mundo");
}
```

## Para profundizar

Un *binary crate* compila a un ejecutable con un punto de entrada `fn main()`. Por defecto Rust enlaza estáticamente todo el código Rust (dependencias incluidas) y dinámicamente solo con la librería C del sistema (`libc`), por lo que el binario resultante es prácticamente autónomo.

- **Firma de `main`**: puede devolver `()` o `Result<(), E>` con `E: Debug`; si devuelve `Err`, el proceso termina con código de salida 1 e imprime el error.
- **Varios binarios**: cada archivo en `src/bin/` es un ejecutable distinto; se elige con `cargo run --bin nombre`.
- **Buena práctica**: dejar `main.rs` mínimo (parseo de argumentos, arranque) y la lógica en `lib.rs`, que se puede testear y reutilizar.
