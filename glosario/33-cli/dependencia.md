# Dependencia

> Lección [33 · Programas de terminal (CLI) con clap](../../samples/33-cli/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **dependencia** es un crate escrito por otras personas que tu proyecto usa. Se declara en la sección `[dependencies]` del `Cargo.toml`:

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

O desde la terminal: `cargo add clap --features derive`. Al compilar, Cargo la descarga de [crates.io](https://crates.io) (el equivalente de npm) y la compila con tu código. La versión exacta queda guardada en `Cargo.lock`.

Las *features* activan partes opcionales del crate; así solo compilas lo que usas.

## Ejemplos

```bash
cargo add clap --features derive
```

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

## Para profundizar

Una dependencia es un crate externo declarado en `Cargo.toml` con un requisito de versión SemVer. Cargo resuelve el grafo completo, lo fija en `Cargo.lock` y compila cada dependencia desde el código fuente.

- **Requisitos de versión**: `"1.2"` equivale a `^1.2` (acepta `>=1.2.0, <2.0.0`). También existen `"=1.2.3"`, `"~1.2"` y rangos explícitos.
- **Secciones**: `[dependencies]`, `[dev-dependencies]` (solo para tests y ejemplos) y `[build-dependencies]` (para `build.rs`).
- **Features**: banderas de compilación condicional que activan partes opcionales del crate (`features = ["derive"]`); `default-features = false` desactiva las de por defecto. Las *features* se **unifican**: si dos dependencias piden *features* distintas del mismo crate, se compila con la unión de ambas.
- **Otras fuentes**: `git = "..."`, `path = "../x"` y registros privados.
- **Auditoría**: `cargo tree` muestra el grafo; `cargo audit` y `cargo deny` revisan vulnerabilidades y licencias.
