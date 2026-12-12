# Workspace

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **workspace** es un grupo de paquetes (proyectos) que viven juntos y se gestionan a la vez.

Este curso es un workspace: la carpeta raíz tiene un `Cargo.toml` que lista todas las lecciones. Ventajas:

- las librerías se descargan y se compilan **una sola vez** para todos los proyectos;
- puedes ejecutar cualquier lección desde la raíz con `-p nombre`;
- puedes pasar los tests de todo a la vez.

En JavaScript se llama *monorepo*.

## Ejemplos

```toml
# Cargo.toml de la raíz
[workspace]
members = ["samples/*"]
```

```bash
cargo run -p hola-mundo   # ejecuta un paquete concreto del workspace
```

## Para profundizar

Un *workspace* agrupa varios paquetes que se desarrollan juntos bajo un `Cargo.toml` raíz. Comparten un único `Cargo.lock`, el directorio `target/` y, opcionalmente, versiones de dependencias y configuración de perfiles.

- **Ventajas**: resolución única de dependencias (sin versiones duplicadas), artefactos compartidos (cada dependencia se compila una vez) y comandos globales (`cargo test --workspace`).
- **Herencia**: con `[workspace.dependencies]` y `[workspace.package]` los miembros heredan versiones y metadatos con `dep = { workspace = true }`.
- **Equivalente**: un monorepo con *npm/pnpm workspaces* o Nx.
