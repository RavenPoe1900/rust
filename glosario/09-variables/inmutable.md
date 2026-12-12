# Inmutable

> Lección [09 · Variables, mut y const](../../samples/09-variables/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Inmutable** significa "que no se puede cambiar". En Rust, las variables son inmutables por defecto: si escribes `let x = 5;`, `x` valdrá 5 para siempre en esa parte del código, y si intentas cambiarla el compilador da error.

Sirve para que el código sea más fácil de entender: si un valor no cambia, no tienes que buscar si alguien lo modificó más abajo. En JavaScript sería como usar siempre `const`.

## Ejemplos

```rust
let x = 5;
x = 6; // ERROR: cannot assign twice to immutable variable `x`
```

## Para profundizar

La inmutabilidad es la propiedad de un enlace o una referencia de no permitir modificaciones a través de él. En Rust es el valor por defecto tanto para variables (`let`) como para referencias (`&T`).

- **Inmutabilidad profunda**: a diferencia de `const` en JS (que solo impide reasignar, pero deja mutar el objeto), una variable sin `mut` tampoco permite modificar sus campos ni los elementos que contiene.
- **Ventajas**: razonamiento local (el valor no cambia a tus espaldas) y la base de las garantías de concurrencia (compartir `&T` entre hilos es seguro).
- **Excepción controlada**: la *mutabilidad interior* (`Cell`, `RefCell`, `Mutex`) permite mutar a través de `&T` con comprobaciones adicionales.
