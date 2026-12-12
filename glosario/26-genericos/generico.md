# Genérico

> Lección [26 · Genéricos](../../samples/26-genericos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **genérico** es un **hueco para un tipo**. En vez de escribir una función para `i32`, otra para `f64` y otra para `char`, escribes una sola con un hueco (`T`) y quien la usa decide qué tipo va en él:

```rust
fn primero<T>(lista: &[T]) -> &T {
    &lista[0]
}

primero(&[10, 20]);       // T = i32
primero(&["ana", "luis"]); // T = &str
```

Es como un molde de galletas: el molde es siempre el mismo y la masa cambia. Los structs y enums también pueden ser genéricos: `Vec<T>`, `Option<T>` y `Result<T, E>` lo son. Es lo mismo que los `<T>` de TypeScript.

## Ejemplos

```rust
fn primero<T>(lista: &[T]) -> Option<&T> {
    lista.first()
}

primero(&[1, 2, 3]);          // Some(&1)
primero(&["a", "b"]);         // Some(&"a")

struct Caja<T> { valor: T }   // también structs genéricos
```

## Para profundizar

Los genéricos permiten escribir funciones, tipos e implementaciones parametrizados sobre tipos (`<T>`), lifetimes (`<'a>`) o constantes (`<const N: usize>`). Implementan **polimorfismo paramétrico** con resolución en tiempo de compilación.

- **Acotados por traits**: dentro del código genérico solo se puede usar lo que garantizan los *bounds*. Si `T` no tiene restricciones, solo se puede mover o eliminar.
- **Coste**: ninguno en ejecución, porque se monomorfiza. A cambio, aumentan el tiempo de compilación y el tamaño del binario.
- **Diferencia con TS**: los genéricos de TS se borran (*type erasure*) y no existen en ejecución; en Rust cada instanciación produce código especializado.
- **Inferencia**: los parámetros genéricos casi siempre se deducen de los argumentos; si no, se indican con *turbofish*.
