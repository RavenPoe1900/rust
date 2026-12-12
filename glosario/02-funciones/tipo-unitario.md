# Tipo unitario `()`

> Lección [02 · Funciones](../../samples/02-funciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`()` (se lee *unit*) es la forma que tiene Rust de decir **"nada"**.

Es lo que devuelve una función que no devuelve ningún valor útil, como una que solo imprime:

```rust
fn saludar() {          // no pone "->", así que devuelve ()
    println!("hola");
}
```

Lo verás sobre todo en mensajes de error como `expected i32, found ()`, que significa: "esperaba un número, pero esto no devuelve nada". Casi siempre se debe a un `;` de más en la última línea de una función. Es parecido a `void` en otros lenguajes.

## Ejemplos

```rust
fn saludar() {            // equivale a `fn saludar() -> ()`
    println!("hola");
}
let nada: () = saludar();
```

## Para profundizar

`()` (*unit*) es un tipo con un único valor posible, también escrito `()`. Es una tupla de cero elementos, ocupa 0 bytes y representa "no hay información que devolver".

- **Dónde aparece**: es el tipo de retorno implícito de las funciones sin `->`, el valor de los bloques que terminan en `;` y el de las expresiones de asignación.
- **Diferencia con `void`**: `void` en C/TS no es un valor, mientras que `()` sí es un tipo de primera clase: se puede guardar, pasar como genérico (`Result<(), Error>`, `HashMap<K, ()>`) y comparar.
- **No confundir con `!`** (*never*): `()` significa que la función termina sin dato útil; `!` significa que nunca termina normalmente (`panic!`, `loop` infinito, `process::exit`).
