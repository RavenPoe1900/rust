# Retorno implícito

> Lección [02 · Funciones](../../samples/02-funciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **retorno implícito** significa que una función devuelve automáticamente su **última línea**, siempre que esa línea **no** termine en `;`. No hace falta escribir `return`.

```rust
fn doble(n: i32) -> i32 {
    n * 2      // sin ";" → la función devuelve este valor
}
```

`return` solo se usa para salir de la función **antes** de llegar al final. El error más común al empezar es poner `;` en la última línea: entonces la función no devuelve nada y el compilador avisa con `remove this semicolon`.

## Ejemplos

```rust
fn doble(n: i32) -> i32 {
    n * 2          // sin `;` → se devuelve
}

fn doble_mal(n: i32) -> i32 {
    n * 2;         // ERROR: con `;` el bloque vale (), no i32
}
```

## Para profundizar

El valor de un bloque es el de su expresión final cuando no termina en `;` (*tail expression*). Como el cuerpo de una función es un bloque, esa expresión final es el valor de retorno. `return` se reserva para salidas anticipadas (*early return*).

- **Estilo idiomático**: retorno implícito al final y `return` (o `?`) solo para cortar antes.
- **Error típico**: añadir `;` a la última expresión. El bloque pasa a valer `()` y el compilador avisa con `remove this semicolon`.
- **Se aplica a cualquier bloque**: closures, ramas de `if`/`match` y bloques sueltos `{ ... }` usados como inicializadores.
