# Closure

> Lección [29 · Closures](../../samples/29-closures/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **closure** es una **función sin nombre** que se escribe en el sitio donde se usa. Los parámetros van entre barras `| |`:

```rust
let doble = |x| x * 2;
let sumar = |a, b| a + b;
println!("{}", doble(5));   // 10
```

Se usan sobre todo para **pasar un trozo de comportamiento a otra función**: cómo ordenar (`sort_by`), qué filtrar (`filter`), qué hacer con cada elemento (`map`).

A diferencia de una función `fn`, una closure puede usar las variables que tiene alrededor (las **captura**). Es lo mismo que una arrow function de JS: `|x| x * 2` equivale a `(x) => x * 2`.

## Ejemplos

```rust
let doble = |x| x * 2;
let sumar = |a: i32, b: i32| -> i32 { a + b };
println!("{} {}", doble(4), sumar(1, 2)); // 8 3

let iva = 0.21;
let con_iva = |precio: f64| precio * (1.0 + iva); // usa `iva` de fuera
```

## Para profundizar

Una *closure* es una función anónima que puede **capturar** variables de su entorno léxico. El compilador la representa como un struct anónimo con un campo por cada captura, y le implementa uno o varios de los traits `Fn`, `FnMut` y `FnOnce`.

- **Tipo único**: cada closure tiene su propio tipo, que no se puede nombrar. Para almacenarla o devolverla se usan genéricos (`F: Fn(i32) -> i32`), `impl Fn` o `Box<dyn Fn>`.
- **Inferencia**: los tipos de los parámetros y del retorno se infieren, pero se fijan en el primer uso; una misma closure no puede usarse con dos tipos distintos.
- **Coste**: si no captura nada, se convierte en un puntero a función (`fn`). Con genéricos se aplica *inlining*, así que no tiene sobrecoste frente a una función normal.
