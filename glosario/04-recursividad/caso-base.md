# Caso base

> Lección [04 · Recursividad: funciones que se llaman a sí mismas](../../samples/04-recursividad/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **caso base** es la condición en la que una función [recursiva](recursividad.md) **deja de llamarse a sí misma** y devuelve un resultado directamente. Sin él, la función se llamaría para siempre.

Toda función recursiva necesita dos cosas: el caso base y un **paso recursivo** que se acerque a él en cada llamada.

## Ejemplos

```rust
fn cuenta_atras(n: i32) {
    if n <= 0 {                 // caso base: aquí se para
        println!("¡Despegue!");
        return;
    }
    println!("{n}");
    cuenta_atras(n - 1);        // paso recursivo: n se acerca a 0
}
```

Sin caso base, el compilador avisa:

```text
warning: function cannot return without recursing
```

## Para profundizar

- Usa condiciones que **cubran todo el rango** (`n <= 0` mejor que `n == 0`): si el paso recursivo puede "saltarse" el valor exacto, la recursión no termina y el compilador no lo detecta.
- Puede haber **varios** casos base: Fibonacci tiene dos (`n == 0` y `n == 1`, escritos juntos como `n < 2`).
