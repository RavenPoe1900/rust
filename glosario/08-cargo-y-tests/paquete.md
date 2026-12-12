# Paquete

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **paquete** es un proyecto de Rust: una carpeta con un archivo `Cargo.toml` y el código dentro de `src/`.

El `Cargo.toml` es la ficha del proyecto: su nombre, su versión y las librerías que usa. Es el equivalente al `package.json` de JavaScript.

En este curso, cada lección de `samples/` es un paquete. Por eso se ejecutan por su nombre: `cargo run -p hola-mundo`.

## Ejemplos

```toml
[package]
name = "hola"
version = "0.1.0"
edition = "2021"
```

## Para profundizar

Un *package* es un directorio con un `Cargo.toml` que agrupa uno o varios crates bajo un mismo nombre, versión y conjunto de dependencias. Es la unidad que gestiona y publica Cargo.

- **Restricción**: como máximo **una** librería y cualquier número de binarios (`src/main.rs`, `src/bin/*.rs`).
- **Objetivos adicionales**: `examples/`, `tests/` y `benches/` son crates extra que Cargo descubre por convención.
- **Metadatos**: `edition` fija la edición del lenguaje (2015/2018/2021/2024), que cambia algunas reglas sintácticas sin romper la compatibilidad entre crates.
