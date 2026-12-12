# Bloque `impl`

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un bloque **`impl`** (de *implementation*) es donde se escriben las funciones que pertenecen a un tipo: sus **métodos** y sus **funciones asociadas**.

```rust
impl Rectangulo {
    fn area(&self) -> u32 { self.ancho * self.alto }
}
```

Rust separa los **datos** (el `struct`) del **comportamiento** (el `impl`). Con `impl Trait for Tipo` se implementa además un comportamiento estándar, como `Display`.

## Ejemplos

```rust
impl Gato {
    fn new(nombre: &str) -> Self {
        Gato { nombre: nombre.to_string(), edad: 0 }
    }
    fn maullar(&self) {
        println!("{}: miau", self.nombre);
    }
}
```

## Para profundizar

Un bloque `impl` asocia funciones, constantes y tipos asociados a un tipo. Existen dos formas:

- **`impl Tipo { ... }`** (*inherent impl*): métodos propios del tipo. Solo puede escribirse en el crate que define el tipo.
- **`impl Trait for Tipo { ... }`**: implementación de un trait. Está sujeta a la **regla de coherencia (orphan rule)**: el trait o el tipo deben ser locales a tu crate.

- **Varios bloques**: un tipo puede tener múltiples `impl`, útil para separar implementaciones con restricciones genéricas distintas (`impl<T: Display> Caja<T> { ... }`).
- **`Self`**: dentro del bloque, `Self` es un alias del tipo implementado.
