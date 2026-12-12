# Constante (`const`)

> Lección [09 · Variables, mut y const](../../samples/09-variables/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **constante** es un valor fijo que nunca cambia y que se conoce antes de ejecutar el programa: el IVA, los segundos de una hora, un límite máximo.

```rust
const MAX_INTENTOS: u32 = 3;
```

Se diferencia de una variable en que el **tipo es obligatorio**, se puede declarar **fuera de las funciones** (para usarla en todo el archivo) y su nombre se escribe en **MAYÚSCULAS**.

## Ejemplos

```rust
const MAX_INTENTOS: u32 = 3;
const IVA: f64 = 0.21;

fn main() {
    println!("Tienes {MAX_INTENTOS} intentos");
}
```

## Para profundizar

`const` declara un valor conocido en tiempo de compilación que el compilador **inserta (inline)** en cada punto de uso. No ocupa una dirección de memoria fija ni tiene identidad propia.

- **Requisitos**: tipo explícito obligatorio y valor calculable al compilar (literales, otras constantes o llamadas a `const fn`).
- **`const` vs `static`**: `static` tiene una única dirección durante todo el programa (lifetime `'static`) y puede ser mutable (`static mut`, que requiere `unsafe`); `const` es solo un valor que se copia.
- **Convención**: `SCREAMING_SNAKE_CASE`. Se pueden declarar en cualquier ámbito, incluido el nivel de módulo y dentro de `impl` (*constantes asociadas*: `Self::MAX`).
