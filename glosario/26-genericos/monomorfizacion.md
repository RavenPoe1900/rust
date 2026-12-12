# Monomorfización

> Lección [26 · Genéricos](../../samples/26-genericos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Monomorfización** es lo que hace el compilador con los genéricos: por cada tipo con el que usas una función genérica, **genera una copia real** de la función para ese tipo.

Si usas `mayor(&[1, 2])` y `mayor(&['a', 'b'])`, en el ejecutable acaban existiendo dos funciones, una para `i32` y otra para `char`, como si las hubieras escrito tú.

Por eso los genéricos son igual de rápidos que el código normal. El precio es que el proyecto tarda más en compilar y el ejecutable ocupa algo más.

## Ejemplos

```rust
fn doble<T: std::ops::Add<Output = T> + Copy>(x: T) -> T { x + x }

doble(2_i32);   // el compilador genera doble_i32
doble(1.5_f64); // y también doble_f64
```

## Para profundizar

La monomorfización es la estrategia de compilación de los genéricos: por cada combinación concreta de argumentos de tipo, el compilador genera una copia especializada de la función o del tipo, como si se hubiera escrito a mano para esos tipos.

- **Ventaja**: despacho estático, *inlining* y optimizaciones específicas de cada tipo, sin coste en ejecución (*zero-cost abstraction*).
- **Inconveniente**: duplicación de código (*code bloat*), binarios más grandes y compilaciones más lentas.
- **Mitigación**: el patrón de "función interna no genérica" (`fn f(p: impl AsRef<Path>) { inner(p.as_ref()) }`) o usar `dyn Trait` en las partes que no son críticas para el rendimiento.
