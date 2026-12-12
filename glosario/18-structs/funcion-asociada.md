# Función asociada

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **función asociada** es una función dentro de un `impl` que **no recibe `self`**: pertenece al tipo, pero no trabaja sobre una instancia concreta. Se llama con `::`: `Tipo::funcion()`.

Su uso más común es **crear instancias**: `Rectangulo::new(10, 5)`, `String::from("hola")`. Por convención el "constructor" se llama `new`. Equivale a un método `static` de TypeScript.

## Ejemplos

```rust
let michi = Gato::new("Michi");     // función asociada
let s = String::from("hola");       // otra: String::from
```

## Para profundizar

Una función asociada es una función declarada en un bloque `impl` que **no** recibe un receptor `self`. Pertenece al tipo y se invoca con la ruta `Tipo::funcion(...)`. Es el equivalente a un método `static`.

- **Constructores**: Rust no tiene constructores especiales. Por convención se usa `new` y variantes con nombre (`with_capacity`, `from_parts`, `try_new` devolviendo `Result`).
- **Validación**: combinada con campos privados, garantiza que solo se puedan crear valores válidos (*parse, don't validate*).
- **Traits**: también existen en traits (`Default::default()`, `From::from(x)`), y se pueden invocar con sintaxis totalmente cualificada: `<Tipo as Trait>::funcion()`.
