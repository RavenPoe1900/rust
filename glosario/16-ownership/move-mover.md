# Move (mover)

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **move** (mover) es **pasar la propiedad** de un valor a otra variable o a una función. Después del move, la variable original **ya no se puede usar**.

```rust
let a = String::from("hola");
let b = a;          // la propiedad pasa a b
// println!("{a}"); // error: a ya no es dueña
```

Ocurre al asignar (`let b = a`), al pasar un valor a una función y al devolverlo. Rust lo hace así para que nunca haya dos dueños del mismo dato, porque los dos intentarían liberarlo. Los tipos simples como los números no se mueven: se copian (ver *Copy*).

## Ejemplos

```rust
let a = String::from("hola");
let b = a;              // el texto se MUEVE a b
// println!("{a}");     // ERROR: borrow of moved value: `a`

fn consumir(s: String) {}
consumir(b);            // b se mueve a la función
// println!("{b}");     // ERROR: b ya no es dueña
```

## Para profundizar

Un *move* es la transferencia de propiedad de un valor a otro enlace, a un parámetro de función, a un campo o a una closure. En ejecución es una copia bit a bit (*memcpy*) del valor superficial (en un `String`: puntero, longitud y capacidad); el contenido del heap **no** se duplica.

- **Invalidación estática**: el enlace de origen queda "movido" y el compilador rechaza cualquier uso posterior (`E0382: borrow of moved value`). Así nunca hay dos dueños del mismo buffer.
- **Moves parciales**: se puede mover un campo concreto de un struct; el resto sigue siendo usable, pero no el struct completo.
- **Cuándo ocurre**: asignación, paso por valor, retorno, `for x in coleccion` y closures `move`. Los tipos `Copy` se copian en lugar de moverse.
- **Coste**: un move nunca ejecuta código de usuario, a diferencia de los constructores de copia o movimiento de C++.
