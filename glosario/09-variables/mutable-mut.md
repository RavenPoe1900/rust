# Mutable (`mut`)

> Lección [09 · Variables, mut y const](../../samples/09-variables/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Mutable** significa "que se puede cambiar". Para que una variable lo sea, se añade `mut` al crearla:

```rust
let mut contador = 0;
contador += 1;   // ahora vale 1
```

`mut` permite cambiar el **valor**, pero no el **tipo**: si guardaba un número, solo puede guardar otros números. Hay que pedirlo de forma explícita para que, al leer el código, se vea a simple vista qué variables cambian.

## Ejemplos

```rust
let mut contador = 0;
contador += 1;
contador += 1;
println!("{contador}"); // 2
```

## Para profundizar

`mut` declara que un enlace permite modificar el valor que contiene, incluidos sus campos y elementos. En referencias, `&mut T` es un préstamo **exclusivo** con permiso de escritura.

- **Granularidad**: la mutabilidad es del enlace, no del tipo. No se puede marcar un solo campo como mutable; o lo es toda la variable o ninguna.
- **`mut` en patrones**: `let (mut a, b) = ...` o `fn f(mut x: i32)` hacen mutable solo ese enlace local; no cambia nada para quien llama.
- **Aviso del compilador**: un `mut` innecesario produce el *warning* `variable does not need to be mutable`.
