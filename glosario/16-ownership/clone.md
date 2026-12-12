# Clone

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`.clone()` crea una **copia completa e independiente** de un valor, incluidos sus datos del heap. Después hay dos valores distintos, cada uno con su dueño:

```rust
let a = String::from("hola");
let b = a.clone();   // a y b son textos distintos
```

Se escribe de forma explícita a propósito, porque copiar datos del heap cuesta tiempo y memoria. Úsalo cuando de verdad necesites dos copias; si solo necesitas leer el valor, es mejor **prestarlo** con `&` (lección 17).

## Ejemplos

```rust
let a = String::from("hola");
let b = a.clone();      // duplica el texto en el heap
println!("{a} {b}");    // ok: ambas tienen su propia copia
```

## Para profundizar

`Clone` es el trait de duplicación explícita: `.clone()` crea un valor nuevo e independiente con el mismo contenido. Para tipos con recursos en el heap, implica normalmente una reserva de memoria y la copia profunda de los datos.

- **Explícito a propósito**: en Rust ninguna copia costosa ocurre de forma implícita, así que cada `.clone()` visible en el código es un coste que se puede auditar.
- **No siempre profundo**: `Rc::clone`/`Arc::clone` solo incrementan un contador (por eso se recomienda escribir `Rc::clone(&x)`, que deja clara la intención).
- **Antipatrón**: usar `.clone()` para "callar" al borrow checker. Suele ser mejor pasar referencias o reestructurar la propiedad. `clone_from` reutiliza la memoria del destino cuando es posible.
