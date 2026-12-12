# Debug (`{:?}`)

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Debug** es el formato para mostrar un valor **a programadores**, con todos sus detalles. Se usa con `{:?}` (en una línea) o `{:#?}` (en varias líneas, más legible).

Para que un tipo propio lo tenga, se añade `#[derive(Debug)]`. Es la forma más rápida de ver qué hay dentro de un valor mientras programas; para mostrar algo **al usuario final** se usa `{}` con `Display`. `dbg!(valor)` también imprime con formato Debug, e indica el archivo y la línea.

## Ejemplos

```rust
#[derive(Debug)]
struct Gato { nombre: String, edad: u8 }

let g = Gato { nombre: "Michi".into(), edad: 3 };
println!("{g:?}");   // Gato { nombre: "Michi", edad: 3 }
println!("{g:#?}");  // lo mismo, en varias líneas
dbg!(&g);            // [src/main.rs:7:5] &g = Gato { ... }
```

## Para profundizar

`Debug` es el trait de formateo orientado a desarrolladores, usado por `{:?}` y `{:#?}` (formato con sangría). Se diferencia de `Display` (`{}`), pensado para usuarios finales, que **nunca** se deriva y siempre se implementa a mano.

- **Derivado**: muestra el nombre del tipo y todos sus campos de forma recursiva; exige que los campos implementen `Debug`.
- **`dbg!(expr)`**: imprime en *stderr* el archivo, la línea, la expresión y su valor, y **devuelve** el valor, así que se puede insertar en medio de una expresión.
- **Datos sensibles**: para no filtrar contraseñas o tokens en logs, se implementa a mano usando `f.debug_struct("User").field("email", &self.email).finish_non_exhaustive()`.
