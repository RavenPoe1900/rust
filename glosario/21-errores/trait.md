# Trait

> Lección [21 · Manejo de errores](../../samples/21-errores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **trait** es una lista de **capacidades** (métodos) que un tipo puede comprometerse a tener: un **contrato**. Es parecido a una `interface` de TypeScript.

```rust
trait Sonido {
    fn sonido(&self) -> String;
}

struct Gato;
impl Sonido for Gato {
    fn sonido(&self) -> String { String::from("miau") }
}
```

`trait` define el contrato e `impl Trait for Tipo` lo cumple. La librería estándar tiene muchos que ya has usado: `Display` (mostrar con `{}`), `Debug` (`{:?}`), `Clone`, `PartialEq`... `#[derive(...)]` es una forma automática de cumplir algunos.

## Ejemplos

```rust
trait Sonido {
    fn sonido(&self) -> String;
    fn hablar(&self) { println!("{}", self.sonido()); } // por defecto
}

struct Gato;
impl Sonido for Gato {
    fn sonido(&self) -> String { "miau".into() }
}

Gato.hablar(); // miau
```

## Para profundizar

Un trait define un conjunto de comportamientos (métodos, tipos asociados y constantes asociadas) que un tipo puede implementar. Es el mecanismo de **polimorfismo** de Rust y la base de los genéricos acotados y de los objetos dinámicos (`dyn Trait`).

- **Métodos por defecto**: un trait puede proporcionar implementaciones que se apoyan en los métodos obligatorios (`Iterator` ofrece más de 70 a partir de `next`).
- **Tipos asociados**: `type Item;` fija un tipo de salida por cada implementación, a diferencia de los parámetros genéricos (`Iterator<Item = u32>`).
- **Coherencia (orphan rule)**: solo se puede implementar un trait para un tipo si el trait o el tipo son de tu crate. Para tipos ajenos se usa el patrón *newtype*.
- **Diferencias con las interfaces de TS**: se implementan de forma nominal y explícita (no estructural), se pueden implementar para tipos existentes, incluidos los primitivos, y se resuelven en compilación salvo que se use `dyn`.
