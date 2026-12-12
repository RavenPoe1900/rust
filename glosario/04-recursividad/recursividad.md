# Recursividad

> Lección [04 · Recursividad: funciones que se llaman a sí mismas](../../samples/04-recursividad/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una función es **recursiva** cuando **se llama a sí misma**. Resuelve un problema reduciéndolo a una versión más pequeña del mismo problema, hasta llegar a un caso tan simple que se responde directamente (el [caso base](caso-base.md)).

Es como preguntar en una fila a oscuras "¿en qué puesto estás?": cada persona pregunta a la de delante y suma 1, hasta llegar a la primera, que sabe que es la 1.

**Cada llamada tiene sus propias variables.** Cuando `factorial(3)` llama a `factorial(2)`, se crea una `n` nueva que vale 2; la `n` que vale 3 sigue intacta, esperando. Explicación completa con trazas: [lección 04](../../samples/04-recursividad/README.md).

## Ejemplos

```rust
fn factorial(n: u64) -> u64 {
    if n == 0 {
        return 1;            // caso base
    }
    n * factorial(n - 1)     // paso recursivo
}

// factorial(5) → 120
```

```text
factorial(3)
    factorial(2)            cada nivel es una llamada distinta,
        factorial(1)        con su propia n
            factorial(0) → 1
        1 * 1 = 1
    2 * 1 = 2
3 * 2 = 6
```

## Para profundizar

- Cada llamada reserva un **marco** (*frame*) en la [pila de llamadas](../16-ownership/stack-pila.md) con sus parámetros, variables locales y la dirección de retorno. Por eso una recursión muy profunda termina en `thread 'main' has overflowed its stack`.
- Rust **no garantiza** la eliminación de llamadas de cola (*tail call optimization*). En `--release` LLVM puede convertir algunas recursiones en bucles, pero no hay que contar con ello: para profundidades grandes o no acotadas, usa un bucle.
- El lint `unconditional_recursion` avisa cuando una función no tiene ningún camino que termine sin llamarse; no detecta un caso base que existe pero no se alcanza.
- Encaja de forma natural con datos recursivos (árboles, listas enlazadas), que en Rust necesitan `Box` ([lección 35](../../samples/35-smart-pointers/README.md)).
