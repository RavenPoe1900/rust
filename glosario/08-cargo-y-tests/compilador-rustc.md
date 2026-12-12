# Compilador (rustc)

> Lección [08 · Cargo y tests](../../samples/08-cargo-y-tests/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **compilador** es el programa que compila tu código. El de Rust se llama `rustc`.

Hace dos trabajos:
1. **Revisar** que el código sea correcto: que los tipos encajen, que las funciones reciban los argumentos que piden, que no haya errores de memoria...
2. **Traducir** el código a un programa ejecutable.

Casi nunca lo usarás directamente: Cargo lo llama por ti. Lo que sí verás a menudo son sus **mensajes de error**, que indican el archivo, la línea, qué esperaba y muchas veces cómo arreglarlo. Léelos enteros: son la mejor ayuda que tienes.

## Ejemplos

```text
error[E0308]: mismatched types
 --> src/main.rs:2:18
  |
2 |     let x: i32 = "hola";
  |            ---   ^^^^^^ expected `i32`, found `&str`
```

## Para profundizar

`rustc` es el compilador de referencia de Rust. Además de generar código, actúa como verificador formal de un conjunto de propiedades: tipado estático fuerte, seguridad de memoria (*ownership*, préstamos y *lifetimes*) y ausencia de *data races* en código seguro.

- **Fases relevantes**: *parsing* → expansión de macros → resolución de nombres → inferencia y comprobación de tipos (HIR) → *borrow checking* (MIR) → monomorfización → LLVM IR → código objeto.
- **Diagnósticos**: cada error tiene un código (`E0308`, `E0382`...) que se puede consultar con `rustc --explain E0382`.
- **Uso real**: rara vez se invoca a mano. Cargo lo llama con los *flags* adecuados (edición, *features*, perfil, dependencias).
