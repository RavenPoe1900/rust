# Exhaustividad

> Lección [19 · Enums, Option y match](../../samples/19-enums/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Exhaustividad** significa que un `match` tiene que **cubrir todos los valores posibles**. Si falta alguno, el compilador da error y dice exactamente cuál falta.

Con enums es especialmente útil: si añades una variante nueva, el compilador señala **cada `match` del programa** que no la trata, y así no se te escapa ninguno. Por eso, con tus propios enums, conviene evitar el comodín `_`, que taparía las variantes nuevas sin avisar.

## Ejemplos

```rust
enum Semaforo { Rojo, Amarillo, Verde }

fn accion(s: Semaforo) -> &'static str {
    match s {
        Semaforo::Rojo => "para",
        Semaforo::Verde => "pasa",
        // ERROR: non-exhaustive patterns: `Semaforo::Amarillo` not covered
    }
}
```

## Para profundizar

La exhaustividad es la exigencia de que un `match` cubra todos los valores posibles del tipo del *scrutinee*. El compilador la verifica estáticamente y, si falta algún caso, rechaza el programa indicando el patrón que falta (`E0004`).

- **Refactorización segura**: al añadir una variante a un enum, el compilador señala cada `match` que hay que actualizar.
- **Comodín `_`**: satisface la exhaustividad, pero desactiva esa protección, porque las variantes nuevas caerían silenciosamente en él. En enums del propio dominio conviene enumerar las variantes de forma explícita.
- **Alcance**: también considera tuplas, rangos numéricos, slices y guardas (las guardas no cuentan como cobertura).
- **Patrones irrefutables**: `let` exige un patrón que cubra todos los casos; para uno refutable se usa `let ... else`.
