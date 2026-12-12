# Expresión

> Lección [02 · Funciones](../../samples/02-funciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **expresión** es un trozo de código que **produce un valor**.

- `2 + 3` produce `5`.
- `sumar(1, 2)` produce `3`.
- `"hola"` produce el texto `"hola"`.

En Rust casi todo es una expresión, incluso un `if` o un bloque entre llaves. Por eso puedes escribir `let tipo = if n > 0 { "positivo" } else { "negativo" };`: el `if` produce un valor que se guarda en la variable.

## Ejemplos

```rust
let x = 2 + 3;                         // expresión aritmética
let y = { let a = 10; a * 2 };         // un bloque vale su última expresión: 20
let z = if x > 4 { "grande" } else { "pequeño" };
```

## Para profundizar

Una expresión es una construcción que se evalúa a un valor con un tipo. Rust es un lenguaje **orientado a expresiones**: bloques, `if`, `match`, `loop` e incluso las asignaciones son expresiones con tipo.

- **Consecuencia práctica**: se pueden componer estructuras de control como valores (`let x = match ... { }`), sin variables temporales ni operador ternario.
- **Tipo de las ramas**: en `if`/`match` todas las ramas deben tener el mismo tipo. Una rama que nunca termina (`return`, `panic!`, `continue`) tiene tipo `!` (*never*), que encaja con cualquier otro.
- **Asignación**: `x = 5` es una expresión de tipo `()`, por eso no se puede encadenar como en C o JS (`a = b = 5`).
