# Overflow

> Lección [12 · Shadowing, overflow y conversiones](../../samples/12-shadowing-overflow-conversiones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **overflow** ("desbordamiento") ocurre cuando el resultado de una operación **no cabe** en el tipo del número. Por ejemplo, un `u8` llega hasta 255: sumarle 1 a 255 produce overflow.

Qué hace Rust:
- si lo puede ver al compilar, da un **error**;
- si ocurre al ejecutar, en modo debug **detiene el programa** (*panic*); en modo release el número "da la vuelta" (255 + 1 = 0).

Para decidir tú qué pasa, se usan métodos como `checked_add` (avisa), `saturating_add` (se queda en el máximo) o `wrapping_add` (da la vuelta).

## Ejemplos

```rust
let x: u8 = 255;
// let y = x + 1;                  // debug: panic "attempt to add with overflow"
let a = x.checked_add(1);          // None: avisa en vez de fallar
let b = x.wrapping_add(1);         // 0: da la vuelta a propósito
let c = x.saturating_add(1);       // 255: se queda en el máximo
```

## Para profundizar

El *overflow* aritmético ocurre cuando el resultado de una operación entera no cabe en el rango del tipo. Rust lo trata como un error del programa, pero su detección depende del perfil.

- **`dev`**: las operaciones `+`, `-` y `*` provocan *panic* (`attempt to add with overflow`).
- **`release`**: por defecto el resultado se trunca en complemento a dos (*wrapping*) en silencio. Se puede mantener la comprobación con `overflow-checks = true`.
- **API explícita** (independiente del perfil): `checked_*` (devuelve `Option`), `wrapping_*`, `saturating_*` y `overflowing_*` (valor y flag), además de los tipos `Wrapping<T>` y `Saturating<T>`.
- **Conversiones**: `as` trunca sin avisar (`300i32 as u8 == 44`); `u8::try_from(300)` devuelve `Err`.
