# CLI

> Lección [33 · Programas de terminal (CLI) con clap](../../samples/33-cli/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **CLI** (*Command Line Interface*, interfaz de línea de comandos) es un programa que se usa **escribiendo en la terminal**, sin ventanas ni botones. `cargo`, `git` y `npm` son CLIs.

Se le dice qué hacer con palabras después de su nombre:

```bash
cli saludar Ana --veces 2 --gritar
```

En Rust, los argumentos se leen con `std::env::args()`, pero lo normal es usar el crate **clap**, que a partir de un struct genera la lectura de argumentos, la ayuda (`--help`) y los mensajes de error.

## Ejemplos

```bash
contador --palabras archivo.txt
```

## Para profundizar

Una CLI (*Command Line Interface*) es un programa que se controla mediante argumentos, variables de entorno y flujos estándar (`stdin`, `stdout`, `stderr`), y que comunica su resultado con un **código de salida** (0 = éxito, distinto de 0 = error).

- **Convenciones POSIX/GNU**: opciones cortas (`-v`) y largas (`--verbose`), `--` para separar opciones de argumentos, `--help` y `--version`.
- **Composición**: la salida útil va a `stdout` (para poder encadenarla con *pipes*) y los diagnósticos a `stderr` (`eprintln!`).
- **En Rust**: `std::env::args()` da acceso a los argumentos en bruto; en la práctica se usa `clap` para parsearlos, validarlos y generar la ayuda. `std::process::exit(code)` termina con un código concreto, aunque sin ejecutar los `drop` pendientes.
