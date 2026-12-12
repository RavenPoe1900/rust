# Subcomando

> Lección [33 · Programas de terminal (CLI) con clap](../../samples/33-cli/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **subcomando** es una palabra que elige **qué acción** hace un programa, cada una con sus propios argumentos: en `git commit -m "x"` y `git push`, `commit` y `push` son subcomandos.

Con clap se describen con un **enum**, una variante por subcomando, y se tratan con `match`:

```rust
#[derive(Subcommand)]
enum Comando {
    Saludar { nombre: String },
    Convertir { valor: f64 },
}
```

Un subcomando puede tener a su vez subcomandos (`cli tareas agregar`).

## Ejemplos

```rust
#[derive(clap::Subcommand)]
enum Comando {
    Agregar { texto: String },   // tareas agregar "comprar pan"
    Listar,                      // tareas listar
    Borrar { id: u32 },          // tareas borrar 3
}
```

## Para profundizar

Un subcomando es una acción con nombre dentro de una CLI, con sus propios argumentos y su propia ayuda (`git commit -m`, `cargo build --release`). Organiza herramientas con varias operaciones bajo un único ejecutable.

- **Modelado en clap**: un `enum` con `#[derive(Subcommand)]`, donde cada variante es un subcomando y sus campos son los argumentos. El struct principal lo incluye con `#[command(subcommand)]`.
- **Despacho**: un `match` exhaustivo sobre el enum garantiza al compilar que todos los subcomandos están implementados.
- **Opciones globales**: `#[arg(global = true)]` hace que una opción del comando principal esté disponible en todos los subcomandos.
- **Anidamiento**: los subcomandos pueden tener a su vez subcomandos (`cargo loco generate model`).
