# Cargo

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Cargo** es la herramienta que gestiona los proyectos de Rust. Con ella:

- creas proyectos nuevos (`cargo new`);
- compilas (`cargo build`) y ejecutas (`cargo run`) tu programa;
- pasas los tests (`cargo test`);
- añades librerías hechas por otras personas (`cargo add`).

Se instala junto con Rust. Si vienes de JavaScript, hace el trabajo de `npm`, `tsc` y `jest` juntos. La configuración de cada proyecto está en su archivo `Cargo.toml`.

## Ejemplos

```bash
cargo new hola     # como `npm init`
cargo run          # compila y ejecuta
cargo test         # pasa los tests
cargo add serde    # como `npm install serde`
```

## Para profundizar

Cargo es el *build system* y gestor de paquetes oficial de Rust. Resuelve el grafo de dependencias, las descarga del registro (crates.io), orquesta las invocaciones a `rustc` y ofrece los comandos de ciclo de vida del proyecto.

- **Manifiesto y lockfile**: `Cargo.toml` declara el paquete y sus dependencias con rangos SemVer; `Cargo.lock` fija las versiones exactas para que las compilaciones sean reproducibles (como `package.json` y `package-lock.json`).
- **Comandos principales**: `build`, `run`, `test`, `check` (solo verificación, mucho más rápido que `build`), `clippy` (linter), `fmt` (formateador), `doc`, `add`.
- **Perfiles**: `dev` y `release` se configuran en `[profile.*]` (nivel de optimización, información de depuración, LTO...).
