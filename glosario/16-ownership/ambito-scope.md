# Ámbito (scope)

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **ámbito** (*scope*) de una variable es la zona del código donde existe: desde la línea donde se crea hasta la `}` del bloque que la contiene.

Cada función tiene su propio ámbito (no ve las variables de otra), y en una función **recursiva** cada llamada tiene sus propias variables. Explicación completa con ejemplos: [lección 03](../../samples/03-ambito/README.md) y [parte 4](../../samples/04-recursividad/README.md).

```rust
{
    let x = 5;   // x empieza a existir
}                // x deja de existir
```

Fuera de su ámbito, la variable no se puede usar. Y cuando una variable sale de su ámbito, Rust libera automáticamente el valor del que es dueña.

## Ejemplos

```rust
fn main() {
    let a = 1;
    {
        let b = 2;
        println!("{a} {b}"); // ok: a y b existen
    }
    // println!("{b}");      // ERROR: b ya no existe
}
```

## Para profundizar

El ámbito (*scope*) es la región del código en la que un enlace es válido, normalmente desde su declaración hasta el final del bloque que la contiene. Al cerrarse el ámbito se ejecuta el *drop* de los valores que siguen siendo propiedad de sus enlaces, en orden inverso a la declaración.

- **Ámbito vs vida de un préstamo**: con *Non-Lexical Lifetimes* (NLL), un préstamo termina en su **último uso**, no al final del bloque. Por eso el compilador acepta código que antes rechazaba.
- **Temporales**: un valor temporal sin nombre se destruye al final de la sentencia, salvo que se extienda su vida al asignarlo con `let`.
- **Control explícito**: `drop(x)` o un bloque interior permiten liberar un recurso antes del final de la función.
