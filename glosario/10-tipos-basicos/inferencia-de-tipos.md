# Inferencia de tipos

> Lección [10 · Tipos básicos: enteros, decimales, bool y char](../../samples/10-tipos-basicos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

La **inferencia de tipos** es la capacidad de Rust para **deducir el tipo** de una variable sin que lo escribas, mirando su valor y cómo se usa.

```rust
let x = 5;      // deduce i32
let y = 2.5;    // deduce f64
```

Por eso casi nunca hace falta escribir tipos en las variables. Las excepciones son las funciones (sus parámetros y su resultado siempre llevan tipo) y los casos en los que hay varias opciones posibles, como `parse`, que puede convertir un texto a muchos tipos de número distintos.

## Ejemplos

```rust
let x = 5;             // i32 (el entero por defecto)
let y = 2.5;           // f64 (el decimal por defecto)
let mut v = Vec::new();
v.push("hola");        // aquí deduce que v es Vec<&str>
```

## Para profundizar

La inferencia de tipos permite omitir anotaciones cuando el compilador puede deducir el tipo a partir de las restricciones del código. Rust usa un algoritmo basado en unificación (de la familia Hindley-Milner) con alcance **local a cada función**.

- **Bidireccional dentro de la función**: el tipo puede deducirse por un uso posterior (`Vec::new()` seguido de `push("x")`).
- **Límites**: las firmas de funciones, los campos de structs y las `const`/`static` siempre se anotan. Así los cambios internos de una función no alteran los tipos de su API.
- **Valores por defecto**: un literal entero sin más restricciones es `i32` y uno decimal es `f64`.
- **Ambigüedad**: con métodos genéricos en el retorno (`parse`, `collect`, `into`) hay que anotar el tipo o usar *turbofish*.
