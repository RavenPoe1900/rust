# Trait bound

> Lección [26 · Genéricos](../../samples/26-genericos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **trait bound** es una **condición** que se pone a un genérico: "`T` puede ser cualquier tipo, **siempre que cumpla este trait**".

```rust
fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

Sin `T: PartialOrd` no compila, porque no todos los tipos se pueden comparar con `>`. El bound le asegura al compilador que sí.

Se pueden pedir varios con `+` (`T: Display + Clone`), o escribirlos debajo de la firma con `where` cuando son muchos. Equivale a `<T extends Algo>` en TypeScript.

## Ejemplos

```rust
fn mayor<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }   // `>` solo funciona gracias a PartialOrd
}

fn mostrar<T>(x: T) where T: std::fmt::Display + Clone {
    println!("{x}");
}
```

## Para profundizar

Un *trait bound* restringe un parámetro genérico a los tipos que implementan uno o varios traits (`T: Display + Clone`). Es lo que permite usar los métodos de esos traits dentro del código genérico y lo que verifica el compilador en cada llamada.

- **Sintaxis**: en línea (`<T: Ord>`), en cláusula `where` (preferible cuando son varios o complejos) o con `impl Trait` en argumentos.
- **Bounds sobre tipos asociados**: `where I: Iterator<Item = u32>` o `where I::Item: Debug`.
- **Bounds de lifetime**: `T: 'static` (`T` no contiene referencias no estáticas) y `T: 'a`.
- **Implementaciones condicionales**: `impl<T: Display> MiTrait for T { }` (*blanket impl*) implementa un trait para todos los tipos que cumplen el bound.
