# Debug / Release

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Son los dos **modos de compilar** un programa:

- **Debug** (`cargo run`): el modo por defecto. Compila rápido y añade comprobaciones extra que ayudan a encontrar errores, pero el programa resultante es más lento. Úsalo mientras desarrollas.
- **Release** (`cargo run --release`): compila más despacio porque **optimiza** el programa, que puede ejecutarse de 10 a 100 veces más rápido. Úsalo para medir el rendimiento o publicar.

El programa de cada modo se guarda en una carpeta distinta: `target/debug/` y `target/release/`.

## Ejemplos

```bash
cargo run              # debug   → target/debug/
cargo run --release    # release → target/release/
```

## Para profundizar

Son los dos perfiles de compilación predefinidos por Cargo, que fijan el compromiso entre velocidad de compilación, depurabilidad y rendimiento.

| | `dev` (por defecto) | `release` (`--release`) |
|---|---|---|
| `opt-level` | 0 | 3 |
| Información de depuración | completa | ninguna |
| `debug_assertions` y comprobación de overflow | activas | desactivadas |
| Salida | `target/debug/` | `target/release/` |

- **Consecuencias**: `debug_assert!` y el *panic* por overflow solo existen en `dev`. Los *benchmarks* y las medidas de rendimiento siempre deben hacerse en `release`.
- **Ajustes habituales**: `lto = true`, `codegen-units = 1` y `strip = true` en `[profile.release]` para binarios más pequeños y rápidos.
