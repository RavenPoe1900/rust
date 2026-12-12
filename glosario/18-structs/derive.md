# Derive

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`#[derive(...)]` es un atributo que se pone encima de un struct o enum para que Rust **escriba automáticamente** el código de ciertos comportamientos comunes:

- `Debug`: imprimir con `{:?}`.
- `Clone`: copiar con `.clone()`.
- `PartialEq`: comparar con `==`.
- `Copy`: copiarse solo al asignar, como los números.
- `PartialOrd`: comparar con `<` y `>`.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Punto { x: i32, y: i32 }
```

Solo funciona si todos los campos tienen también ese comportamiento.

## Ejemplos

```rust
#[derive(Debug, Clone, PartialEq)]
struct Punto { x: i32, y: i32 }

let a = Punto { x: 1, y: 2 };
let b = a.clone();           // gracias a Clone
assert!(a == b);             // gracias a PartialEq
println!("{a:?}");           // gracias a Debug
```

## Para profundizar

`#[derive(...)]` solicita al compilador (o a una macro procedural) que genere automáticamente la implementación de un trait a partir de la estructura del tipo, aplicando la operación campo a campo.

- **Traits derivables de `std`**: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` y `Default`.
- **Semántica**: `PartialEq` compara todos los campos; `PartialOrd`/`Ord` ordenan lexicográficamente según el orden de declaración (y por orden de variante en los enums).
- **Restricciones genéricas**: en `struct Caja<T>`, el derive añade `T: Clone` (o el trait correspondiente) a la implementación, aunque no sea estrictamente necesario.
- **Cuándo implementarlo a mano**: si la igualdad o el orden deben ignorar algún campo, o si `Debug` no debe mostrar datos sensibles.
