# `unwrap` / `expect`

> Lección [19 · Enums, Option y match](../../samples/19-enums/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`unwrap()` y `expect("mensaje")` sacan el valor de un `Option` (o de un `Result`, lección 21) **y detienen el programa** si no hay valor (`None` o `Err`).

- `unwrap()` muestra un mensaje genérico: `called Option::unwrap() on a None value`.
- `expect("...")` muestra tu mensaje, que debería explicar por qué se esperaba el valor.

Úsalos solo en tests, en pruebas rápidas o cuando sea imposible que falte el valor. En el resto de casos, trata el caso vacío con `match`, `if let`, `unwrap_or` o `?`.

## Ejemplos

```rust
let n: i32 = "42".parse().unwrap();               // ok: 42
let m: i32 = "abc".parse().unwrap();              // panic: ParseIntError
let puerto = std::env::var("PORT").expect("falta la variable PORT");
```

## Para profundizar

`unwrap()` y `expect(msg)` extraen el valor de un `Some`/`Ok` y provocan un *panic* ante un `None`/`Err`. Son **aserciones**: afirman que el caso de error es imposible en ese punto.

- **`expect` sobre `unwrap`**: el mensaje debe explicar *por qué* se espera el valor (`expect("PORT debe estar definido en .env")`), lo que convierte el panic en un diagnóstico útil.
- **Usos aceptables**: tests, prototipos, invariantes que el programa garantiza (una regex literal que se sabe válida) y la inicialización al arrancar, donde fallar de inmediato es la mejor opción.
- **En código de producción**: se prefiere propagar con `?` o dar un valor alternativo (`unwrap_or`, `unwrap_or_else`, `unwrap_or_default`).
- **Lint**: `clippy::unwrap_used` permite prohibirlos en un proyecto.
