# Struct

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **struct** es un **tipo que defines tú** para agrupar varios datos relacionados bajo un mismo nombre. Cada dato se llama **campo** y tiene nombre y tipo.

```rust
struct Usuario {
    nombre: String,
    edad: u8,
}
```

Es como una ficha o formulario: la definición es la plantilla y cada valor concreto (una **instancia**) es una ficha rellena: `Usuario { nombre: String::from("Ana"), edad: 30 }`. Equivale a una `class` de TypeScript con solo propiedades; el comportamiento se añade aparte con `impl`.

## Ejemplos

```rust
struct Gato {
    nombre: String,
    edad: u8,
}

let michi = Gato { nombre: String::from("Michi"), edad: 3 };
```

## Para profundizar

Un `struct` es un tipo producto nominal definido por el usuario que agrupa campos con nombre y tipo. Es el bloque básico para modelar datos del dominio; el comportamiento se añade aparte en bloques `impl` y mediante traits.

- **Variantes**: con campos con nombre (`struct P { x: f64 }`), *tuple struct* (`struct Metros(f64)`, útil para *newtypes*) y *unit struct* (`struct Marcador;`, de tamaño cero).
- **Sintaxis de construcción**: forma abreviada (`Gato { nombre, edad }`) y actualización a partir de otro valor (`Gato { edad: 4, ..otro }`), que mueve los campos restantes.
- **Layout**: por defecto el compilador puede reordenar los campos para reducir el relleno (`repr(Rust)`). `#[repr(C)]` fija el orden para interoperar con C.
- **Sin herencia**: la reutilización se consigue por composición y traits.
