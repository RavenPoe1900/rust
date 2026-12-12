# Bucle

> Lección [14 · Bucles y rangos](../../samples/14-bucles-rangos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **bucle** repite un bloque de código. Rust tiene tres:

- **`loop`**: repite sin fin hasta que lo paras con `break`. Puede devolver un valor (`break valor`).
- **`while`**: repite **mientras** una condición sea verdadera.
- **`for`**: repite **una vez por cada elemento** de una lista o de un rango. Es el más usado porque no se puede salir de la lista.

Dentro de cualquiera de ellos, `continue` salta a la siguiente repetición y `break` termina el bucle.

## Ejemplos

```rust
let mut i = 0;
let resultado = loop {
    i += 1;
    if i == 3 { break i * 10; } // loop devuelve 30
};

while i > 0 { i -= 1; }

for nombre in ["Ana", "Luis"] {
    println!("Hola, {nombre}");
}
```

## Para profundizar

Rust ofrece tres construcciones de iteración, todas ellas expresiones:

- **`loop`**: bucle incondicional. Es el único que puede devolver un valor con `break valor`. Su tipo es `!` si no contiene ningún `break`, y el compilador sabe que el código posterior es inalcanzable.
- **`while cond`** / **`while let patrón = expr`**: se repite mientras la condición sea cierta o el patrón encaje (útil para consumir pilas, colas o `rx.recv()`). Siempre vale `()`.
- **`for patrón in expr`**: azúcar sintáctico sobre `IntoIterator`. `for x in v` consume `v`; `for x in &v` itera por referencia; `for x in &mut v`, por referencia mutable.
- **Rendimiento**: iterar con `for` sobre un iterador evita las comprobaciones de límites que sí haría un `while i < v.len() { v[i] }`.
