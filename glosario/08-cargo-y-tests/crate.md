# Crate

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **crate** es un bloque de código Rust que se compila de una vez. Puede ser de dos clases:

- un **programa** que se ejecuta (tiene una función `main`);
- una **librería**: código pensado para que otros programas lo usen.

Las librerías que descargas de internet (desde [crates.io](https://crates.io)) también son crates. Son el equivalente a los paquetes de npm: por ejemplo, `serde` para trabajar con JSON o `tokio` para programas que hacen muchas cosas a la vez.

## Ejemplos

```rust
use rand::Rng; // `rand` es un crate externo; `std` también es un crate
```

## Para profundizar

Un *crate* es la unidad mínima de compilación y de distribución en Rust: un árbol de módulos con una raíz (`src/main.rs` o `src/lib.rs`) que `rustc` compila de una vez y produce un binario o una librería.

- **Tipos**: *binary crate* (tiene `fn main`, produce un ejecutable) y *library crate* (expone una API pública para otros crates).
- **Límite de privacidad**: `pub(crate)` hace visible un elemento en todo el crate, pero no fuera de él.
- **Distribución**: los crates publicados en crates.io se versionan con SemVer y se descargan como código fuente, que se compila en tu máquina junto con tu proyecto.
