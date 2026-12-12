# Función

> Lección [02 · Funciones](../../samples/02-funciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **función** es un bloque de código con nombre que escribes una vez y puedes usar muchas veces.

Es como una **receta**: tiene un nombre, recibe ingredientes (los **parámetros**), sigue unos pasos (el **cuerpo**, entre `{ }`) y entrega un resultado (el **valor de retorno**).

```text
fn  sumar  (a: i32, b: i32)  ->  i32   {  a + b  }
    nombre  parámetros con tipo  tipo del   cuerpo
                                 resultado
```

Para usarla se escribe su nombre con los valores entre paréntesis: `sumar(2, 3)` da `5`. En Rust los parámetros **siempre** llevan tipo y el resultado es la última línea **sin** `;`.

## Ejemplos

```rust
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

let total = sumar(2, 3); // 5
```

## Para profundizar

Una función es un elemento con nombre declarado con `fn`, con parámetros tipados y un tipo de retorno explícito. Su cuerpo es un bloque cuya última expresión es el valor devuelto.

- **Firmas explícitas**: los tipos de los parámetros y del retorno nunca se infieren. La firma es el contrato con quien llama y permite que la inferencia sea local y los errores claros.
- **Paso de argumentos**: siempre por valor. Pasar un tipo no `Copy` lo *mueve*; para evitarlo se pasa una referencia (`&T`, `&mut T`).
- **Sin sobrecarga ni parámetros por defecto**: se sustituyen por genéricos, traits, `Option<T>` o el patrón *builder*.
