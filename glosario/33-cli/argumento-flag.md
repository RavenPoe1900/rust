# Argumento / flag

> Lección [33 · Programas de terminal (CLI) con clap](../../samples/33-cli/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Todas las palabras que se escriben después del nombre de un programa son **argumentos**. Según su forma:

| Tipo | Ejemplo | Qué es |
|---|---|---|
| **posicional** | `Ana` | un valor suelto; se reconoce por su posición |
| **opción** | `--veces 2` o `-n 2` | un nombre y un valor |
| **flag** | `--gritar` | un interruptor sin valor: si está, está activado |

Las opciones y flags suelen tener forma **larga** (`--veces`, dos guiones) y **corta** (`-n`, un guion). Con clap, un campo `bool` se convierte en flag, un `Option<T>` en una opción opcional y un campo sin `#[arg]` en un argumento posicional.

## Ejemplos

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    archivo: String,              // posicional:   programa datos.txt
    #[arg(short, long, default_value_t = 10)]
    lineas: usize,                // opción:       -n 5 / --lineas 5
    #[arg(short, long)]
    verbose: bool,                // flag:         -v / --verbose
}

let args = Args::parse();
```

## Para profundizar

Son las formas de pasar datos a una CLI:

- **Argumento posicional**: se identifica por su posición (`cp origen destino`).
- **Opción**: lleva nombre y valor (`--lineas 5`, `-n 5`, `--lineas=5`).
- **Flag**: opción booleana sin valor (`--verbose`). Puede contarse si se repite (`-vvv`).

- **Con `clap` (derive)**: el tipo del campo define la semántica: `String` es obligatorio, `Option<T>` opcional, `Vec<T>` admite varios valores y `bool` es un flag. `#[arg(...)]` configura `short`, `long`, `default_value_t`, `env = "VAR"` (lee una variable de entorno como respaldo) y `value_parser`.
- **Validación**: `clap` convierte el texto al tipo del campo (`u16`, `PathBuf`, enums con `ValueEnum`) y genera mensajes de error y de ayuda automáticamente.
