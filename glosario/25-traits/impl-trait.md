# `impl Trait`

> Lección [25 · Traits](../../samples/25-traits/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`impl Trait` significa "**algún tipo que cumple este trait**", sin decir cuál.

En un **parámetro**, la función acepta cualquier tipo que cumpla el trait:

```rust
fn presentar(animal: &impl Sonido) {
    println!("{}", animal.hacer_sonido());
}
```

En el **retorno**, la función promete devolver algo que cumple el trait, sin decir el tipo exacto (muy usado con iteradores y closures, cuyos tipos son larguísimos o no tienen nombre):

```rust
fn pares() -> impl Iterator<Item = u32> {
    (0..10).filter(|n| n % 2 == 0)
}
```

Es un atajo de los genéricos: el compilador sigue sabiendo el tipo real.

## Ejemplos

```rust
fn pares(hasta: u32) -> impl Iterator<Item = u32> {
    (0..hasta).filter(|n| n % 2 == 0)
}

fn imprimir(x: impl std::fmt::Display) { println!("{x}"); }
```

## Para profundizar

`impl Trait` designa un tipo concreto **anónimo** que implementa el trait. Tiene dos usos con semántica diferente:

- **En argumentos** (`fn f(x: impl Display)`): es azúcar sintáctico de un genérico (`fn f<T: Display>(x: T)`), pero quien llama no puede especificar el tipo con *turbofish*.
- **En el retorno** (`fn f() -> impl Iterator<Item = u32>`): la **función** elige un único tipo concreto y lo oculta (*existential type*). Permite devolver closures e iteradores encadenados, cuyos tipos no se pueden escribir, sin `Box` ni despacho dinámico.

- **Limitación**: todas las ramas de la función deben devolver el **mismo** tipo concreto; para tipos distintos hace falta `Box<dyn Trait>` o un enum.
- **En traits**: desde Rust 1.75 se admite `-> impl Trait` en métodos de traits, incluidas las `async fn`.
