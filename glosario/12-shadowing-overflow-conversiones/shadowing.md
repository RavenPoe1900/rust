# Shadowing

> Lección [12 · Shadowing, overflow y conversiones](../../samples/12-shadowing-overflow-conversiones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **shadowing** ("hacer sombra") consiste en crear una variable **nueva** con el **mismo nombre** que otra, usando `let` otra vez. La nueva tapa a la anterior.

```rust
let edad = "30";            // texto
let edad: u32 = edad.parse().unwrap(); // número, mismo nombre
```

Se usa para transformar un valor paso a paso sin inventar nombres nuevos. A diferencia de `mut`, permite **cambiar el tipo**, porque en realidad es otra variable.

## Ejemplos

```rust
let edad = "30";                    // &str
let edad: u32 = edad.parse().unwrap(); // ahora es u32; la anterior queda oculta
let edad = edad + 1;                // 31
```

## Para profundizar

El *shadowing* (sombreado) consiste en declarar con `let` un nuevo enlace con el mismo nombre que uno existente. Es una **variable nueva**: puede tener otro tipo y otra mutabilidad, y el enlace anterior queda inaccesible por nombre (aunque su valor sigue vivo hasta el final de su ámbito).

- **Diferencia con `mut`**: `mut` modifica el mismo valor y mantiene el tipo; el *shadowing* crea otro enlace y permite cambiar de tipo (`&str` → `u32`).
- **Usos idiomáticos**: transformar un valor por etapas (parsear, normalizar) y "congelar" una variable: `let mut v = ...; ...; let v = v;`.
- **Alcance**: el sombreado dentro de un bloque interior termina con el bloque; fuera vuelve a verse el enlace original.
