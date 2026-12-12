# Referencia (`&`)

> Lección [17 · Referencias y borrowing](../../samples/17-borrowing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **referencia** es una forma de acceder a un valor **sin ser su dueño**: un **préstamo**. Se crea con `&` delante del valor.

- **`&x`**: presta para **leer**. Puede haber muchas a la vez.
- **`&mut x`**: presta para **modificar**. Solo puede haber una, y la variable tiene que ser `mut`.

Cuando el préstamo termina, el dueño sigue teniendo su valor. Es como prestar un libro: el otro lo lee, te lo devuelve, y sigue siendo tuyo.

## Ejemplos

```rust
fn longitud(s: &String) -> usize { s.len() }   // solo lee
fn gritar(s: &mut String) { s.push('!'); }      // modifica

let mut texto = String::from("hola");
let n = longitud(&texto);   // presto para leer
gritar(&mut texto);         // presto para modificar
println!("{texto} {n}");    // "hola!" 4 — texto sigue siendo mío
```

## Para profundizar

Una referencia es un puntero no nulo, alineado y siempre válido hacia un valor que pertenece a otro. Hay dos tipos:

- **`&T`** (compartida): permite solo lectura, es `Copy` y puede haber cualquier número a la vez.
- **`&mut T`** (exclusiva): permite lectura y escritura, y garantiza que no existe ningún otro acceso a ese valor mientras viva.

- **Garantías estáticas**: una referencia nunca es nula ni colgante, y su validez la acota un *lifetime* comprobado al compilar.
- **Representación**: a `T` con tamaño conocido, la referencia ocupa un puntero; a tipos sin tamaño (`str`, `[T]`, `dyn Trait`), un *fat pointer* (puntero más longitud o vtable).
- **Auto-deref**: el operador `.` desreferencia automáticamente, así que se escribe `r.len()` en lugar de `(*r).len()`.
