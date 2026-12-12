# Compilar

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Compilar** es traducir el código que escribes (texto que entiendes tú) a **código máquina** (instrucciones que entiende el procesador). El resultado es un programa que se puede ejecutar.

Es como traducir un libro antes de publicarlo: la traducción se hace **una vez**, y después cualquiera puede leer el libro traducido sin necesitar al traductor. En Rust, el traductor es el compilador (`rustc`) y normalmente lo pones en marcha con `cargo build` o `cargo run`.

Mientras traduce, el compilador también **revisa** el código y, si encuentra un error, no genera el programa y te dice qué falla y dónde.

## Ejemplos

```bash
cargo build              # compila → target/debug/hola
./target/debug/hola      # ejecuta el binario ya compilado
```

## Para profundizar

Proceso de traducción *ahead-of-time* (AOT) del código fuente a código máquina nativo para una plataforma concreta (*target triple*, p. ej. `x86_64-unknown-linux-gnu`). El resultado es un artefacto autónomo que el sistema operativo ejecuta directamente, sin intérprete ni máquina virtual.

- **Pipeline**: `rustc` analiza el código (AST → HIR → MIR), aplica las comprobaciones estáticas (tipos, *borrow checking*) y delega la generación de código y la optimización en **LLVM**; por último, el *linker* une los objetos en un ejecutable.
- **Unidad de compilación**: el crate. Cargo compila cada crate por separado y reutiliza los resultados (compilación incremental) cuando nada ha cambiado.
- **Contraste con JS/TS**: `tsc` solo transpila a JavaScript, que después interpreta y compila en caliente (JIT) el motor V8. En Rust todo el coste de análisis y optimización se paga antes de ejecutar.
